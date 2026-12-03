#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RuntimeDurabilityBackend {
    #[default]
    SingleFile,
    Directory,
}

#[derive(Debug, Clone, Default)]
pub struct RuntimeStorageOptions {
    pub backend: RuntimeDurabilityBackend,
    pub encryption: kernel_durability::StorageEncryption,
}

impl RuntimeStorageOptions {
    #[must_use]
    pub const fn new(backend: RuntimeDurabilityBackend) -> Self {
        Self {
            backend,
            encryption: kernel_durability::StorageEncryption::None,
        }
    }

    #[must_use]
    pub fn with_encryption(mut self, encryption: kernel_durability::StorageEncryption) -> Self {
        self.encryption = encryption;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RuntimeRootVersion(u64);

impl RuntimeRootVersion {
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RuntimeRootIdentity {
    root_id: u64,
    version: RuntimeRootVersion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeHistoryEffectKind {
    RelationData,
    RelationRewrite,
    RelationResolution,
    MixedRevision,
    FullRevision,
    SchemaMigration,
}

/// Read-only projection of one committed Γ-REIC event from the canonical ledger.
/// No inverse, row materialization, or write capability is carried by this receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeSourceCausalReceipt639 {
    pub effect_id: u128,
    pub prerequisites: Vec<u128>,
    pub transaction_id: ClientTransactionId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub kind: RuntimeHistoryEffectKind,
}

/// Certified read-only requirements for reversing the current relation
/// Carrier edge. This is not a write token: restoring a previous payload
/// still requires independent B1 issuance and a fresh Γ publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeSourceHeadInverse640 {
    pub effect_id: u128,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub requirements: Vec<kernel_semantics::CarrierInverseRequirement640>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeHistoryReversibility {
    ExactPlanInverse,
    ComplementRequired,
    NonPlanTransition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeHistoryRelationMutation {
    pub relation: SemanticId,
    pub inserted: Vec<Vec<Value>>,
    pub removed: Vec<Vec<Value>>,
    pub object_field_writes: Vec<kernel_durability::DurableObjectFieldWrite>,
    pub authorization: kernel_durability::DurableRelationAuthorization,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeHistoryEffect {
    pub effect_id: u128,
    pub prerequisites: Vec<u128>,
    pub transaction_id: ClientTransactionId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub kind: RuntimeHistoryEffectKind,
    pub reversibility: RuntimeHistoryReversibility,
    /// Exact Single-Carrier transition authority when this committed edge was
    /// produced by a migrated Carrier path in the current runtime lineage.
    /// Durable recovery fills this only after Carrier framing is integrated;
    /// until then recovered historical edges keep the legacy row adapter.
    pub carrier_effect: Option<kernel_semantics::CarrierCommitEffect>,
    pub relation_mutations: Vec<RuntimeHistoryRelationMutation>,
    pub model_delta: Option<DurableModelDelta>,
    pub model_complement: Option<DurableModelDelta>,
    pub semantic_change: Option<SemanticChangeEvent>,
    pub schema_migration_program: Option<kernel_transport::SchemaMigrationProgram>,
    pub causal_observations: Vec<RuntimeHistoryCoordinate>,
    pub causal_observation_values: BTreeMap<RuntimeHistoryCoordinate, Value>,
    pub causal_observation_predicates:
        BTreeMap<RuntimeHistoryCoordinate, kernel_schema::SemanticRuleExpr>,
    pub causal_observation_groups: Vec<RuntimeJointCausalObservationGroup>,
    pub relational_causal_observations: Vec<kernel_durability::DurableRelationalCausalObservation>,
}

/// Immutable, content-ordered history key. The bytes are charged to history;
/// the stable Arc control block remains Global. No mutable access is exposed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HistoryCanonicalKey1064(Arc<Vec<u8, cfmd_allocator::HistoryAllocation>>);

impl HistoryCanonicalKey1064 {
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let mut owned = Vec::with_capacity_in(bytes.len(), cfmd_allocator::HistoryAllocation);
        owned.extend_from_slice(bytes);
        Self(Arc::new(owned))
    }
    pub fn as_bytes(&self) -> &[u8] { self.0.as_slice() }
}

/// Exact write coordinate used to prove that a historical inverse can be
/// transported across later committed effects without changing either
/// transition's meaning. Relation coordinates are Γ-canonical equivalence
/// classes rather than host hashes; model coordinates name the persisted
/// carrier/field/lifecycle authorities directly.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuntimeHistoryCoordinate {
    RelationClass {
        relation: SemanticId,
        canonical_key: HistoryCanonicalKey1064,
    },
    CarrierPresence {
        carrier: SemanticId,
    },
    CarrierMember {
        carrier: SemanticId,
        entity: kernel_types::EntityId,
    },
    Field {
        field: SemanticId,
        owner: kernel_types::EntityId,
    },
    ObjectField {
        relation: SemanticId,
        owner: kernel_types::EntityId,
        field: SemanticId,
    },
    LifecycleEntity {
        entity: kernel_types::EntityId,
    },
    LifecycleRoot {
        entity: kernel_types::EntityId,
    },
    KeepsAlivePresence {
        parent: kernel_types::EntityId,
    },
    KeepsAliveEdge {
        parent: kernel_types::EntityId,
        child: kernel_types::EntityId,
    },
}

fn durable_causal_observation_coordinate(
    coordinate: &RuntimeHistoryCoordinate,
) -> kernel_durability::DurableCausalObservationCoordinate {
    match coordinate {
        RuntimeHistoryCoordinate::RelationClass {
            relation,
            canonical_key,
        } => kernel_durability::DurableCausalObservationCoordinate::RelationClass {
            relation: *relation,
            canonical_key: Box::from(canonical_key.as_bytes()),
        },
        RuntimeHistoryCoordinate::CarrierPresence { carrier } => {
            kernel_durability::DurableCausalObservationCoordinate::CarrierPresence {
                carrier: *carrier,
            }
        }
        RuntimeHistoryCoordinate::CarrierMember { carrier, entity } => {
            kernel_durability::DurableCausalObservationCoordinate::CarrierMember {
                carrier: *carrier,
                entity: *entity,
            }
        }
        RuntimeHistoryCoordinate::Field { field, owner } => {
            kernel_durability::DurableCausalObservationCoordinate::Field {
                field: *field,
                owner: *owner,
            }
        }
        RuntimeHistoryCoordinate::ObjectField {
            relation,
            owner,
            field,
        } => kernel_durability::DurableCausalObservationCoordinate::ObjectField {
            relation: *relation,
            owner: *owner,
            field: *field,
        },
        RuntimeHistoryCoordinate::LifecycleEntity { entity } => {
            kernel_durability::DurableCausalObservationCoordinate::LifecycleEntity {
                entity: *entity,
            }
        }
        RuntimeHistoryCoordinate::LifecycleRoot { entity } => {
            kernel_durability::DurableCausalObservationCoordinate::LifecycleRoot { entity: *entity }
        }
        RuntimeHistoryCoordinate::KeepsAlivePresence { parent } => {
            kernel_durability::DurableCausalObservationCoordinate::KeepsAlivePresence {
                parent: *parent,
            }
        }
        RuntimeHistoryCoordinate::KeepsAliveEdge { parent, child } => {
            kernel_durability::DurableCausalObservationCoordinate::KeepsAliveEdge {
                parent: *parent,
                child: *child,
            }
        }
    }
}

fn durable_causal_observation(
    coordinate: &RuntimeHistoryCoordinate,
    exact_value: Option<&Value>,
    preservation_rule: Option<&kernel_schema::SemanticRuleExpr>,
) -> kernel_durability::DurableCausalObservationCoordinate {
    let exact_value = exact_value.and_then(durable_observed_scalar);
    match (coordinate, exact_value, preservation_rule) {
        (RuntimeHistoryCoordinate::Field { field, owner }, Some(value), Some(predicate)) => {
            kernel_durability::DurableCausalObservationCoordinate::FieldPredicate {
                field: *field,
                owner: *owner,
                value,
                predicate: predicate.clone(),
            }
        }
        (RuntimeHistoryCoordinate::Field { field, owner }, Some(value), None) => {
            kernel_durability::DurableCausalObservationCoordinate::FieldExact {
                field: *field,
                owner: *owner,
                value,
            }
        }
        (
            RuntimeHistoryCoordinate::ObjectField {
                relation,
                owner,
                field,
            },
            Some(value),
            Some(predicate),
        ) => kernel_durability::DurableCausalObservationCoordinate::ObjectFieldPredicate {
            relation: *relation,
            owner: *owner,
            field: *field,
            value,
            predicate: predicate.clone(),
        },
        (
            RuntimeHistoryCoordinate::ObjectField {
                relation,
                owner,
                field,
            },
            Some(value),
            None,
        ) => kernel_durability::DurableCausalObservationCoordinate::ObjectFieldExact {
            relation: *relation,
            owner: *owner,
            field: *field,
            value,
        },
        _ => durable_causal_observation_coordinate(coordinate),
    }
}

fn durable_causal_observation_group(
    group: &RuntimeJointCausalObservationGroup,
) -> Option<kernel_durability::DurableCausalObservationGroup> {
    let mut observed_fields = Vec::with_capacity(group.observed_fields.len());
    for (field, value) in &group.observed_fields {
        observed_fields.push((*field, durable_observed_scalar(value)?));
    }
    Some(kernel_durability::DurableCausalObservationGroup {
        group_id: group.group_id,
        relation: group.relation,
        owner: group.owner,
        observed_fields,
        predicate: group.predicate.clone(),
    })
}

fn runtime_causal_observation_group(
    group: &kernel_durability::DurableCausalObservationGroup,
) -> RuntimeJointCausalObservationGroup {
    RuntimeJointCausalObservationGroup {
        group_id: group.group_id,
        relation: group.relation,
        owner: group.owner,
        observed_fields: group
            .observed_fields
            .iter()
            .map(|(field, value)| (*field, runtime_observed_scalar(value)))
            .collect(),
        predicate: group.predicate.clone(),
    }
}

fn durable_observed_scalar(value: &Value) -> Option<kernel_durability::DurableObservedScalar> {
    Some(match value {
        Value::Unit => kernel_durability::DurableObservedScalar::Unit,
        Value::Bool(value) => kernel_durability::DurableObservedScalar::Bool(*value),
        Value::I64(value) => kernel_durability::DurableObservedScalar::I64(*value),
        Value::F64Bits(value) => kernel_durability::DurableObservedScalar::F64Bits(*value),
        Value::Text(value) => kernel_durability::DurableObservedScalar::Text(value.clone()),
        Value::LiveEntityRef { entity_type, id } => {
            kernel_durability::DurableObservedScalar::LiveEntityRef {
                entity_type: *entity_type,
                id: *id,
            }
        }
        Value::HistoricalEntityId { entity_type, id } => {
            kernel_durability::DurableObservedScalar::HistoricalEntityId {
                entity_type: *entity_type,
                id: *id,
            }
        }
        Value::Product(_)
        | Value::Option(_)
        | Value::Variant { .. }
        | Value::Seq(_)
        | Value::Set { .. }
        | Value::Bag { .. }
        | Value::Map { .. } => return None,
    })
}

fn runtime_observed_scalar(value: &kernel_durability::DurableObservedScalar) -> Value {
    match value {
        kernel_durability::DurableObservedScalar::Unit => Value::Unit,
        kernel_durability::DurableObservedScalar::Bool(value) => Value::Bool(*value),
        kernel_durability::DurableObservedScalar::I64(value) => Value::I64(*value),
        kernel_durability::DurableObservedScalar::F64Bits(value) => Value::F64Bits(*value),
        kernel_durability::DurableObservedScalar::Text(value) => Value::Text(value.clone()),
        kernel_durability::DurableObservedScalar::LiveEntityRef { entity_type, id } => {
            Value::LiveEntityRef {
                entity_type: *entity_type,
                id: *id,
            }
        }
        kernel_durability::DurableObservedScalar::HistoricalEntityId { entity_type, id } => {
            Value::HistoricalEntityId {
                entity_type: *entity_type,
                id: *id,
            }
        }
    }
}

fn durable_relational_causal_observation(
    observation: &RuntimeRelationalCausalObservation,
) -> kernel_durability::DurableRelationalCausalObservation {
    kernel_durability::DurableRelationalCausalObservation {
        observation_id: observation.observation_id,
        observed_revision: observation.observed_revision,
        intent_prefix: observation.intent_prefix.clone(),
        source_transition_epoch: Some(observation.capsule.source_transition_epoch692()),
        plan_factor_count_commitment700: observation.plan_factor_count_proof700.map(|proof| proof.commitment),
        multi_root_count_receipt703: observation.multi_root_count_proof703.map(|proof| proof.receipt),
        mixed_count_sum_receipt707: observation.mixed_count_sum_proof707.map(|proof| proof.receipt),
        forest_cohort_receipt732: observation.forest_cohort_receipt732,
        query: observation.capsule.query().clone(),
    }
}

fn runtime_causal_observation_coordinate(
    coordinate: &kernel_durability::DurableCausalObservationCoordinate,
) -> RuntimeHistoryCoordinate {
    match coordinate {
        kernel_durability::DurableCausalObservationCoordinate::RelationClass {
            relation,
            canonical_key,
        } => RuntimeHistoryCoordinate::RelationClass {
            relation: *relation,
            canonical_key: HistoryCanonicalKey1064::from_bytes(canonical_key),
        },
        kernel_durability::DurableCausalObservationCoordinate::CarrierPresence { carrier } => {
            RuntimeHistoryCoordinate::CarrierPresence { carrier: *carrier }
        }
        kernel_durability::DurableCausalObservationCoordinate::CarrierMember {
            carrier,
            entity,
        } => RuntimeHistoryCoordinate::CarrierMember {
            carrier: *carrier,
            entity: *entity,
        },
        kernel_durability::DurableCausalObservationCoordinate::Field { field, owner }
        | kernel_durability::DurableCausalObservationCoordinate::FieldExact {
            field, owner, ..
        }
        | kernel_durability::DurableCausalObservationCoordinate::FieldPredicate {
            field,
            owner,
            ..
        } => RuntimeHistoryCoordinate::Field {
            field: *field,
            owner: *owner,
        },
        kernel_durability::DurableCausalObservationCoordinate::ObjectField {
            relation,
            owner,
            field,
        }
        | kernel_durability::DurableCausalObservationCoordinate::ObjectFieldExact {
            relation,
            owner,
            field,
            ..
        }
        | kernel_durability::DurableCausalObservationCoordinate::ObjectFieldPredicate {
            relation,
            owner,
            field,
            ..
        } => RuntimeHistoryCoordinate::ObjectField {
            relation: *relation,
            owner: *owner,
            field: *field,
        },
        kernel_durability::DurableCausalObservationCoordinate::LifecycleEntity { entity } => {
            RuntimeHistoryCoordinate::LifecycleEntity { entity: *entity }
        }
        kernel_durability::DurableCausalObservationCoordinate::LifecycleRoot { entity } => {
            RuntimeHistoryCoordinate::LifecycleRoot { entity: *entity }
        }
        kernel_durability::DurableCausalObservationCoordinate::KeepsAlivePresence { parent } => {
            RuntimeHistoryCoordinate::KeepsAlivePresence { parent: *parent }
        }
        kernel_durability::DurableCausalObservationCoordinate::KeepsAliveEdge { parent, child } => {
            RuntimeHistoryCoordinate::KeepsAliveEdge {
                parent: *parent,
                child: *child,
            }
        }
    }
}

fn runtime_causal_observation_exact_value(
    coordinate: &kernel_durability::DurableCausalObservationCoordinate,
) -> Option<Value> {
    match coordinate {
        kernel_durability::DurableCausalObservationCoordinate::FieldExact { value, .. }
        | kernel_durability::DurableCausalObservationCoordinate::FieldPredicate { value, .. }
        | kernel_durability::DurableCausalObservationCoordinate::ObjectFieldExact {
            value, ..
        }
        | kernel_durability::DurableCausalObservationCoordinate::ObjectFieldPredicate {
            value,
            ..
        } => Some(runtime_observed_scalar(value)),
        _ => None,
    }
}

fn runtime_causal_observation_predicate(
    coordinate: &kernel_durability::DurableCausalObservationCoordinate,
) -> Option<kernel_schema::SemanticRuleExpr> {
    match coordinate {
        kernel_durability::DurableCausalObservationCoordinate::FieldPredicate {
            predicate, ..
        }
        | kernel_durability::DurableCausalObservationCoordinate::ObjectFieldPredicate {
            predicate,
            ..
        } => Some(predicate.clone()),
        _ => None,
    }
}

/// Canonical passive observation footprint owned by one formation revision.
///
/// This is deliberately distinct from `ClientIntentGuardDigest`: the digest is
/// durable retry identity, while this value is executable proof material used
/// to establish that the observation supporting a guard remained stable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeGuardObservationFootprint {
    source_revision: RevisionId,
    coordinates: Box<[RuntimeHistoryCoordinate]>,
    exact_values: BTreeMap<RuntimeHistoryCoordinate, Value>,
    preservation_rules: BTreeMap<RuntimeHistoryCoordinate, kernel_schema::SemanticRuleExpr>,
    joint_groups: Box<[RuntimeJointCausalObservationGroup]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeJointCausalObservationGroup {
    pub group_id: u32,
    pub relation: SemanticId,
    pub owner: kernel_types::EntityId,
    pub observed_fields: BTreeMap<SemanticId, Value>,
    pub predicate: kernel_schema::SemanticRuleExpr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeRelationalCausalObservation {
    pub observation_id: u32,
    pub observed_revision: RevisionId,
    pub intent_prefix: kernel_durability::DurableIntentPrefix,
    pub capsule: RelCausalCapsule,
    pub plan_factor_count_proof700: Option<SourcePlanFactorCountProof700>,
    pub multi_root_count_proof703: Option<SourceMultiRootCountProof703>,
    pub mixed_count_sum_proof707: Option<SourceMixedCountSumProof707>,
    pub forest_cohort_receipt732: Option<kernel_durability::DurableForestCohortReceipt732>,
}

impl RuntimeRelationalCausalObservation {
    /// Canonical client retry receipt. This identifies the observation but
    /// does not confer source authority without independent native replay.
    pub fn durable_observation1163(&self) -> kernel_durability::DurableRelationalCausalObservation {
        durable_relational_causal_observation(self)
    }

    /// Issuance is authorized by one identical source-built Forest object, not
    /// by grouping equal query outputs or matching encoded query identities.
    /// All roots must be present in their original source order.
    pub fn issue_source_forest_cohort732(
        observations: &mut [Self],
        semantic_revision: kernel_types::SemanticRevision,
    ) -> Result<(), kernel_durability::DurabilityError> {
        let invalid = || kernel_durability::DurabilityError::Protocol {
            offset: 0, reason: "Forest cohort requires one complete source-issued root manifest",
        };
        let first = observations.first().ok_or_else(invalid)?;
        let (owner, first_root, count, _, nodes) = first.capsule.forest_source_route732()
            .ok_or_else(invalid)?;
        if first_root != 0 || count != observations.len() || count > u32::MAX as usize
            || nodes > u32::MAX as usize
        { return Err(invalid()); }
        let revision = first.observed_revision;
        let epoch = first.capsule.source_transition_epoch692();
        let mut roots = Vec::with_capacity(count);
        for (index, observation) in observations.iter().enumerate() {
            let (candidate_owner, root, candidate_count, node, candidate_nodes) =
                observation.capsule.forest_source_route732().ok_or_else(invalid)?;
            if candidate_owner != owner || root != index || candidate_count != count
                || candidate_nodes != nodes || observation.observed_revision != revision
                || observation.capsule.revision() != revision
                || observation.capsule.source_transition_epoch692() != epoch
                || !observation.intent_prefix.is_empty()
                || observation.plan_factor_count_proof700.is_some()
                || observation.multi_root_count_proof703.is_some()
                || observation.mixed_count_sum_proof707.is_some()
                || observation.forest_cohort_receipt732.is_some()
            { return Err(invalid()); }
            roots.push((observation.observation_id,
                u32::try_from(node).map_err(|_| invalid())?, observation.capsule.query().clone()));
        }
        let group_commitment = kernel_durability::canonical_forest_cohort_commitment732(
            revision, semantic_revision, epoch,
            u32::try_from(nodes).map_err(|_| invalid())?, &roots,
        ).map_err(|_| invalid())?;
        for (root, observation) in observations.iter_mut().enumerate() {
            observation.forest_cohort_receipt732 = Some(kernel_durability::DurableForestCohortReceipt732 {
                group_commitment,
                native_source1160: None,
                semantic_revision,
                root_index: u32::try_from(root).map_err(|_| invalid())?,
                root_count: u32::try_from(count).map_err(|_| invalid())?,
                root_node: roots[root].1,
                node_count: u32::try_from(nodes).map_err(|_| invalid())?,
            });
        }
        Ok(())
    }
}

/// Proof token that one schema-bound transaction has finished all formation-world
/// semantics at an exact schema boundary.
///
/// After this seal is produced, later schema epochs may transport/rebase only the
/// already-formed exact effect. Formation-world queries/guards are not executable
/// authorities in those later epochs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::struct_field_names,
    reason = "Revision suffix makes each formation-world boundary coordinate explicit."
)]
pub struct SchemaEpochFormationSeal {
    formation_revision: RevisionId,
    boundary_revision: RevisionId,
    semantic_revision: kernel_types::SemanticRevision,
}

impl SchemaEpochFormationSeal {
    #[must_use]
    pub const fn formation_revision(&self) -> RevisionId {
        self.formation_revision
    }

    #[must_use]
    pub const fn boundary_revision(&self) -> RevisionId {
        self.boundary_revision
    }

    #[must_use]
    pub const fn semantic_revision(&self) -> kernel_types::SemanticRevision {
        self.semantic_revision
    }
}

impl RuntimeGuardObservationFootprint {
    #[must_use]
    pub fn new(
        source_revision: RevisionId,
        coordinates: impl IntoIterator<Item = RuntimeHistoryCoordinate>,
    ) -> Option<Self> {
        let coordinates = coordinates.into_iter().collect::<BTreeSet<_>>();
        if coordinates.is_empty() {
            return None;
        }
        Some(Self {
            source_revision,
            coordinates: coordinates
                .into_iter()
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            exact_values: BTreeMap::new(),
            preservation_rules: BTreeMap::new(),
            joint_groups: Box::new([]),
        })
    }

    #[must_use]
    pub fn with_exact_values(
        source_revision: RevisionId,
        observations: impl IntoIterator<Item = (RuntimeHistoryCoordinate, Option<Value>)>,
    ) -> Option<Self> {
        let mut coordinates = BTreeSet::new();
        let mut exact_values = BTreeMap::new();
        for (coordinate, value) in observations {
            coordinates.insert(coordinate.clone());
            if let Some(value) = value {
                exact_values.insert(coordinate, value);
            }
        }
        if coordinates.is_empty() {
            return None;
        }
        Some(Self {
            source_revision,
            coordinates: coordinates
                .into_iter()
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            exact_values,
            preservation_rules: BTreeMap::new(),
            joint_groups: Box::new([]),
        })
    }

    #[must_use]
    pub fn with_exact_values_and_rules(
        source_revision: RevisionId,
        observations: impl IntoIterator<
            Item = (
                RuntimeHistoryCoordinate,
                Option<Value>,
                Option<kernel_schema::SemanticRuleExpr>,
            ),
        >,
    ) -> Option<Self> {
        let mut coordinates = BTreeSet::new();
        let mut exact_values = BTreeMap::new();
        let mut preservation_rules =
            BTreeMap::<RuntimeHistoryCoordinate, kernel_schema::SemanticRuleExpr>::new();
        for (coordinate, value, rule) in observations {
            coordinates.insert(coordinate.clone());
            if let Some(value) = value {
                exact_values.insert(coordinate.clone(), value);
            }
            if let Some(rule) = rule {
                preservation_rules
                    .entry(coordinate)
                    .and_modify(|existing| {
                        *existing = kernel_schema::SemanticRuleExpr::And(vec![
                            existing.clone(),
                            rule.clone(),
                        ]);
                    })
                    .or_insert(rule);
            }
        }
        if coordinates.is_empty() {
            return None;
        }
        Some(Self {
            source_revision,
            coordinates: coordinates
                .into_iter()
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            exact_values,
            preservation_rules,
            joint_groups: Box::new([]),
        })
    }

    #[must_use]
    pub fn with_exact_values_rules_and_groups(
        source_revision: RevisionId,
        observations: impl IntoIterator<
            Item = (
                RuntimeHistoryCoordinate,
                Option<Value>,
                Option<kernel_schema::SemanticRuleExpr>,
            ),
        >,
        groups: impl IntoIterator<Item = RuntimeJointCausalObservationGroup>,
    ) -> Option<Self> {
        let mut footprint = Self::with_exact_values_and_rules(source_revision, observations)
            .unwrap_or(Self {
                source_revision,
                coordinates: Box::new([]),
                exact_values: BTreeMap::new(),
                preservation_rules: BTreeMap::new(),
                joint_groups: Box::new([]),
            });
        let mut groups = groups.into_iter().collect::<Vec<_>>();
        groups.sort_by_key(|group| group.group_id);
        groups.dedup_by_key(|group| group.group_id);
        let mut coordinates = footprint
            .coordinates
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        for group in &groups {
            for field in group.observed_fields.keys() {
                coordinates.insert(RuntimeHistoryCoordinate::Field {
                    field: *field,
                    owner: group.owner,
                });
                coordinates.insert(RuntimeHistoryCoordinate::ObjectField {
                    relation: group.relation,
                    owner: group.owner,
                    field: *field,
                });
            }
        }
        footprint.coordinates = coordinates
            .into_iter()
            .collect::<Vec<_>>()
            .into_boxed_slice();
        footprint.joint_groups = groups.into_boxed_slice();
        (!footprint.coordinates.is_empty()).then_some(footprint)
    }

    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }

    #[must_use]
    pub fn coordinates(&self) -> &[RuntimeHistoryCoordinate] {
        &self.coordinates
    }

    #[must_use]
    pub fn exact_value(&self, coordinate: &RuntimeHistoryCoordinate) -> Option<&Value> {
        self.exact_values.get(coordinate)
    }

    #[must_use]
    pub fn preservation_rule(
        &self,
        coordinate: &RuntimeHistoryCoordinate,
    ) -> Option<&kernel_schema::SemanticRuleExpr> {
        self.preservation_rules.get(coordinate)
    }

    #[must_use]
    pub fn joint_groups(&self) -> &[RuntimeJointCausalObservationGroup] {
        &self.joint_groups
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuntimeHistoryFootprint {
    pub writes: BTreeMap<RuntimeHistoryCoordinate, kernel_change::RewriteActionLaw>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeHistoryRebaseCertificate {
    pub effect_id: u128,
    pub original_target_revision: RevisionId,
    pub current_revision: RevisionId,
    pub intervening_effects: Vec<u128>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeHistoryRebaseConflict {
    pub effect_id: u128,
    pub current_revision: RevisionId,
    pub conflicting_effects: Vec<u128>,
    pub coordinates: Vec<RuntimeHistoryCoordinate>,
    pub opaque_effects: Vec<u128>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeHistoryRebaseOutcome {
    Certified(RuntimeHistoryRebaseCertificate),
    Conflict(RuntimeHistoryRebaseConflict),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeTransitionRebaseCertificate {
    pub source_revision: RevisionId,
    pub current_revision: RevisionId,
    pub intervening_effect_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeTransitionRebaseConflict {
    pub source_revision: RevisionId,
    pub current_revision: RevisionId,
    pub conflicting_effects: Vec<u128>,
    pub coordination_effects: Vec<u128>,
    pub coordinates: Vec<RuntimeHistoryCoordinate>,
    pub opaque_effects: Vec<u128>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeTransitionRebaseOutcome {
    Certified(RuntimeTransitionRebaseCertificate),
    Conflict(RuntimeTransitionRebaseConflict),
}

fn durable_model_delta_is_empty(delta: &DurableModelDelta) -> bool {
    delta.carriers.is_empty()
        && delta.fields.is_empty()
        && delta.lifecycle_entities_inserted.is_empty()
        && delta.lifecycle_entities_removed.is_empty()
        && delta.lifecycle_roots_inserted.is_empty()
        && delta.lifecycle_roots_removed.is_empty()
        && delta.lifecycle_keeps_alive.is_empty()
}

impl RuntimeHistoryEffect {
    /// Returns the relation mutations as a transient row view.
    ///
    /// Carrier-framed history does not retain a second `Vec<Value>` payload world:
    /// `relation_mutations` keeps only authorization/object-field metadata and this
    /// accessor borrows the committed row payload for durable effects. Carrier
    /// transitions require a transient compatibility view until their consumers
    /// accept source-native mutation receipts.
    #[must_use]
    pub fn relation_mutations_view(
        &self,
    ) -> std::borrow::Cow<'_, [RuntimeHistoryRelationMutation]> {
        let Some(carrier_effect) = self.carrier_effect.as_ref() else {
            return std::borrow::Cow::Borrowed(&self.relation_mutations);
        };

        let mut by_relation = self
            .relation_mutations
            .iter()
            .map(|mutation| {
                (
                    mutation.relation,
                    RuntimeHistoryRelationMutation {
                        relation: mutation.relation,
                        inserted: Vec::new(),
                        removed: Vec::new(),
                        object_field_writes: mutation.object_field_writes.clone(),
                        authorization: mutation.authorization,
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();

        for mutation in carrier_effect.mutations() {
            let (relation, inserted, removed) = match mutation {
                kernel_semantics::CarrierMutation::Create { new } => {
                    let kernel_model::CarrierOwner::Relation(relation) = new.owner() else {
                        continue;
                    };
                    (relation, new.relation_row(), None)
                }
                kernel_semantics::CarrierMutation::Update { source, old, new } => {
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        continue;
                    };
                    (relation, new.relation_row(), old.relation_row())
                }
                kernel_semantics::CarrierMutation::Delete { source, old } => {
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        continue;
                    };
                    (relation, None, old.relation_row())
                }
            };
            let entry =
                by_relation
                    .entry(relation)
                    .or_insert_with(|| RuntimeHistoryRelationMutation {
                        relation,
                        inserted: Vec::new(),
                        removed: Vec::new(),
                        object_field_writes: Vec::new(),
                        authorization: kernel_durability::DurableRelationAuthorization::default(),
                    });
            if let Some(row) = inserted {
                entry.inserted.push(row.clone());
            }
            if let Some(row) = removed {
                entry.removed.push(row.clone());
            }
        }
        std::borrow::Cow::Owned(
            by_relation
                .into_values()
                .filter(|mutation| {
                    !mutation.inserted.is_empty()
                        || !mutation.removed.is_empty()
                        || !mutation.object_field_writes.is_empty()
                })
                .collect(),
        )
    }

    #[must_use]
    pub fn retains_legacy_relation_rows(&self) -> bool {
        self.carrier_effect.is_none()
    }

    pub(crate) fn with_carrier_effect(
        mut self,
        carrier_effect: Option<kernel_semantics::CarrierCommitEffect>,
    ) -> Self {
        self.carrier_effect = carrier_effect;
        self
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn from_durable(record: &DurableRevisionEffectRecord) -> Self {
        let semantic_change = record.semantic_change_event();
        let schema_migration_program = match &record.change {
            kernel_durability::DurableRevisionChange::SchemaMigration => match &record.intent {
                DurableTransactionIntent::SchemaMigration { program, .. } => Some(program.clone()),
                _ => None,
            },
            _ => None,
        };
        let kind = match &record.intent {
            DurableTransactionIntent::RelationData { .. } => RuntimeHistoryEffectKind::RelationData,
            DurableTransactionIntent::RelationRewrite { .. } => {
                RuntimeHistoryEffectKind::RelationRewrite
            }
            DurableTransactionIntent::RelationResolution { .. } => {
                RuntimeHistoryEffectKind::RelationResolution
            }
            DurableTransactionIntent::MixedRevision { .. } => {
                RuntimeHistoryEffectKind::MixedRevision
            }
            DurableTransactionIntent::FullRevision { .. } => RuntimeHistoryEffectKind::FullRevision,
            DurableTransactionIntent::SchemaMigration { .. } => {
                RuntimeHistoryEffectKind::SchemaMigration
            }
        };
        let intent_relation_mutations = match &record.intent {
            DurableTransactionIntent::RelationData {
                relation_mutations, ..
            }
            | DurableTransactionIntent::RelationRewrite {
                relation_mutations, ..
            }
            | DurableTransactionIntent::RelationResolution {
                relation_mutations, ..
            }
            | DurableTransactionIntent::MixedRevision {
                relation_mutations, ..
            } => relation_mutations.as_slice(),
            DurableTransactionIntent::FullRevision { .. }
            | DurableTransactionIntent::SchemaMigration { .. } => &[],
        };
        let (relation_mutations, model_delta, model_complement) = match &record.change {
            kernel_durability::DurableRevisionChange::RelationData {
                relation_mutations,
                carrier_effect,
                ..
            } => (
                if carrier_effect.is_some() && relation_mutations.is_empty() {
                    intent_relation_mutations
                } else {
                    relation_mutations.as_slice()
                },
                None,
                None,
            ),
            kernel_durability::DurableRevisionChange::MixedRevision {
                relation_mutations,
                model_delta,
                model_complement,
                carrier_effect,
                ..
            } => (
                if carrier_effect.is_some() && relation_mutations.is_empty() {
                    intent_relation_mutations
                } else {
                    relation_mutations.as_slice()
                },
                Some(model_delta.clone()),
                model_complement.as_deref().cloned(),
            ),
            kernel_durability::DurableRevisionChange::FullRevision
            | kernel_durability::DurableRevisionChange::FullRevisionAndMaterializations
            | kernel_durability::DurableRevisionChange::SchemaMigration => {
                (&[] as &[DurableRelationMutation], None, None)
            }
        };
        let reversibility = match kind {
            RuntimeHistoryEffectKind::RelationData
            | RuntimeHistoryEffectKind::RelationRewrite
            | RuntimeHistoryEffectKind::RelationResolution => {
                RuntimeHistoryReversibility::ExactPlanInverse
            }
            RuntimeHistoryEffectKind::MixedRevision => {
                let delta = model_delta
                    .as_ref()
                    .expect("mixed durable change has model delta");
                if durable_model_delta_is_empty(delta) || model_complement.is_some() {
                    RuntimeHistoryReversibility::ExactPlanInverse
                } else {
                    RuntimeHistoryReversibility::ComplementRequired
                }
            }
            RuntimeHistoryEffectKind::FullRevision | RuntimeHistoryEffectKind::SchemaMigration => {
                RuntimeHistoryReversibility::NonPlanTransition
            }
        };
        debug_assert_eq!(
            record.kind(),
            match kind {
                RuntimeHistoryEffectKind::RelationData => DurableEffectKind::RelationData,
                RuntimeHistoryEffectKind::RelationRewrite => DurableEffectKind::RelationRewrite,
                RuntimeHistoryEffectKind::RelationResolution =>
                    DurableEffectKind::RelationResolution,
                RuntimeHistoryEffectKind::MixedRevision => DurableEffectKind::MixedRevision,
                RuntimeHistoryEffectKind::FullRevision => DurableEffectKind::FullRevision,
                RuntimeHistoryEffectKind::SchemaMigration => DurableEffectKind::SchemaMigration,
            }
        );
        let carrier_effect = match &record.change {
            kernel_durability::DurableRevisionChange::RelationData { carrier_effect, .. }
            | kernel_durability::DurableRevisionChange::MixedRevision { carrier_effect, .. } => {
                carrier_effect.clone()
            }
            _ => None,
        };
        let retain_legacy_rows = carrier_effect.is_none();
        Self {
            effect_id: record.id.0,
            prerequisites: record.prerequisites.iter().map(|id| id.0).collect(),
            transaction_id: record.transaction_id,
            source_revision: record.source_revision,
            target_revision: record.target_revision,
            kind,
            reversibility,
            carrier_effect,
            relation_mutations: relation_mutations
                .iter()
                .map(|mutation| RuntimeHistoryRelationMutation {
                    relation: mutation.relation,
                    inserted: if retain_legacy_rows {
                        mutation.inserted.clone()
                    } else {
                        Vec::new()
                    },
                    removed: if retain_legacy_rows {
                        mutation.removed.clone()
                    } else {
                        Vec::new()
                    },
                    object_field_writes: mutation.object_field_writes.clone(),
                    authorization: mutation.authorization,
                })
                .collect(),
            model_delta,
            model_complement,
            semantic_change,
            schema_migration_program,
            causal_observations: record
                .intent
                .causal_observations()
                .iter()
                .map(runtime_causal_observation_coordinate)
                .collect(),
            causal_observation_values: record
                .intent
                .causal_observations()
                .iter()
                .filter_map(|observation| {
                    runtime_causal_observation_exact_value(observation)
                        .map(|value| (runtime_causal_observation_coordinate(observation), value))
                })
                .collect(),
            causal_observation_predicates: record
                .intent
                .causal_observations()
                .iter()
                .filter_map(|observation| {
                    runtime_causal_observation_predicate(observation).map(|predicate| {
                        (
                            runtime_causal_observation_coordinate(observation),
                            predicate,
                        )
                    })
                })
                .collect(),
            causal_observation_groups: record
                .intent
                .causal_observation_groups()
                .iter()
                .map(runtime_causal_observation_group)
                .collect(),
            relational_causal_observations: record.intent.relational_causal_observations().to_vec(),
        }
    }
}

#[derive(Debug)]
pub enum RuntimeHistoricalSnapshotError {
    Durability(DurabilityError),
    Recovery(RuntimeRecoveryError),
    Runtime(PhysicalExecutionError),
    Revision(kernel_revision::RevisionError),
    Unavailable { revision: RevisionId },
    EffectUnavailable { effect_id: u128 },
    EffectNotReversible { effect_id: u128 },
}

impl From<DurabilityError> for RuntimeHistoricalSnapshotError {
    fn from(value: DurabilityError) -> Self {
        Self::Durability(value)
    }
}

impl From<RuntimeRecoveryError> for RuntimeHistoricalSnapshotError {
    fn from(value: RuntimeRecoveryError) -> Self {
        Self::Recovery(value)
    }
}

impl From<PhysicalExecutionError> for RuntimeHistoricalSnapshotError {
    fn from(value: PhysicalExecutionError) -> Self {
        Self::Runtime(value)
    }
}

impl From<kernel_revision::RevisionError> for RuntimeHistoricalSnapshotError {
    fn from(value: kernel_revision::RevisionError) -> Self {
        Self::Revision(value)
    }
}

static NEXT_RUNTIME_ROOT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn allocate_runtime_root_id() -> Result<u64, PhysicalExecutionError> {
    NEXT_RUNTIME_ROOT_ID
        .fetch_update(
            std::sync::atomic::Ordering::Relaxed,
            std::sync::atomic::Ordering::Relaxed,
            |current| current.checked_add(1),
        )
        .map_err(|_| PhysicalExecutionError::RuntimeRootIdentityExhausted)
}

/// One normalized base-relation mutation participating in a logical revision.
/// A revision batch may contain several relations, but at most one mutation per
/// relation; callers normalize multiple edits to one relation before prepare.
pub struct RevisionRelationMutation<'a> {
    pub relation: SemanticId,
    pub delta: &'a RelationDelta,
    pub object_field_writes: &'a [kernel_durability::DurableObjectFieldWrite],
    pub authorization: kernel_durability::DurableRelationAuthorization,
}

/// Policy for a group which cannot fit the remaining migration lease.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevisionGroupAdmission1215 {
    Reject,
    Park,
}

/// One source-native atomic revision group member.
/// The model complement is issued from the preceding private root, not supplied by the caller.
pub struct RevisionGroupMember1214<'a> {
    pub transaction_id: ClientTransactionId,
    pub target_revision: RevisionId,
    pub mutations: &'a [RevisionRelationMutation<'a>],
    pub model_delta: Option<&'a DurableModelDelta>,
    pub cascade: bool,
    pub historical_inverse1217: Option<(u128, RevisionId)>,
    pub guard1219: Option<&'a RuntimeGuardObservationFootprint>,
    pub relational1219: &'a [RuntimeRelationalCausalObservation],
    pub observation_formation1227: Option<&'a RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>>,
}

impl RevisionRelationMutation<'_> {
    #[must_use]
    pub fn validation_footprint(&self) -> kernel_validation::RelationMutationFootprint {
        if !self.object_field_writes.is_empty()
            && self.authorization == kernel_durability::DurableRelationAuthorization::default()
            && self.delta.removed.len() == self.delta.inserted.len()
        {
            return kernel_validation::RelationMutationFootprint::fields(
                self.object_field_writes.iter().map(|write| write.field),
            );
        }
        kernel_validation::RelationMutationFootprint::full()
    }
}

/// Failure while deriving an exact logical target Revision from one immutable
/// runtime snapshot plus source-relative relation deltas.
#[derive(Debug, PartialEq, Eq)]
pub enum RuntimeRevisionDerivationError {
    Runtime(PhysicalExecutionError),
    Revision(kernel_revision::RevisionError),
}

impl From<PhysicalExecutionError> for RuntimeRevisionDerivationError {
    fn from(value: PhysicalExecutionError) -> Self {
        Self::Runtime(value)
    }
}

impl From<kernel_revision::RevisionError> for RuntimeRevisionDerivationError {
    fn from(value: kernel_revision::RevisionError) -> Self {
        Self::Revision(value)
    }
}

/// One intent-bearing relation rewrite participating in a logical revision.
/// The embedded Γ-validated delta remains the DTC/physical maintenance effect;
/// Rewrite identity/law identity are preserved independently.
pub struct RevisionRelationRewrite<'a, I = Value> {
    pub relation: SemanticId,
    pub rewrite: &'a PreparedRelationRewrite<I>,
}

pub struct RevisionRewriteTransitionRequest<'a, I = Value> {
    pub target_revision: &'a kernel_revision::Revision,
    pub rewrites: &'a [RevisionRelationRewrite<'a, I>],
    pub registry: &'a kernel_semantics::SemanticRegistry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeRewriteIntent {
    pub spec: RewriteSpecId,
    pub law_set: RewriteLawSetId,
}

/// One maintained query registered under the authoritative runtime revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeMaterializationSpec {
    pub id: kernel_types::MaterializationId,
    pub query: RelExpr,
}

/// Logical descriptor carried across the pre-durable seal boundary.
///
/// It intentionally contains semantic relation deltas rather than physical row
/// handles/layout mutations. A later WAL layer can serialize this descriptor
/// without making reconstructible physical state durable authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionCommitDescriptor {
    source_revision: RevisionId,
    // Independently source-certified schema/semantic identity, never row payload.
    // The only full target Revision belongs to PreparedRuntimeRevisionTransition.candidate.
    target: kernel_revision::RevisionSemanticHead,
    // Explicit legacy full-revision wire source. Until full-revision WAL
    // stops serializing the original Carrier/row representation, encoding
    // from the runtime-rebased candidate changes retry/idempotency identity.
    // Rooted RelationData/MixedRevision must never populate this field.
    full_revision_wire_source: Option<Box<kernel_revision::Revision>>,
    change: RevisionCommitChange,
    /// Exact Carrier transition authority for migrated Single-Carrier slices.
    /// This is process-local publication/history metadata; durability still
    /// carries the compatibility relation mutation encoding until its own
    /// Carrier framing cut-over is complete.
    carrier_effect: Option<kernel_semantics::CarrierCommitEffect>,
    rewrite_intents: BTreeMap<SemanticId, RuntimeRewriteIntent>,
    object_field_writes: BTreeMap<SemanticId, Vec<kernel_durability::DurableObjectFieldWrite>>,
    relation_authorizations: BTreeMap<SemanticId, kernel_durability::DurableRelationAuthorization>,
    causal_observations: Vec<RuntimeHistoryCoordinate>,
    causal_observation_values: BTreeMap<RuntimeHistoryCoordinate, Value>,
    causal_observation_predicates:
        BTreeMap<RuntimeHistoryCoordinate, kernel_schema::SemanticRuleExpr>,
    causal_observation_groups: Vec<RuntimeJointCausalObservationGroup>,
    relational_causal_observations: Vec<RuntimeRelationalCausalObservation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevisionCommitChange {
    RelationData {
        semantic_revision: kernel_types::SemanticRevision,
        relation_deltas: BTreeMap<SemanticId, RelationDelta>,
    },
    /// Full logical revision authority with incremental physical relation
    /// publication. Durable recovery retains the exact target revision because
    /// lifecycle/carrier/field changes are not derivable from relation deltas.
    MixedRevision {
        semantic_revision: kernel_types::SemanticRevision,
        relation_deltas: BTreeMap<SemanticId, RelationDelta>,
        model_delta: DurableModelDelta,
        model_complement: Box<DurableModelDelta>,
    },
    FullRevision,
    FullRevisionAndMaterializations {
        materializations: Vec<DurableMaterializationSpec>,
    },
}

impl RevisionCommitDescriptor {
    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }

    #[must_use]
    pub fn target_revision(&self) -> RevisionId {
        self.target.id()
    }

    #[must_use]
    pub fn target(&self) -> &kernel_revision::RevisionSemanticHead {
        &self.target
    }

    #[must_use]
    pub const fn change(&self) -> &RevisionCommitChange {
        &self.change
    }

    #[must_use]
    pub const fn carrier_effect(&self) -> Option<&kernel_semantics::CarrierCommitEffect> {
        self.carrier_effect.as_ref()
    }

    #[must_use]
    pub const fn rewrite_intents(&self) -> &BTreeMap<SemanticId, RuntimeRewriteIntent> {
        &self.rewrite_intents
    }

    #[must_use]
    pub fn relation_authorization(&self, relation: SemanticId) -> kernel_durability::DurableRelationAuthorization {
        self.relation_authorizations.get(&relation).copied().unwrap_or_default()
    }

    #[must_use]
    pub fn causal_observations(&self) -> &[RuntimeHistoryCoordinate] {
        &self.causal_observations
    }

    #[must_use]
    pub fn causal_observation_exact_value(
        &self,
        coordinate: &RuntimeHistoryCoordinate,
    ) -> Option<&Value> {
        self.causal_observation_values.get(coordinate)
    }

    #[must_use]
    pub fn causal_observation_preservation_rule(
        &self,
        coordinate: &RuntimeHistoryCoordinate,
    ) -> Option<&kernel_schema::SemanticRuleExpr> {
        self.causal_observation_predicates.get(coordinate)
    }

    #[must_use]
    pub fn causal_observation_groups(&self) -> &[RuntimeJointCausalObservationGroup] {
        &self.causal_observation_groups
    }

    #[must_use]
    pub fn relational_causal_observations(&self) -> &[RuntimeRelationalCausalObservation] {
        &self.relational_causal_observations
    }

    #[must_use]
    pub const fn semantic_revision(&self) -> Option<kernel_types::SemanticRevision> {
        match &self.change {
            RevisionCommitChange::RelationData {
                semantic_revision, ..
            }
            | RevisionCommitChange::MixedRevision {
                semantic_revision, ..
            } => Some(*semantic_revision),
            RevisionCommitChange::FullRevision
            | RevisionCommitChange::FullRevisionAndMaterializations { .. } => None,
        }
    }

    #[must_use]
    pub fn relation_deltas(&self) -> Option<&BTreeMap<SemanticId, RelationDelta>> {
        match &self.change {
            RevisionCommitChange::RelationData {
                relation_deltas, ..
            }
            | RevisionCommitChange::MixedRevision {
                relation_deltas, ..
            } => Some(relation_deltas),
            RevisionCommitChange::FullRevision
            | RevisionCommitChange::FullRevisionAndMaterializations { .. } => None,
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    pub fn durable_descriptor(
        &self,
        target: &kernel_revision::Revision,
        transaction_id: ClientTransactionId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<DurableRevisionDescriptor, DurabilityError> {
        if target.id() != self.target.id()
            || !self
                .target
                .schema_binding()
                .same_authority(target.schema_binding())
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "target semantic authority differs from source-issued descriptor head",
            });
        }
        match &self.change {
            RevisionCommitChange::RelationData {
                semantic_revision,
                relation_deltas,
            } => {
                let relation_mutations = relation_deltas
                    .iter()
                    .map(|(&relation, delta)| DurableRelationMutation {
                        relation,
                        inserted: delta.inserted.clone(),
                        removed: delta.removed.clone(),
                        object_field_writes: self
                            .object_field_writes
                            .get(&relation)
                            .cloned()
                            .unwrap_or_default(),
                        authorization: self
                            .relation_authorizations
                            .get(&relation)
                            .copied()
                            .unwrap_or_default(),
                    })
                    .collect();
                if self.rewrite_intents.is_empty() {
                    Ok(
                        DurableRevisionDescriptor::relation_data_with_carrier_authority(
                            transaction_id,
                            self.source_revision,
                            &self.target,
                            *semantic_revision,
                            relation_mutations,
                            self.carrier_effect.clone(),
                            registry,
                        )?,
                    )
                } else {
                    let rewrite_intents = self
                        .rewrite_intents
                        .iter()
                        .map(|(&relation, intent)| DurableRelationRewriteIntent {
                            relation,
                            rewrite_spec: intent.spec.0,
                            law_set: intent.law_set.0,
                        })
                        .collect();
                    Ok(DurableRevisionDescriptor::relation_rewrites(
                        transaction_id,
                        self.source_revision,
                        &self.target,
                        *semantic_revision,
                        relation_mutations,
                        rewrite_intents,
                        registry,
                    )?
                    .with_carrier_effect(self.carrier_effect.clone()))
                }
            }
            RevisionCommitChange::MixedRevision {
                semantic_revision,
                relation_deltas,
                model_delta,
                model_complement,
            } => {
                let relation_mutations = relation_deltas
                    .iter()
                    .map(|(&relation, delta)| DurableRelationMutation {
                        relation,
                        inserted: delta.inserted.clone(),
                        removed: delta.removed.clone(),
                        object_field_writes: self
                            .object_field_writes
                            .get(&relation)
                            .cloned()
                            .unwrap_or_default(),
                        authorization: self
                            .relation_authorizations
                            .get(&relation)
                            .copied()
                            .unwrap_or_default(),
                    })
                    .collect();
                DurableRevisionDescriptor::mixed_revision_with_carrier_authority(
                    transaction_id,
                    self.source_revision,
                    &self.target,
                    *semantic_revision,
                    relation_mutations,
                    model_delta.clone(),
                    model_complement.as_ref().clone(),
                    self.carrier_effect.clone(),
                    registry,
                )
                .map_err(DurabilityError::Encode)
            }
            RevisionCommitChange::FullRevision => DurableRevisionDescriptor::full_revision(
                transaction_id,
                self.source_revision,
                self.full_revision_wire_source.as_deref().ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "full revision requires original wire representation",
                })?,
                registry,
            )
            .map_err(DurabilityError::Encode),
            RevisionCommitChange::FullRevisionAndMaterializations { materializations } => {
                DurableRevisionDescriptor::full_revision_and_materializations(
                    transaction_id,
                    self.source_revision,
                    self.full_revision_wire_source.as_deref().ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "full revision with materializations requires original wire representation",
                    })?,
                    materializations,
                    registry,
                )
                .map_err(DurabilityError::Encode)
            }
        }
    }

    pub fn durable_resolution_descriptor(
        &self,
        target: &kernel_revision::Revision,
        transaction_id: ClientTransactionId,
        causal_parents: Vec<RevisionId>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<DurableRevisionDescriptor, DurabilityError> {
        if target.id() != self.target.id()
            || !self
                .target
                .schema_binding()
                .same_authority(target.schema_binding())
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "resolution target differs from source-issued semantic head",
            });
        }
        let RevisionCommitChange::RelationData {
            semantic_revision,
            relation_deltas,
        } = &self.change
        else {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable resolution requires relation-data change",
            });
        };
        if self.rewrite_intents.is_empty() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable resolution requires exact Rewrite intent",
            });
        }
        let relation_mutations = relation_deltas
            .iter()
            .map(|(&relation, delta)| DurableRelationMutation {
                relation,
                inserted: delta.inserted.clone(),
                removed: delta.removed.clone(),
                object_field_writes: Vec::new(),
                authorization: self
                    .relation_authorizations
                    .get(&relation)
                    .copied()
                    .unwrap_or_default(),
            })
            .collect();
        let rewrite_intents = self
            .rewrite_intents
            .iter()
            .map(|(&relation, intent)| DurableRelationRewriteIntent {
                relation,
                rewrite_spec: intent.spec.0,
                law_set: intent.law_set.0,
            })
            .collect();
        DurableRevisionDescriptor::relation_resolution(
            transaction_id,
            self.source_revision,
            &self.target,
            *semantic_revision,
            DurableRelationResolution {
                relation_mutations,
                rewrite_intents,
                causal_parents,
            },
            registry,
        )
        .map(|descriptor| descriptor.with_carrier_effect(self.carrier_effect.clone()))
        .map_err(DurabilityError::Encode)
    }
}

/// Exact field/model intent formed in one semantic epoch and eligible for
/// certified transport through one or more durable schema migrations.
///
/// `formation_semantic_revision` is part of client identity, while the guard
/// footprint is formation-world proof material and is deliberately separate
/// from `client_guard_digest`. When this request crosses its first schema
/// boundary, that guard authority ends at the formation seal; it is not
/// transported into later schema epochs.
pub struct SchemaAwareFieldTransitionRequest<'a> {
    pub formation_revision: RevisionId,
    pub formation_semantic_revision: kernel_types::SemanticRevision,
    pub client_model_delta: &'a DurableModelDelta,
    pub guard_observation: Option<&'a RuntimeGuardObservationFootprint>,
    pub client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
}

/// One kernel-certified current-world publication prepared from an exact relation intent
/// formed in an older semantic epoch. Effect transport and required-authority transport are
/// derived in the same retained-epoch walk and are bound to `authorized_head_revision`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuntimeModelAuthorityFootprint {
    pub carrier_presence: BTreeSet<SemanticId>,
    pub carrier_members: BTreeSet<(SemanticId, kernel_types::EntityId)>,
    pub lifecycle_entities: BTreeSet<kernel_types::EntityId>,
    pub lifecycle_roots: BTreeSet<kernel_types::EntityId>,
    pub keeps_alive_presence: BTreeSet<kernel_types::EntityId>,
    pub keeps_alive_edges: BTreeSet<(kernel_types::EntityId, kernel_types::EntityId)>,
}

#[derive(Debug, Clone)]
pub struct PreparedSchemaAwarePublication {
    pub formation_revision: RevisionId,
    pub formation_semantic_revision: kernel_types::SemanticRevision,
    pub authorized_head_revision: RevisionId,
    pub intervening_effect_count: usize,
    pub relation_writes: BTreeSet<SemanticId>,
    pub field_writes: BTreeSet<(SemanticId, SemanticId)>,
    pub relation_authorizations:
        BTreeMap<SemanticId, kernel_durability::DurableRelationAuthorization>,
    pub model_authority: RuntimeModelAuthorityFootprint,
    pub client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
    pub(crate) source_model_delta: DurableModelDelta,
    pub(crate) current_model_delta: DurableModelDelta,
    pub(crate) publication_guard: Option<RuntimeGuardObservationFootprint>,
    pub(crate) source_mutations: Vec<(
        SemanticId,
        RelationDelta,
        kernel_durability::DurableRelationAuthorization,
    )>,
    pub(crate) current_mutations: Vec<(
        SemanticId,
        RelationDelta,
        kernel_durability::DurableRelationAuthorization,
    )>,
}

/// Bounded proof material for the semantic world in which a stale client intent was formed.
///
/// The witness is derived from the current root plus retained schema-epoch authority; constructing
/// it never materializes the historical database state at `formation_revision`.
#[derive(Debug, Clone)]
pub struct SchemaAwareFormationContextWitness {
    pub(crate) formation_revision: RevisionId,
    pub(crate) authorized_head_revision: RevisionId,
    pub(crate) semantic_context: kernel_schema::SemanticContext,
    retained_epochs: Vec<Arc<RuntimeRetainedSchemaEpoch>>,
}

/// Verified current-world bridge chain from one retained source schema language
/// to the authoritative head schema. It contains semantic transport certificates
/// only; no historical database state is reconstructed or exposed as current.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentSchemaBridge {
    source_context: kernel_schema::SemanticContext,
    target_context: kernel_schema::SemanticContext,
    steps: Vec<kernel_transport::SchemaBridge>,
}

impl CurrentSchemaBridge {
    pub(crate) fn new(
        source_context: kernel_schema::SemanticContext,
        target_context: kernel_schema::SemanticContext,
        steps: Vec<kernel_transport::SchemaBridge>,
    ) -> Option<Self> {
        if let Some(first) = steps.first() {
            if first.source() != &source_context
                || steps
                    .last()
                    .is_none_or(|last| last.target() != &target_context)
                || steps
                    .windows(2)
                    .any(|pair| pair[0].target() != pair[1].source())
            {
                return None;
            }
        } else if source_context != target_context {
            return None;
        }
        Some(Self {
            source_context,
            target_context,
            steps,
        })
    }

    #[must_use]
    pub const fn source_context(&self) -> &kernel_schema::SemanticContext {
        &self.source_context
    }

    #[must_use]
    pub const fn target_context(&self) -> &kernel_schema::SemanticContext {
        &self.target_context
    }

    #[must_use]
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    /// The verified migration chain; consumers may inspect each immutable hop.
    pub fn steps(&self) -> &[kernel_transport::SchemaBridge] {
        &self.steps
    }

    /// Retains the verified transport prefix ending at an immutable historical world.
    /// No reverse transport, numeric-revision inference, or new authority is created.
    #[must_use]
    pub fn prefix_to_context(&self, target: &kernel_schema::SemanticContext) -> Option<Self> {
        if &self.source_context == target {
            return Self::new(self.source_context.clone(), target.clone(), Vec::new());
        }
        let end = self.steps.iter().position(|step| step.target() == target)?;
        Self::new(
            self.source_context.clone(),
            target.clone(),
            self.steps[..=end].to_vec(),
        )
    }

    pub fn compile_read_exact(
        &self,
        source_query: &kernel_query::RelExpr,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_query::RelExpr, kernel_transport::TransportError> {
        let mut query = source_query.clone();
        for step in &self.steps {
            query = step.compile_read_exact(&query, registry)?;
        }
        Ok(query)
    }

    /// Transports one exact relation intent through every retained schema step.
    /// Each step is bounded to the existing exact row-local delta theorem; a
    /// global/query rewrite fails closed rather than reconstructing source state.
    pub fn transport_relation_delta_exact(
        &self,
        source_relation: SemanticId,
        delta: &RelationDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<(SemanticId, RelationDelta)>, kernel_transport::TransportError> {
        let mut effects = vec![(source_relation, delta.clone())];
        for step in &self.steps {
            let mut next = Vec::new();
            for (relation, effect) in effects {
                next.extend(step.transport_relation_delta_exact(relation, &effect, registry)?);
            }
            effects = next;
        }
        Ok(effects)
    }

    /// Transports the exact relation-column write footprint through the same
    /// bridge chain. Authorization remains a target-world concern; this method
    /// only derives semantic coordinates and never transports grants.
    pub fn transport_relation_write_footprint_exact(
        &self,
        source_relation: SemanticId,
        source_columns: &BTreeSet<SemanticId>,
    ) -> Result<
        Vec<kernel_transport::MigrationRelationWriteFootprint>,
        kernel_transport::TransportError,
    > {
        let mut footprints = vec![kernel_transport::MigrationRelationWriteFootprint {
            target_relation: source_relation,
            target_columns: source_columns.clone(),
        }];
        for step in &self.steps {
            let mut next = Vec::new();
            for footprint in footprints {
                next.extend(step.transport_relation_write_footprint_exact(
                    footprint.target_relation,
                    &footprint.target_columns,
                )?);
            }
            footprints = next;
        }
        Ok(footprints)
    }

    pub fn transport_relation_identity_exact(
        &self,
        source_relation: SemanticId,
    ) -> Result<SemanticId, kernel_transport::TransportError> {
        let mut relation = source_relation;
        for step in &self.steps {
            relation = step.transport_relation_identity_exact(relation)?;
        }
        Ok(relation)
    }

    /// Carries a source permission through every verified migration hop.
    /// Lifecycle coordinates cannot skip an intermediate object or ownership
    /// contract, even if the source and final relation IDs happen to match.
    pub fn transport_access_permission_exact(
        &self,
        source: kernel_schema::PermissionCoordinate,
    ) -> Result<kernel_schema::PermissionCoordinate, kernel_transport::TransportError> {
        let mut permission = source;
        for step in &self.steps {
            permission = step.transport_access_permission_exact(permission)?;
        }
        if self.steps.is_empty() {
            use kernel_schema::PermissionCoordinate as P;
            match permission {
                P::CreateObject { relation } | P::DeleteObject { relation } => {
                    self.transport_object_exact(relation)?;
                }
                P::AttachRelationship { relation }
                | P::DetachRelationship { relation }
                | P::MoveRelationship { relation } => {
                    self.transport_owned_relationship_exact(relation)?;
                }
                _ => {}
            }
        }
        Ok(permission)
    }

    pub fn transport_owned_relationship_exact(
        &self,
        source_relation: SemanticId,
    ) -> Result<kernel_schema::OwnedRelationshipDef, kernel_transport::TransportError> {
        if self.steps.is_empty() {
            if self.source_context != self.target_context {
                return Err(
                    kernel_transport::TransportError::UnrepresentableOwnedRelationship(
                        source_relation,
                    ),
                );
            }
            return self
                .target_context
                .schema
                .owned_relationship(source_relation)
                .cloned()
                .ok_or(
                    kernel_transport::TransportError::UnrepresentableOwnedRelationship(
                        source_relation,
                    ),
                );
        }
        let mut relation = source_relation;
        let mut target = None;
        for step in &self.steps {
            let definition = step.transport_owned_relationship_exact(relation)?;
            relation = definition.relation;
            target = Some(definition);
        }
        target.ok_or(
            kernel_transport::TransportError::UnrepresentableOwnedRelationship(source_relation),
        )
    }

    pub fn transport_object_exact(
        &self,
        source_relation: SemanticId,
    ) -> Result<kernel_schema::ObjectDef, kernel_transport::TransportError> {
        if self.steps.is_empty() {
            if self.source_context != self.target_context {
                return Err(kernel_transport::TransportError::UnrepresentableObject(
                    source_relation,
                ));
            }
            return self
                .target_context
                .schema
                .object(source_relation)
                .cloned()
                .ok_or(kernel_transport::TransportError::UnrepresentableObject(
                    source_relation,
                ));
        }
        let mut relation = source_relation;
        let mut result = None;
        for step in &self.steps {
            let definition = step.transport_object_exact(relation)?;
            relation = definition.relation;
            result = Some(definition);
        }
        result.ok_or(kernel_transport::TransportError::UnrepresentableObject(
            source_relation,
        ))
    }

    pub fn transport_field_identity_exact(
        &self,
        source_field: SemanticId,
    ) -> Result<SemanticId, kernel_transport::TransportError> {
        let mut field = source_field;
        for step in &self.steps {
            field = step.transport_field_identity_exact(field)?;
        }
        Ok(field)
    }
}

impl SchemaAwareFormationContextWitness {
    #[must_use]
    pub const fn formation_revision(&self) -> RevisionId {
        self.formation_revision
    }

    #[must_use]
    pub const fn authorized_head_revision(&self) -> RevisionId {
        self.authorized_head_revision
    }

    #[must_use]
    pub const fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        &self.semantic_context
    }
}

impl PreparedSchemaAwarePublication {
    #[must_use]
    pub const fn current_model_authority_footprint(&self) -> &RuntimeModelAuthorityFootprint {
        &self.model_authority
    }

    #[must_use]
    pub fn current_model_delta(&self) -> &DurableModelDelta {
        &self.current_model_delta
    }

    pub fn current_relation_deltas(
        &self,
    ) -> impl Iterator<
        Item = (
            SemanticId,
            &RelationDelta,
            kernel_durability::DurableRelationAuthorization,
        ),
    > + '_ {
        self.current_mutations
            .iter()
            .map(|(relation, delta, authorization)| (*relation, delta, *authorization))
    }
}

#[derive(Debug)]
pub enum DurableRuntimeCommitError {
    Runtime(PhysicalExecutionError),
    Recovery(RuntimeRecoveryError),
    MigrationTransport(kernel_transport::TransportError),
    PrepareDurability(DurabilityError),
    CommitDurabilityUncertain(DurabilityError),
    TransactionIdConflict {
        transaction_id: ClientTransactionId,
        committed_target: RevisionId,
        requested_target: RevisionId,
    },
    GuardDependencyConflict(RuntimeTransitionRebaseConflict),
    SchemaAwareTransitionConflict(RuntimeTransitionRebaseConflict),
    SchemaAwareTransitionUnavailable {
        revision: RevisionId,
    },
}

impl From<PhysicalExecutionError> for DurableRuntimeCommitError {
    fn from(value: PhysicalExecutionError) -> Self {
        Self::Runtime(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRuntimeCommitReceipt {
    pub durable: DurableCommitReceipt,
    pub publication: RuntimePublicationEffect,
}

#[derive(Debug, Clone)]
enum MaterializationOutputDelta {
    Rows(cfmd_allocator::PayloadBox<RelationDelta>),
    Exact {
        effect: cfmd_allocator::PayloadBox<kernel_query::ExactDelta<kernel_query::Row>>,
        result_type: kernel_query::RelType,
    },
    Product {
        effect: cfmd_allocator::PayloadBox<ProductPublication1128>,
        result_type: kernel_query::RelType,
    },
    GammaAnti {
        effect: cfmd_allocator::PayloadBox<kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierEffect>,
        result_type: kernel_query::RelType,
    },
}

impl MaterializationOutputDelta {
    fn checked_exact(effect: kernel_query::ExactDelta<kernel_query::Row>, result_type: kernel_query::RelType)
        -> Result<Self, kernel_query::RelQueryError> {
        use kernel_query::ExactDeltaView;
        let mut totals = [0usize; 2];
        let mut valid = true;
        effect.visit_exact(|weight, _| {
            let i = usize::from(weight.is_negative());
            let Some(total) = weight.magnitude().to_u64().and_then(|n| usize::try_from(n).ok())
                .and_then(|n| totals[i].checked_add(n)) else { valid = false; return; };
            // Preserve the existing explicit Vec output domain, including its byte limit.
            if total > (isize::MAX as usize) / std::mem::size_of::<kernel_query::Row>() { valid = false; }
            totals[i] = total;
        });
        if !valid { return Err(kernel_query::RelQueryError::DerivedIdentityExhausted); }
        Ok(Self::Exact { effect: cfmd_allocator::PayloadBox::new(effect), result_type })
    }
    fn result_type(&self) -> &kernel_query::RelType {
        match self {
            Self::Rows(delta) => &delta.result_type,
            Self::Exact { result_type, .. } | Self::GammaAnti { result_type, .. } | Self::Product { result_type, .. } => result_type,
        }
    }
    fn visit_weighted(&self, negative: bool, mut visit: impl FnMut(u64, &kernel_query::Row)) {
        use kernel_query::ExactDeltaView;
        match self {
            Self::Rows(delta) => {
                let rows = if negative { &delta.removed } else { &delta.inserted };
                for row in rows { visit(1, row); }
            }
            Self::Exact { effect, .. } => effect.visit_exact(|weight, row| {
                if !weight.is_zero() && weight.is_negative() == negative {
                    visit(weight.magnitude().to_u64().expect("checked exact output"), row);
                }
            }),
            Self::Product { effect, .. } => effect.visit_weighted(negative, visit),
            Self::GammaAnti { effect, .. } => {
                if negative { effect.visit_anti_rows(|_| {}, |row| visit(1, row)); }
                else { effect.visit_anti_rows(|row| visit(1, row), |_| {}); }
            }
        }
    }
    fn equal_rows(&self, other: &Self) -> bool {
        if self.result_type() != other.result_type() { return false; }
        fn runs(delta: &MaterializationOutputDelta, negative: bool) -> Vec<(u64, kernel_query::Row)> {
            let mut out: Vec<(u64, kernel_query::Row)> = Vec::new();
            delta.visit_weighted(negative, |mass, row| {
                if let Some((count, previous)) = out.last_mut()
                    && previous == row && let Some(total) = count.checked_add(mass) {
                    *count = total;
                } else { out.push((mass, row.clone())); }
            });
            out
        }
        [true, false].into_iter().all(|negative| runs(self, negative) == runs(other, negative))
    }
    fn materialize(&self) -> RelationDelta {
        match self {
            Self::Rows(delta) => return delta.as_ref().clone(),
            Self::GammaAnti { effect, result_type } => return effect.project_anti_delta(result_type.clone()),
            Self::Exact { .. } | Self::Product { .. } => {}
        }
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        self.visit_weighted(true, |mass, row| removed.extend(std::iter::repeat_n(row.clone(), mass as usize)));
        self.visit_weighted(false, |mass, row| inserted.extend(std::iter::repeat_n(row.clone(), mass as usize)));
        RelationDelta { removed, inserted, result_type: self.result_type().clone() }
    }
}

/// Exact publication output. Native Γ and weighted Blocker effects retain their
/// certified support transition, not an array of all changed output rows.
#[derive(Debug, Clone, Default)]
pub struct MaterializationOutputDeltaMap(PersistentOrdMap<kernel_types::MaterializationId, MaterializationOutputDelta>);

impl MaterializationOutputDeltaMap {
    fn new() -> Self { Self::default() }
    fn insert(&mut self, id: kernel_types::MaterializationId, delta: RelationDelta) {
        self.0.insert(id, MaterializationOutputDelta::Rows(cfmd_allocator::PayloadBox::new(delta)));
    }
    #[cfg(test)]
    pub(crate) fn test_insert_exact1124(&mut self, id: kernel_types::MaterializationId,
        effect: kernel_query::ExactDelta<kernel_query::Row>, result_type: kernel_query::RelType)
        -> Result<(), kernel_query::RelQueryError> {
        self.insert_effect(id, MaterializationOutputDelta::checked_exact(effect, result_type)?);
        Ok(())
    }
    fn insert_effect(&mut self, id: kernel_types::MaterializationId, effect: MaterializationOutputDelta) {
        self.0.insert(id, effect);
    }
    fn insert_gamma_anti(&mut self, id: kernel_types::MaterializationId,
        effect: kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierEffect,
        result_type: kernel_query::RelType) {
        self.0.insert(id, MaterializationOutputDelta::GammaAnti { effect: cfmd_allocator::PayloadBox::new(effect), result_type });
    }
    #[must_use]
    pub fn len(&self) -> usize { self.0.len() }
    #[must_use]
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    #[must_use]
    pub fn contains_key(&self, id: &kernel_types::MaterializationId) -> bool { self.0.contains_key(id) }
    pub(crate) fn result_type(&self, id: kernel_types::MaterializationId) -> Option<&kernel_query::RelType> {
        self.0.get(&id).map(MaterializationOutputDelta::result_type)
    }
    #[must_use]
    pub fn is_factorized(&self, id: kernel_types::MaterializationId) -> bool {
        matches!(self.0.get(&id), Some(MaterializationOutputDelta::GammaAnti { .. } | MaterializationOutputDelta::Exact { .. } | MaterializationOutputDelta::Product { .. }))
    }
    /// One visit per exact signed support entry (or unit for row/Γ sources).
    /// Negative and positive sections are separately ordered; removals precede births.
    pub fn visit_weighted_rows(&self, id: kernel_types::MaterializationId, negative: bool,
        visit: impl FnMut(u64, &kernel_query::Row)) -> bool {
        let Some(delta) = self.0.get(&id) else { return false; };
        delta.visit_weighted(negative, visit);
        true
    }
    /// Visit the compact coordinate ranges for a native product publication.
    /// Negative ranges are endpoint net-surplus coordinates, not FIFO victims.
    /// Returns false for non-product receipts without materializing their rows.
    pub fn visit_product_ranges1128(&self, id: kernel_types::MaterializationId, negative: bool,
        visit: impl FnMut(ProductOutputRange1128<'_>)) -> bool {
        let Some(MaterializationOutputDelta::Product { effect, .. }) = self.0.get(&id) else { return false; };
        effect.visit_ranges(negative, visit); true
    }
    pub fn product_mass1128(&self, id: kernel_types::MaterializationId, negative: bool) -> Option<u64> {
        let MaterializationOutputDelta::Product { effect, .. } = self.0.get(&id)? else { return None; };
        Some(effect.total(negative))
    }
    /// Streams exact output rows against the pinned endpoints, without building an output array.
    pub fn visit_rows(&self, id: kernel_types::MaterializationId,
        mut inserted: impl FnMut(&kernel_query::Row), mut removed: impl FnMut(&kernel_query::Row)) -> bool {
        match self.0.get(&id) {
            Some(MaterializationOutputDelta::Rows(delta)) => {
                delta.inserted.iter().for_each(&mut inserted);
                delta.removed.iter().for_each(&mut removed);
            }
            Some(MaterializationOutputDelta::GammaAnti { effect, .. }) => effect.visit_anti_rows(inserted, removed),
            Some(delta @ (MaterializationOutputDelta::Exact { .. } | MaterializationOutputDelta::Product { .. })) => {
                // Match the explicit Rows callback contract; ordered consumers
                // use the separate signed sections, removals before births.
                delta.visit_weighted(false, |mass, row| { for _ in 0..mass { inserted(row); } });
                delta.visit_weighted(true, |mass, row| { for _ in 0..mass { removed(row); } });
            }
            None => return false,
        }
        true
    }
    #[must_use]
    pub fn materialize_one(&self, id: kernel_types::MaterializationId) -> Option<RelationDelta> {
        self.0.get(&id).map(MaterializationOutputDelta::materialize)
    }
    #[must_use]
    pub fn materialize(&self) -> BTreeMap<kernel_types::MaterializationId, RelationDelta> {
        self.0.iter().map(|(&id, delta)| (id, delta.materialize())).collect()
    }
}

impl PartialEq for MaterializationOutputDeltaMap {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(&other.0).all(|((id, a), (other_id, b))| {
            id == other_id && match (a, b) {
                (MaterializationOutputDelta::Rows(a), MaterializationOutputDelta::Rows(b)) => a == b,
                (MaterializationOutputDelta::Exact { effect: a, result_type: at },
                 MaterializationOutputDelta::Exact { effect: b, result_type: bt }) if a == b => at == bt,
                (MaterializationOutputDelta::Product { effect: a, result_type: at },
                 MaterializationOutputDelta::Product { effect: b, result_type: bt }) if a == b => at == bt,
                (MaterializationOutputDelta::GammaAnti { effect: a, result_type: at },
                 MaterializationOutputDelta::GammaAnti { effect: b, result_type: bt }) if a.ptr_eq(b) => at == bt,
                _ => a.equal_rows(b),
            }
        })
    }
}
impl Eq for MaterializationOutputDeltaMap {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimePublicationEffect {
    Incremental(MaterializationOutputDeltaMap),
    Rebuilt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DurableRuntimeCommitOutcome {
    Committed(DurableRuntimeCommitReceipt),
    AlreadySatisfied { target_revision: RevisionId },
    AlreadyCommitted { target_revision: RevisionId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetainedHistoricalEpoch {
    effect_id: u128,
    source_revision: RevisionId,
    source_schema: kernel_types::SchemaRevisionId,
}

impl RetainedHistoricalEpoch {
    #[must_use]
    pub const fn effect_id(self) -> u128 {
        self.effect_id
    }

    #[must_use]
    pub const fn source_revision(self) -> RevisionId {
        self.source_revision
    }

    #[must_use]
    pub const fn source_schema(self) -> kernel_types::SchemaRevisionId {
        self.source_schema
    }
}

#[derive(Debug)]
pub enum DurableRuntimeCheckpointError {
    Runtime(PhysicalExecutionError),
    Recovery(RuntimeRecoveryError),
    Durability(DurabilityError),
    DurabilityUncertain(DurabilityError),
}

#[derive(Debug)]
pub enum DurableRuntimeHistoricalError {
    Durability(DurabilityError),
    Complement(kernel_durability::HistoricalComplementError),
    Restore(kernel_durability::HistoricalRestoreError),
}

impl From<DurabilityError> for DurableRuntimeHistoricalError {
    fn from(value: DurabilityError) -> Self {
        Self::Durability(value)
    }
}

impl From<kernel_durability::HistoricalComplementError> for DurableRuntimeHistoricalError {
    fn from(value: kernel_durability::HistoricalComplementError) -> Self {
        Self::Complement(value)
    }
}

impl From<kernel_durability::HistoricalRestoreError> for DurableRuntimeHistoricalError {
    fn from(value: kernel_durability::HistoricalRestoreError) -> Self {
        Self::Restore(value)
    }
}

impl From<PhysicalExecutionError> for DurableRuntimeCheckpointError {
    fn from(value: PhysicalExecutionError) -> Self {
        Self::Runtime(value)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RuntimeRecoveryError {
    Durability(DurabilityError),
    Runtime(PhysicalExecutionError),
    Revision(kernel_revision::RevisionError),
    MigrationTransport(kernel_transport::TransportError),
    BaseRevisionMismatch,
    SemanticRevisionMismatch,
    DurableHeadMismatch,
}

impl From<DurabilityError> for RuntimeRecoveryError {
    fn from(value: DurabilityError) -> Self {
        Self::Durability(value)
    }
}

impl From<kernel_durability::NativeCheckpointCertificationError1072> for RuntimeRecoveryError {
    fn from(value: kernel_durability::NativeCheckpointCertificationError1072) -> Self {
        match value {
            kernel_durability::NativeCheckpointCertificationError1072::Durability(error) => Self::Durability(error),
            kernel_durability::NativeCheckpointCertificationError1072::Semantic(error) => Self::Revision(error),
        }
    }
}

impl From<PhysicalExecutionError> for RuntimeRecoveryError {
    fn from(value: PhysicalExecutionError) -> Self {
        Self::Runtime(value)
    }
}

impl From<kernel_revision::RevisionError> for RuntimeRecoveryError {
    fn from(value: kernel_revision::RevisionError) -> Self {
        Self::Revision(value)
    }
}

/// Complete logical source->target revision transition request.
///
/// The target is an already validated `kernel_revision::Revision`. The source
/// revision and pinned semantic context come from the live runtime bundle.
pub(crate) struct RevisionTransitionRequest<'a> {
    pub target_revision: &'a kernel_revision::Revision,
    pub mutations: &'a [RevisionRelationMutation<'a>],
    pub registry: &'a kernel_semantics::SemanticRegistry,
}

/// One validated semantic revision endpoint whose relation component can be
/// published through the incremental physical delta path while lifecycle,
/// carrier and field state changes atomically with the same revision.
///
/// This is the general mixed-data counterpart of `RevisionTransitionRequest`:
/// the semantic context must remain pinned, the supplied relation mutations
/// must exactly explain every changed relation, but non-relation model state
/// is allowed to differ because it is already certified by `Revision::build`.
pub struct MixedRevisionTransitionRequest<'a> {
    pub source_revision: RevisionId,
    pub target_revision: &'a kernel_revision::Revision,
    pub mutations: &'a [RevisionRelationMutation<'a>],
    pub model_delta: &'a DurableModelDelta,
    /// Exact plan-time transition proof for a mixed Carrier-derived endpoint.
    /// Ordinary/public arbitrary-target requests leave this empty and retain
    /// endpoint replay validation.
    pub certified_transition: Option<&'a kernel_revision::CertifiedMixedTransitionProof>,
    pub registry: &'a kernel_semantics::SemanticRegistry,
}

/// Source-issued mixed transition admitted by the existing full-owner kernel.
/// The caller supplies only exact changes; the kernel derives the transient
/// semantic endpoint from its own source before entering the WAL protocol.
/// This is an intermediate cutover of the request boundary, not a rowless owner.
pub struct DerivedMixedRevisionTransitionRequest537<'a> {
    pub source_revision: RevisionId,
    pub source_semantic_revision: kernel_types::SemanticRevision,
    pub target_revision: RevisionId,
    pub mutations: &'a [RevisionRelationMutation<'a>],
    pub model_delta: &'a DurableModelDelta,
}

/// Pinned formation and exact source occurrences that must survive into the
/// atomic rowless WAL admission. The complete touched Γ classes are also
/// certified: independent changes may advance HEAD, but a touched class must
/// retain its exact FIFO handles and Physical values. A value-equal rebirth
/// never satisfies this constraint.
#[derive(Clone, Copy)]
pub struct SourceHandleTransport508<'a> {
    pub formation: &'a RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    pub coordinates: &'a [(SemanticId, kernel_types::StableRowHandle)],
}

/// A source-issued mixed transition for the rowless durable owner. Unlike
/// `MixedRevisionTransitionRequest`, this request cannot carry or retain an
/// independently constructed full `Revision` target. The target is uniquely
/// determined by the pinned Physical/B1 source and the original client deltas.
/// Source epoch, semantic epoch, Bag/FIFO, permissions, guard observations,
/// nonrelation inverse, and the WAL client intent are certified by the one
/// existing rowless commit protocol, not by this transport descriptor.
pub struct RowlessMixedRevisionTransitionRequest465<'a> {
    pub source_revision: RevisionId,
    pub source_semantic_revision: kernel_types::SemanticRevision,
    pub target_revision: RevisionId,
    pub mutations: &'a [RevisionRelationMutation<'a>],
    pub model_delta: &'a DurableModelDelta,
    pub client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
    pub guard_observation: Option<&'a RuntimeGuardObservationFootprint>,
    pub relational_observations: &'a [RuntimeRelationalCausalObservation],
    /// Pinned source for exact handle and touched-class certification under
    /// the durable writer lock. A stale source is admissible only for pure
    /// relation deltas with unchanged nonrelation state and no other guards.
    pub source_handle_transport: Option<SourceHandleTransport508<'a>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RelationEndpointValidation {
    /// Arbitrary target: replay the claimed delta. Certified relation-only
    /// provenance may eliminate only the global untouched/static comparison.
    ReplayClaimedDelta,
    /// Private durable-derived target built by this runtime from the exact
    /// supplied delta. The caller must first verify relation-only provenance
    /// against the retained source snapshot.
    ExactDerived,
}

/// Compact durable relation-data request whose target content is derived by
/// the runtime from one authoritative source Revision plus the supplied typed
/// deltas. Unlike `RevisionTransitionRequest`, this surface does not accept an
/// independently constructed target snapshot, so `(source, target id, delta)`
/// is the complete client-controlled logical request identity.
pub struct DerivedRelationTransitionRequest<'a> {
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub mutations: &'a [RevisionRelationMutation<'a>],
}

/// Private proof object for one endpoint that this runtime derived from one
/// retained authoritative source by applying exactly the recorded relation
/// deltas.  The revision's relation-only provenance proves inherited static
/// state; this wrapper additionally binds the concrete delta payloads that
/// produced the touched endpoints, so later derived publication cannot
/// accidentally reuse `ExactDerived` with a different mutation set.
/// Canonical P08 handle commitment shared by publisher and WAL replay.
/// The witness references issuer handles only, never a second row payload.
fn source_p08_handle_digest438(
    relation: SemanticId,
    removed: &[kernel_types::StableRowHandle],
    inserted: &[kernel_types::StableRowHandle],
) -> Result<[u8; 32], PhysicalExecutionError> {
    use sha2::{Digest as _, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"CFMD/CONT438/P08/STABLE-HANDLES");
    hash.update(relation.raw().to_le_bytes());
    for (tag, handles) in [(0u8, removed), (1u8, inserted)] {
        hash.update([tag]);
        hash.update(u64::try_from(handles.len())
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?.to_le_bytes());
        for handle in handles {
            hash.update(u64::try_from(handle.slot)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?.to_le_bytes());
            hash.update(handle.generation.to_le_bytes());
        }
    }
    Ok(hash.finalize().into())
}

#[derive(Debug, Clone)]
struct SourceBoundOccurrenceIntent {
    advance: kernel_query::RelationBaseDeltaAdvance,
    removed_physical: Vec<PhysicalRowId>,
}

/// Internally reconstructed source proof, tied to one recovered PREPARE.
struct RecoveredNativeCohort1163<'a> {
    formation: &'a RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    token: kernel_durability::DurablePrepareToken,
    observations: &'a [kernel_durability::DurableRelationalCausalObservation],
    capsules: &'a [(u32, RelCausalCapsule)],
}

/// A single formation-epoch authorization carried into the same rowless WAL
/// descriptor as the source-issued Physical/B1/Carrier transition.
#[derive(Clone, Copy)]
struct SourceIssuedCausalAuthority432<'a> {
    guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
    guard: Option<&'a RuntimeGuardObservationFootprint>,
    relational: &'a [RuntimeRelationalCausalObservation],
    formation: Option<&'a RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>>,
    recovered_cohort1163: Option<&'a RecoveredNativeCohort1163<'a>>,
}

#[derive(Debug)]
struct SourceIssuedSchemaReceipts410 {
    source_root: Arc<crate::DirectRelationSetRoot>,
    source_identity: RuntimeRootIdentity,
    transitions: BTreeMap<SemanticId, SourceBoundOccurrenceIntent>,
}

#[derive(Debug)]
struct SourceCertifiedRelationTransitionBatch {
    source_root: RuntimeRootIdentity,
    transitions: BTreeMap<SemanticId, SourceBoundOccurrenceIntent>,
    carrier_effect: Option<kernel_semantics::CarrierCommitEffect>,
}

#[derive(Debug)]
enum DerivedRelationEvidence {
    SourceCertified(SourceCertifiedRelationTransitionBatch),
    #[cfg(test)]
    TestClaimedDeltas(BTreeMap<SemanticId, RelationDelta>),
}

#[derive(Debug)]
// HOSTILE[P161][ACTIVE][CLEAN]: exact private source/delta-derived endpoint authority.
pub(crate) struct DerivedRelationEndpoint {
    revision: kernel_revision::Revision,
    evidence: DerivedRelationEvidence,
}

#[derive(Debug)]
pub(crate) struct RootedRowlessRelationEndpoint {
    revision: kernel_revision::RowlessRevisionCandidate,
    evidence: SourceCertifiedRelationTransitionBatch,
}

impl RootedRowlessRelationEndpoint {
    pub(crate) fn revision(&self) -> &kernel_revision::RowlessRevisionCandidate {
        &self.revision
    }

    pub(crate) fn source_root_matches(&self, source: &RuntimeRevisionBundle) -> bool {
        self.evidence.source_root == source.root_identity
    }

    pub(crate) fn source_issued_effect(&self) -> Option<&kernel_semantics::CarrierCommitEffect> {
        self.evidence.carrier_effect.as_ref()
    }

    pub(crate) fn source_issued_relation_count(&self) -> usize {
        self.evidence.transitions.len()
    }
}

impl DerivedRelationEndpoint {
    #[must_use]
    const fn revision(&self) -> &kernel_revision::Revision {
        &self.revision
    }

    fn source_root(&self) -> Option<RuntimeRootIdentity> {
        match &self.evidence {
            DerivedRelationEvidence::SourceCertified(batch) => Some(batch.source_root),
            #[cfg(test)]
            DerivedRelationEvidence::TestClaimedDeltas(_) => None,
        }
    }

    fn transitions(&self) -> Option<&BTreeMap<SemanticId, SourceBoundOccurrenceIntent>> {
        match &self.evidence {
            DerivedRelationEvidence::SourceCertified(batch) => Some(&batch.transitions),
            #[cfg(test)]
            DerivedRelationEvidence::TestClaimedDeltas(_) => None,
        }
    }

    fn certifies_mutations(&self, mutations: &[RevisionRelationMutation<'_>]) -> bool {
        let mut seen = BTreeSet::new();
        match &self.evidence {
            DerivedRelationEvidence::SourceCertified(batch) => {
                batch.transitions.len() == mutations.len()
                    && mutations.iter().all(|mutation| {
                        seen.insert(mutation.relation)
                            && batch
                                .transitions
                                .get(&mutation.relation)
                                .is_some_and(|receipt| {
                                    receipt.advance.matches_exact_delta(mutation.delta)
                                })
                    })
            }
            #[cfg(test)]
            DerivedRelationEvidence::TestClaimedDeltas(deltas) => {
                deltas.len() == mutations.len()
                    && mutations.iter().all(|mutation| {
                        seen.insert(mutation.relation)
                            && deltas
                                .get(&mutation.relation)
                                .is_some_and(|delta| delta == mutation.delta)
                    })
            }
        }
    }

    #[must_use]
    pub(crate) fn carrier_effect(&self) -> Option<&kernel_semantics::CarrierCommitEffect> {
        match &self.evidence {
            DerivedRelationEvidence::SourceCertified(batch) => batch.carrier_effect.as_ref(),
            #[cfg(test)]
            DerivedRelationEvidence::TestClaimedDeltas(_) => None,
        }
    }
}

/// Compact durable relation Rewrite request. The runtime derives target
/// relation content from the authoritative source and embedded typed deltas;
/// durable identity additionally retains RewriteSpec/law-set identity.
pub struct DerivedRelationRewriteTransitionRequest<'a, I = Value> {
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub rewrites: &'a [RevisionRelationRewrite<'a, I>],
}

/// Full semantic revision replacement. This is the correctness-first durable
/// path for schema/Γ/lifecycle/field changes that cannot be represented as an
/// incremental relation-data delta under one pinned semantic context.
pub struct FullRevisionTransitionRequest<'a> {
    pub target_revision: &'a kernel_revision::Revision,
    pub registry: &'a kernel_semantics::SemanticRegistry,
}

/// One atomic control-plane transition that replaces the complete semantic
/// revision and the maintained materialization registry under the same durable
/// client transaction identity.
pub struct RevisionAndMaterializationsTransitionRequest<'a> {
    pub target_revision: &'a kernel_revision::Revision,
    pub materializations: &'a [RuntimeMaterializationSpec],
    pub registry: &'a kernel_semantics::SemanticRegistry,
}

/// Owned relation mutation used by bounded repair providers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeRepairRelationMutation {
    pub relation: SemanticId,
    pub delta: RelationDelta,
}

/// One finite repair candidate. The provider supplies intent/policy; the
/// runtime remains responsible for exact VMF validation and OFC preservation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeRepairCandidate {
    RelationData {
        target_revision: kernel_revision::Revision,
        mutations: Vec<RuntimeRepairRelationMutation>,
    },
    FullRevision {
        target_revision: kernel_revision::Revision,
    },
    /// Full semantic transition accompanied by a verified Γ/TSC witness that
    /// transports the observed source fiber into the target context.
    TransportedFullRevision {
        target_revision: kernel_revision::Revision,
        observation_transport: Box<RuntimeRepairObservationTransport>,
    },
}

/// Verified observation transport for repair candidates that cross a semantic
/// context boundary. This is an adapter to the existing checked transport
/// calculus, not an authority or permission to alter the observation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeRepairObservationTransport {
    Definitional(kernel_transport::DefinitionalTransport),
    EquivalentSemanticEnvironment(kernel_transport::EquivalentSemanticEnvironmentTransport),
    ConservativeSemanticEnvironmentExtension(
        kernel_transport::ConservativeSemanticEnvironmentExtension,
    ),
    BijectiveIdentity(kernel_transport::BijectiveIdentityRevisionTransport),
}

impl RuntimeRepairObservationTransport {
    fn source_context(&self) -> &kernel_schema::SemanticContext {
        match self {
            Self::Definitional(transport) => transport.source(),
            Self::EquivalentSemanticEnvironment(transport) => transport.source(),
            Self::ConservativeSemanticEnvironmentExtension(transport) => transport.source(),
            Self::BijectiveIdentity(transport) => transport.source(),
        }
    }

    fn target_context(&self) -> &kernel_schema::SemanticContext {
        match self {
            Self::Definitional(transport) => transport.target(),
            Self::EquivalentSemanticEnvironment(transport) => transport.target(),
            Self::ConservativeSemanticEnvironmentExtension(transport) => transport.target(),
            Self::BijectiveIdentity(transport) => transport.target(),
        }
    }

    fn transport_source_revision(
        &self,
        source: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_revision::Revision, kernel_transport::TransportError> {
        let id = source.id();
        match self {
            Self::Definitional(transport) => transport.transport_revision(source, id, registry),
            Self::EquivalentSemanticEnvironment(transport) => {
                transport.transport_revision(source, id, registry)
            }
            Self::ConservativeSemanticEnvironmentExtension(transport) => {
                transport.transport_revision(source, id, registry)
            }
            Self::BijectiveIdentity(transport) => {
                transport.transport_revision(source, id, registry)
            }
        }
    }

    fn transport_query(
        &self,
        query: &RelExpr,
    ) -> Result<RelExpr, kernel_transport::TransportError> {
        match self {
            Self::BijectiveIdentity(transport) => {
                kernel_transport::transport_rel_expr(transport.identity(), query)
            }
            Self::Definitional(_)
            | Self::EquivalentSemanticEnvironment(_)
            | Self::ConservativeSemanticEnvironmentExtension(_) => Ok(query.clone()),
        }
    }
}

/// Stable adapter seam for Rewrite/WritableLens synthesis. Candidate
/// generation is untrusted bounded policy; verification stays in the runtime.
pub trait RepairCandidateProvider {
    fn candidates(
        &self,
        source: &RuntimeRevisionBundle,
        maximum: usize,
    ) -> Result<Vec<RuntimeRepairCandidate>, PhysicalExecutionError>;
}

impl RepairCandidateProvider for Vec<RuntimeRepairCandidate> {
    fn candidates(
        &self,
        _source: &RuntimeRevisionBundle,
        _maximum: usize,
    ) -> Result<Vec<RuntimeRepairCandidate>, PhysicalExecutionError> {
        Ok(self.clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepairSearchPolicy {
    pub max_candidates: usize,
}

impl Default for RepairSearchPolicy {
    fn default() -> Self {
        Self { max_candidates: 64 }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepairSearchReport {
    pub supplied: usize,
    pub examined: usize,
    pub rejected_invalid: usize,
    pub rejected_transport: usize,
    pub rejected_observation_change: usize,
    pub accepted: usize,
}

#[derive(Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // Rare control-plane result intentionally owns one prepared transition without extra allocation.
pub enum RepairSearchOutcome {
    NoRepair(RepairSearchReport),
    Prepared {
        transition: PreparedRuntimeRevisionTransition,
        report: RepairSearchReport,
    },
    Ambiguous {
        valid_candidates: usize,
        report: RepairSearchReport,
    },
    BudgetExceeded {
        supplied: usize,
        maximum: usize,
    },
}

/// Reconstructible exact VMF state bound to one validated logical revision.
///
/// The authoritative state remains `Revision`. This measure exists so the
/// runtime publication boundary can require `V = 0` and later swap full
/// recomputation for Γ-DTC maintenance without changing commit semantics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeViolationState {
    revision: RevisionId,
    semantic_revision: kernel_types::SemanticRevision,
    measure: kernel_violation::ViolationMeasure<kernel_validation::DynamicViolationWitness>,
    pub(crate) model_rule_witnesses: kernel_validation::ModelRuleWitnessState,
}

impl RuntimeViolationState {
    #[cfg(test)]
    fn measure_mut_for_test(
        &mut self,
    ) -> &mut kernel_violation::ViolationMeasure<kernel_validation::DynamicViolationWitness> {
        &mut self.measure
    }
}

/// Opaque proof that the exact Γ-VMF measure for one logical revision is zero.
///
/// This is revision-bound rather than family-bound: residual/confluence code
/// may reason about Rewrite families, but publication still needs an exact
/// candidate-state validity proof under the pinned semantic revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeInvariantClosureCertificate {
    revision: RevisionId,
    semantic_revision: kernel_types::SemanticRevision,
}

impl RuntimeInvariantClosureCertificate {
    #[must_use]
    pub const fn revision(&self) -> RevisionId {
        self.revision
    }

    #[must_use]
    pub const fn semantic_revision(&self) -> kernel_types::SemanticRevision {
        self.semantic_revision
    }
}

/// Revision/root-bound exact observation-fiber guard.
///
/// The inner OFC guard owns the normalized output fiber and pinned Γ-DTC
/// program. Root/revision binding prevents a guard prepared from one runtime
/// lineage from being silently reused against another same-number revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeObservationGuard {
    source_identity: RuntimeRootIdentity,
    source_revision: RevisionId,
    guard: RelObservationGuard,
}

impl RuntimeObservationGuard {
    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }

    #[must_use]
    pub fn source_relations(&self) -> &BTreeSet<SemanticId> {
        self.guard.source_relations()
    }

    /// Exact OFC impact for one prepared revision transition.
    ///
    /// The relation envelope is only a sound fast path. Any potentially
    /// relevant transition is decided by the pinned Γ-DTC program over the
    /// source and candidate logical models.
    pub fn impact_prepared(
        &self,
        source: &RuntimeRevisionBundle,
        prepared: &PreparedRuntimeRevisionTransition,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Impact, PhysicalExecutionError> {
        if source.root_identity != self.source_identity
            || source.revision.id() != self.source_revision
            || prepared.source_identity != self.source_identity
            || prepared.source_revision() != self.source_revision
        {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        if source.revision.semantic_context() != prepared.candidate.revision.semantic_context() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }

        if let Some(deltas) = prepared.descriptor.relation_deltas()
            && deltas
                .keys()
                .all(|relation| !self.guard.source_relations().contains(relation))
        {
            return Ok(Impact::Unaffected);
        }

        Ok(self.guard.impact_between(
            &source.revision.state().model,
            &prepared.candidate.revision.state().model,
            source.revision.semantic_context(),
            registry,
        )?)
    }

    /// Exact OFC check across a verified semantic transport. The source
    /// observation is transported into the target Γ first; comparison then
    /// happens wholly inside that target context.
    pub fn impact_prepared_transported(
        &self,
        source: &RuntimeRevisionBundle,
        prepared: &PreparedRuntimeRevisionTransition,
        transport: &RuntimeRepairObservationTransport,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Impact, PhysicalExecutionError> {
        if source.root_identity != self.source_identity
            || source.revision.id() != self.source_revision
            || prepared.source_identity != self.source_identity
            || prepared.source_revision() != self.source_revision
        {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        if transport.source_context() != source.revision.semantic_context()
            || transport.target_context() != prepared.candidate.revision.semantic_context()
        {
            return Err(PhysicalExecutionError::RepairObservationTransportMismatch);
        }

        let baseline = transport
            .transport_source_revision(&source.revision, registry)
            .map_err(PhysicalExecutionError::RepairTransport)?;
        let query = transport
            .transport_query(self.guard.query())
            .map_err(PhysicalExecutionError::RepairTransport)?;
        let target_guard = RelObservationGuard::observe_bound(
            &query,
            &baseline.state().model,
            baseline.semantic_context(),
            registry,
            Some(baseline.schema_binding()),
        )?;
        Ok(target_guard.impact_between(
            &baseline.state().model,
            &prepared.candidate.revision.state().model,
            baseline.semantic_context(),
            registry,
        )?)
    }

    /// Independent full-recompute parity oracle for rollout/hostile tests.
    pub fn impact_prepared_by_recompute_oracle(
        &self,
        source: &RuntimeRevisionBundle,
        prepared: &PreparedRuntimeRevisionTransition,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Impact, PhysicalExecutionError> {
        if source.root_identity != self.source_identity
            || source.revision.id() != self.source_revision
            || prepared.source_identity != self.source_identity
            || prepared.source_revision() != self.source_revision
        {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        if source.revision.semantic_context() != prepared.candidate.revision.semantic_context() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        Ok(self.guard.impact_between_by_recompute_oracle(
            &source.revision.state().model,
            &prepared.candidate.revision.state().model,
            source.revision.semantic_context(),
            registry,
        ))
    }
}

impl RuntimeViolationState {
    fn from_measure(
        revision: &kernel_revision::Revision,
        measure: kernel_violation::ViolationMeasure<kernel_validation::DynamicViolationWitness>,
        model_rule_witnesses: kernel_validation::ModelRuleWitnessState,
    ) -> Self {
        Self {
            revision: revision.id(),
            semantic_revision: revision.semantic_revision(),
            measure,
            model_rule_witnesses,
        }
    }

    fn build(
        revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let measure = kernel_validation::dynamic_violation_measure(
            revision.semantic_context(),
            registry,
            revision.state(),
            revision.dense_type_extents(),
        )?;
        let model_rule_witnesses = revision.model_rule_witnesses().clone();
        Ok(Self {
            revision: revision.id(),
            semantic_revision: revision.semantic_revision(),
            measure,
            model_rule_witnesses,
        })
    }

    /// Build the published VMF using the independently issued physical row
    /// cursor. The issuer, its schema/layout epoch and model-rule witness
    /// equality must already have been certified by the caller.
    fn build_from_rooted_source(
        revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
        source: &dyn kernel_validation::RelationRuleSource,
    ) -> Result<Self, PhysicalExecutionError> {
        let measure = kernel_validation::dynamic_violation_measure_from_source(
            revision.semantic_context(),
            registry,
            &revision.state().model.fields,
            revision.dense_type_extents(),
            source,
            revision.model_rule_witnesses(),
        )?;
        Ok(Self {
            revision: revision.id(),
            semantic_revision: revision.semantic_revision(),
            measure,
            model_rule_witnesses: revision.model_rule_witnesses().clone(),
        })
    }

    fn candidate_for_relation_transition(
        source: &Self,
        target: &kernel_revision::Revision,
        mutations: &[RevisionRelationMutation<'_>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        source.require_zero()?;
        if source.semantic_revision != target.semantic_revision() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }

        let model_rule_witnesses = target.model_rule_witnesses().clone();
        let compiled_rules =
            kernel_validation::CompiledRulePlan::compile(target.semantic_context());
        let mut measure = kernel_violation::ViolationMeasure::new();
        for mutation in mutations {
            let footprint = mutation.validation_footprint();
            let relation_measure = kernel_validation::relation_dynamic_violation_measure_selective_without_model_rules(
                target.semantic_context(),
                registry,
                target.state(),
                target.dense_type_extents(),
                mutation.relation,
                &footprint,
            )?;
            for (witness, mass) in relation_measure.iter() {
                measure.add(witness.clone(), mass).map_err(|error| {
                    PhysicalExecutionError::Validation(
                        kernel_validation::ValidationError::ViolationMeasure(error),
                    )
                })?;
            }
            for (rule_index, _) in
                compiled_rules.model_rules_for_mutation(mutation.relation, &footprint)
            {
                let mass = model_rule_witnesses
                    .violation_mass(target.semantic_context(), rule_index)
                    .map_err(|_| {
                        PhysicalExecutionError::Validation(
                            kernel_validation::ValidationError::ModelRuleEvaluation,
                        )
                    })?;
                if mass != 0 {
                    measure
                        .add(
                            kernel_validation::DynamicViolationWitness::ModelRule { rule_index },
                            mass,
                        )
                        .map_err(|error| {
                            PhysicalExecutionError::Validation(
                                kernel_validation::ValidationError::ViolationMeasure(error),
                            )
                        })?;
                }
            }
        }
        Ok(Self {
            revision: target.id(),
            semantic_revision: target.semantic_revision(),
            measure,
            model_rule_witnesses,
        })
    }

    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.measure.is_zero()
    }

    #[must_use]
    pub fn witness_count(&self) -> usize {
        self.measure.witness_count()
    }

    fn require_zero(&self) -> Result<(), PhysicalExecutionError> {
        if self.is_zero() {
            Ok(())
        } else {
            Err(PhysicalExecutionError::CandidateViolationStateNonZero)
        }
    }

    fn closure_certificate(
        &self,
    ) -> Result<RuntimeInvariantClosureCertificate, PhysicalExecutionError> {
        self.require_zero()?;
        Ok(RuntimeInvariantClosureCertificate {
            revision: self.revision,
            semantic_revision: self.semantic_revision,
        })
    }

    fn require_bound_to(
        &self,
        revision: &kernel_revision::Revision,
    ) -> Result<(), PhysicalExecutionError> {
        if self.revision == revision.id() && self.semantic_revision == revision.semantic_revision()
        {
            Ok(())
        } else {
            Err(PhysicalExecutionError::RevisionBindingMismatch)
        }
    }
}

#[cfg(test)]
mod relation_mutations_view_tests {
    use super::*;
    use kernel_model::{Carrier, CarrierSemanticCoordinate};
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation};
    use kernel_types::StableRowHandle;

    fn fixture() -> RuntimeHistoryEffect {
        RuntimeHistoryEffect {
            effect_id: 7,
            prerequisites: Vec::new(),
            transaction_id: ClientTransactionId::new(7),
            source_revision: RevisionId::new(10),
            target_revision: RevisionId::new(11),
            kind: RuntimeHistoryEffectKind::RelationData,
            reversibility: RuntimeHistoryReversibility::ExactPlanInverse,
            carrier_effect: None,
            relation_mutations: vec![RuntimeHistoryRelationMutation {
                relation: SemanticId::new(90),
                inserted: vec![vec![Value::I64(42)]],
                removed: vec![vec![Value::I64(41)]],
                object_field_writes: Vec::new(),
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            }],
            model_delta: None,
            model_complement: None,
            semantic_change: None,
            schema_migration_program: None,
            causal_observations: Vec::new(),
            causal_observation_values: BTreeMap::new(),
            causal_observation_predicates: BTreeMap::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: Vec::new(),
        }
    }

    #[test]
    fn durable_relation_view_borrows_exact_committed_rows() {
        let effect = fixture();
        let view = effect.relation_mutations_view();
        assert!(matches!(view, std::borrow::Cow::Borrowed(_)));
        assert!(std::ptr::eq(
            view[0].inserted[0].as_ptr(),
            effect.relation_mutations[0].inserted[0].as_ptr()
        ));
        assert!(std::ptr::eq(
            view[0].removed[0].as_ptr(),
            effect.relation_mutations[0].removed[0].as_ptr()
        ));
    }

    #[test]
    fn carrier_view_reconstructs_rows_without_mutating_source() {
        let mut effect = fixture();
        let carrier = Arc::new(Carrier::new_relation_occurrence(
            SemanticId::new(90),
            Arc::new(vec![Value::I64(99)]),
            effect.source_revision,
            StableRowHandle {
                slot: 1,
                generation: 0,
            },
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        ));
        effect.carrier_effect = Some(CarrierCommitEffect::new(
            effect.source_revision,
            effect.target_revision,
            vec![CarrierMutation::Create { new: carrier }],
        ));
        let view = effect.relation_mutations_view();
        assert!(matches!(view, std::borrow::Cow::Owned(_)));
        assert_eq!(view.len(), 1);
        assert_eq!(view[0].inserted, vec![vec![Value::I64(99)]]);
        assert!(view[0].removed.is_empty());
        assert_eq!(
            effect.relation_mutations[0].inserted,
            vec![vec![Value::I64(42)]]
        );
    }
}
