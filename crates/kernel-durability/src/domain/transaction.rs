use std::sync::Arc;

use kernel_model::{DatabaseState, Value};
use kernel_schema::SemanticRuleExpr;
use kernel_semantics::BuiltinSemanticModuleSpec;
use kernel_types::{ClientTransactionId, EntityId, RevisionId, SemanticId, SemanticRevision};

use crate::checkpoint;
use crate::descriptor::DurableMaterializationSpec;
use crate::runtime::CodecError;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DurableObservedScalar {
    Unit,
    Bool(bool),
    I64(i64),
    F64Bits(u64),
    Text(kernel_model::PayloadText),
    LiveEntityRef {
        entity_type: SemanticId,
        id: EntityId,
    },
    HistoricalEntityId {
        entity_type: SemanticId,
        id: EntityId,
    },
}

/// Canonical digest of passive client-side publication guards (for example
/// `Transaction::require(...)`).  The digest is part of durable retry identity,
/// not of the realized database effect.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClientIntentGuardDigest(pub [u8; 32]);

impl ClientIntentGuardDigest {
    /// Reserved group grammar marker; observation identity is the exact typed retry payload.
    pub fn atomic_group_guarded1219() -> Self {
        Self::canonical(b"cfmd.atomic-group.guarded.1219")
    }

    pub fn atomic_group_guarded_cascade1219() -> Self {
        Self::canonical(b"cfmd.atomic-group.guarded-cascade.1219")
    }

    pub fn is_atomic_group_guarded1219(self) -> bool {
        self == Self::atomic_group_guarded1219() || self == Self::atomic_group_guarded_cascade1219()
    }

    pub fn is_atomic_group_cascade1215(self) -> bool {
        self == Self::atomic_group_cascade1215() || self == Self::atomic_group_guarded_cascade1219()
    }

    pub fn atomic_group_cascade1215() -> Self {
        Self::canonical(b"cfmd.atomic-group.cascade.1215")
    }

    pub fn atomic_group_historical1217(effect: u128, target: RevisionId) -> Self {
        let mut bytes = [0; 32];
        bytes[..8].copy_from_slice(b"CFGI1217");
        bytes[8..24].copy_from_slice(&effect.to_le_bytes());
        bytes[24..].copy_from_slice(&target.raw().to_le_bytes());
        Self(bytes)
    }
    pub fn group_historical1217(self) -> Option<(u128, RevisionId)> {
        (self.0[..8] == *b"CFGI1217").then(|| {
            (
                u128::from_le_bytes(self.0[8..24].try_into().unwrap()),
                RevisionId::new(u64::from_le_bytes(self.0[24..].try_into().unwrap())),
            )
        })
    }

    #[must_use]
    pub fn canonical(bytes: &[u8]) -> Self {
        use sha2::{Digest, Sha256};
        Self(Sha256::digest(bytes).into())
    }
}

/// Local raw-ingress formation identity in the existing retry guard slot.
/// Canonical bytes, not a MAC or independent publication authority.
const NATIVE_LOCAL_EPOCH_DOMAIN1042: [u8; 8] = *b"CFLE1042";

#[must_use]
pub fn native_local_epoch_guard1042(
    owner: [u8; 16],
    source: RevisionId,
) -> ClientIntentGuardDigest {
    let mut bytes = [0; 32];
    bytes[..8].copy_from_slice(&NATIVE_LOCAL_EPOCH_DOMAIN1042);
    bytes[8..16].copy_from_slice(&source.raw().to_le_bytes());
    bytes[16..].copy_from_slice(&owner);
    ClientIntentGuardDigest(bytes)
}

#[must_use]
pub(crate) fn is_native_local_epoch_guard1042(
    guard: ClientIntentGuardDigest,
    source: RevisionId,
) -> bool {
    guard.0[..8] == NATIVE_LOCAL_EPOCH_DOMAIN1042 && guard.0[8..16] == source.raw().to_le_bytes()
}

/// The unguarded, empty-coordinate typed Plan transport needs only the
/// original formation revision as retry identity. Keep it inspectable in the
/// existing guard slot; admission still requires the certified WAL effect.
const NATIVE_UNGUARDED_PLAN_DOMAIN1050: [u8; 8] = *b"CFPH1050";

#[must_use]
pub fn native_unguarded_plan_guard1050(formation: RevisionId) -> ClientIntentGuardDigest {
    let mut bytes = [0; 32];
    bytes[..8].copy_from_slice(&NATIVE_UNGUARDED_PLAN_DOMAIN1050);
    bytes[8..16].copy_from_slice(&formation.raw().to_le_bytes());
    let digest = ClientIntentGuardDigest::canonical(&bytes[..16]);
    bytes[16..].copy_from_slice(&digest.0[..16]);
    ClientIntentGuardDigest(bytes)
}

/// Decode only the exact reserved formation identity, never a proof of its history.
pub fn native_unguarded_plan_formation1154(guard: ClientIntentGuardDigest) -> Option<RevisionId> {
    if guard.0[..8] != NATIVE_UNGUARDED_PLAN_DOMAIN1050 {
        return None;
    }
    let formation = RevisionId::new(u64::from_le_bytes(guard.0[8..16].try_into().unwrap()));
    (guard == native_unguarded_plan_guard1050(formation)).then_some(formation)
}

pub(crate) fn is_native_unguarded_plan_guard1050(
    guard: ClientIntentGuardDigest,
    publication_source: RevisionId,
) -> bool {
    native_unguarded_plan_formation1154(guard)
        .is_some_and(|formation| formation <= publication_source)
}

/// Hosted retry identity commits to the original formation and canonical request,
/// not the transported coordinates at a later publication epoch. The tag is
/// a retry family discriminator; it is not an issuer or a publication proof.
const NATIVE_HOSTED_EPOCH_DOMAIN1042: [u8; 8] = *b"CFHE1042";

pub fn native_hosted_epoch_guard1042(
    source: RevisionId,
    schema: u64,
    environment: u64,
    mutations: &[DurableRelationMutation],
) -> Result<ClientIntentGuardDigest, CodecError> {
    use sha2::{Digest, Sha256};
    struct HashSink(Sha256);
    impl crate::binary_codec::BinarySink for HashSink {
        fn push(&mut self, byte: u8) {
            self.0.update([byte]);
        }
        fn extend_from_slice(&mut self, bytes: &[u8]) {
            self.0.update(bytes);
        }
    }
    let mut sink = HashSink(Sha256::new());
    sink.0.update(NATIVE_HOSTED_EPOCH_DOMAIN1042);
    sink.0.update(source.raw().to_le_bytes());
    sink.0.update(schema.to_le_bytes());
    sink.0.update(environment.to_le_bytes());
    crate::metadata::encode_relation_mutations(&mut sink, mutations)?;
    let mut bytes = [0; 32];
    bytes[..8].copy_from_slice(&NATIVE_HOSTED_EPOCH_DOMAIN1042);
    bytes[8..].copy_from_slice(&sink.0.finalize()[..24]);
    Ok(ClientIntentGuardDigest(bytes))
}

#[must_use]
pub(crate) fn is_native_hosted_epoch_guard1042(guard: ClientIntentGuardDigest) -> bool {
    guard.0[..8] == NATIVE_HOSTED_EPOCH_DOMAIN1042
}

/// Original WAL-embedded intent provenance for a source-issued ordinary
/// finite Carrier transition. The migration checkpoint verifier can recognize
/// this domain without admitting arbitrary client guards.
#[must_use]
pub fn native_finite_ordinary_guard851(
    source: kernel_types::RevisionId,
    target: kernel_types::RevisionId,
) -> ClientIntentGuardDigest {
    let mut bytes = b"cfmd.native-finite-ordinary.851\0".to_vec();
    bytes.extend_from_slice(&source.raw().to_le_bytes());
    bytes.extend_from_slice(&target.raw().to_le_bytes());
    ClientIntentGuardDigest::canonical(&bytes)
}

/// Canonical WAL identity of the original source-issued finite mixed publisher.
/// Recognized during historical checkpoint only alongside exact Carrier, typed
/// forward/complement and an independently certified retained source capsule.
#[must_use]
pub fn native_source_issued_finite_model_guard673(
    transaction: ClientTransactionId,
    source: RevisionId,
    target: RevisionId,
) -> ClientIntentGuardDigest {
    let mut bytes = b"cfmd.source-issued-finite-model.673\0".to_vec();
    bytes.extend_from_slice(&transaction.raw().to_le_bytes());
    bytes.extend_from_slice(&source.raw().to_le_bytes());
    bytes.extend_from_slice(&target.raw().to_le_bytes());
    ClientIntentGuardDigest::canonical(&bytes)
}

pub(crate) fn native_epoch_mixed_inverse_origin865<'a>(
    original: &super::causal::DurableRevisionEffectRecord,
    migration: &'a super::causal::DurableRevisionEffectRecord,
    count: usize,
) -> Option<(
    &'a kernel_transport::SchemaMigrationProgram,
    &'a super::historical::DurableMigrationComplement,
)> {
    if original.validate_identity().is_err()
        || migration.validate_identity().is_err()
        || original.target_revision != migration.source_revision
    {
        return None;
    }
    let DurableRevisionChange::MixedRevision {
        carrier_effect: Some(carrier),
        model_delta,
        model_complement: Some(reverse),
        ..
    } = &original.change
    else {
        return None;
    };
    if carrier.is_empty()
        || model_delta.is_empty()
        || reverse.is_empty()
        || carrier.inverse_requirements640().ok()?.len() != count
    {
        return None;
    }
    let DurableTransactionIntent::SchemaMigration {
        program,
        migration_complement,
        ..
    } = &migration.intent
    else {
        return None;
    };
    if !matches!(migration.change, DurableRevisionChange::SchemaMigration)
        || program
            .relation_rewrites()
            .iter()
            .any(|rewrite| !matches!(rewrite, kernel_transport::MigrationRelationRewrite::Rows(_)))
        || !migration_complement.retains_permanent_source_preimage718()
        || migration_complement.target_schema != program.target().schema.revision
    {
        return None;
    }
    Some((program, migration_complement))
}

/// Versioned native inverse-of a first-party mixed effect immediately followed
/// by one lossless SchemaBridge epoch. Identity is resolved through the original
/// causal ledger; caller-provided model bytes are never the source of proof.
#[must_use]
pub fn native_epoch_mixed_inverse_guard865(
    transaction: ClientTransactionId,
    original: &super::causal::DurableRevisionEffectRecord,
    migration: &super::causal::DurableRevisionEffectRecord,
    source: RevisionId,
    target: RevisionId,
    count: usize,
) -> Option<ClientIntentGuardDigest> {
    if migration.target_revision != source || source.raw().checked_add(1) != Some(target.raw()) {
        return None;
    }
    let (_, migration_complement) =
        native_epoch_mixed_inverse_origin865(original, migration, count)?;
    let mut bytes = b"cfmd.native-epoch-mixed-inverse.865\0".to_vec();
    bytes.extend_from_slice(&transaction.raw().to_le_bytes());
    for id in [original.id.0, migration.id.0] {
        bytes.extend_from_slice(&id.to_le_bytes());
    }
    for epoch in [original.transaction_epoch, migration.transaction_epoch] {
        bytes.extend_from_slice(&epoch.raw().to_le_bytes());
    }
    for tx in [original.transaction_id, migration.transaction_id] {
        bytes.extend_from_slice(&tx.raw().to_le_bytes());
    }
    for revision in [
        original.source_revision,
        original.target_revision,
        source,
        target,
    ] {
        bytes.extend_from_slice(&revision.raw().to_le_bytes());
    }
    bytes.extend_from_slice(&migration_complement.source_schema.raw().to_le_bytes());
    bytes.extend_from_slice(&migration_complement.target_schema.raw().to_le_bytes());
    bytes.extend_from_slice(&(count as u64).to_le_bytes());
    Some(ClientIntentGuardDigest::canonical(&bytes))
}

/// Historical inverse-of target, source and cardinality in the original WAL.
/// The corresponding Carrier preimage must independently exist in the causal
/// ledger before an issuer may attach this digest.
#[must_use]
pub fn native_historical_inverse_of_guard851(
    original_id: u128,
    original_target: kernel_types::RevisionId,
    inverse_source: kernel_types::RevisionId,
    original_count: usize,
) -> ClientIntentGuardDigest {
    let mut bytes = b"cfmd.native-historical-inverse-of.851\0".to_vec();
    bytes.extend_from_slice(&original_id.to_le_bytes());
    bytes.extend_from_slice(&original_target.raw().to_le_bytes());
    bytes.extend_from_slice(&inverse_source.raw().to_le_bytes());
    bytes.extend_from_slice(&(original_count as u64).to_le_bytes());
    ClientIntentGuardDigest::canonical(&bytes)
}

pub fn native_historical_mixed_inverse_guard676(
    original_effect_id: u128,
    original_target: RevisionId,
    inverse_source: RevisionId,
) -> ClientIntentGuardDigest {
    let mut bytes = b"cfmd.source-historical-mixed-inverse.676\0".to_vec();
    bytes.extend_from_slice(&original_effect_id.to_le_bytes());
    bytes.extend_from_slice(&original_target.raw().to_le_bytes());
    bytes.extend_from_slice(&inverse_source.raw().to_le_bytes());
    ClientIntentGuardDigest::canonical(&bytes)
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DurableCausalObservationCoordinate {
    RelationClass {
        relation: SemanticId,
        canonical_key: Box<[u8]>,
    },
    CarrierPresence {
        carrier: SemanticId,
    },
    CarrierMember {
        carrier: SemanticId,
        entity: EntityId,
    },
    Field {
        field: SemanticId,
        owner: EntityId,
    },
    FieldExact {
        field: SemanticId,
        owner: EntityId,
        value: DurableObservedScalar,
    },
    FieldPredicate {
        field: SemanticId,
        owner: EntityId,
        value: DurableObservedScalar,
        predicate: SemanticRuleExpr,
    },
    ObjectField {
        relation: SemanticId,
        owner: EntityId,
        field: SemanticId,
    },
    ObjectFieldExact {
        relation: SemanticId,
        owner: EntityId,
        field: SemanticId,
        value: DurableObservedScalar,
    },
    /// Exact later-world unary requirement over this field. The predicate is
    /// already normalized to `RuleValueExpr::Input`, so a retroactive write can
    /// prove preservation without replaying the later transaction.
    ObjectFieldPredicate {
        relation: SemanticId,
        owner: EntityId,
        field: SemanticId,
        value: DurableObservedScalar,
        predicate: SemanticRuleExpr,
    },
    LifecycleEntity {
        entity: EntityId,
    },
    LifecycleRoot {
        entity: EntityId,
    },
    KeepsAlivePresence {
        parent: EntityId,
    },
    KeepsAliveEdge {
        parent: EntityId,
        child: EntityId,
    },
}

/// One later-world multi-field requirement retained as an atomic causal
/// observation.  Unlike per-coordinate unary evidence, this certificate must
/// be evaluated over the complete observed input vector after all retroactive
/// writes have been applied together.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DurableCausalObservationGroup {
    pub group_id: u32,
    pub relation: SemanticId,
    pub owner: EntityId,
    pub observed_fields: Vec<(SemanticId, DurableObservedScalar)>,
    pub predicate: SemanticRuleExpr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableIntentPrefix {
    tail: Option<Arc<DurableIntentPrefixNode>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableIntentPrefixNode {
    pub parent: Option<Arc<DurableIntentPrefixNode>>,
    pub relation_mutations: Vec<DurableRelationMutation>,
}

impl Default for DurableIntentPrefix {
    fn default() -> Self {
        Self::empty()
    }
}

impl DurableIntentPrefix {
    #[must_use]
    pub const fn empty() -> Self {
        Self { tail: None }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tail.is_none()
    }

    #[must_use]
    pub fn append(&self, relation_mutations: Vec<DurableRelationMutation>) -> Self {
        if relation_mutations.is_empty() {
            return self.clone();
        }
        Self {
            tail: Some(Arc::new(DurableIntentPrefixNode {
                parent: self.tail.clone(),
                relation_mutations,
            })),
        }
    }

    #[must_use]
    pub fn from_tail(tail: Arc<DurableIntentPrefixNode>) -> Self {
        Self { tail: Some(tail) }
    }

    #[must_use]
    pub fn tail(&self) -> Option<&Arc<DurableIntentPrefixNode>> {
        self.tail.as_ref()
    }

    #[must_use]
    pub fn segments_oldest_first(&self) -> Vec<&[DurableRelationMutation]> {
        let mut nodes = Vec::new();
        let mut current = self.tail.as_deref();
        while let Some(node) = current {
            nodes.push(node.relation_mutations.as_slice());
            current = node.parent.as_deref();
        }
        nodes.reverse();
        nodes
    }
}

/// Version-2 root-bound receipt for one issued multi-root COUNT owner.
/// The transition-chain hash is carried as evidence; cold replay must verify
/// source chronology independently before granting exact continuation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurableMultiRootCountReceipt703 {
    pub group_commitment: [u8; 32],
    pub transition_chain: [u8; 32],
    pub initial_revision: RevisionId,
    pub root_index: u32,
    pub root_count: u32,
}

/// Version 3 binds two heterogeneous roots (COUNT and ExactF64Sum) to an
/// independently replayable source/owner history. The receipt alone never
/// authorizes recovery; the native verifier must rederive its chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurableMixedCountSumReceipt707 {
    pub group_commitment: [u8; 32],
    pub operator_chain: [u8; 32],
    pub initial_revision: RevisionId,
    pub root_index: u32,
    pub root_count: u32,
}

/// Exact ordered-root coordinate of one source-issued Forest cohort.
/// The group commitment is recomputed from all members at WAL encode/decode;
/// a lone receipt never grants historical continuation authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurableForestCohortReceipt732 {
    pub group_commitment: [u8; 32],
    /// Exact source-qualified B1 roster and logical handle order for native cohorts.
    pub native_source1160: Option<[u8; 32]>,
    pub semantic_revision: SemanticRevision,
    pub root_index: u32,
    pub root_count: u32,
    pub root_node: u32,
    pub node_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRelationalCausalObservation {
    pub observation_id: u32,
    /// Committed formation revision from which this observation world is reconstructed.
    pub observed_revision: RevisionId,
    /// Persistent exact relation-effect lineage already staged when the application performed
    /// this read. Each node stores only the delta from the preceding Candidate world.
    pub intent_prefix: DurableIntentPrefix,
    /// Source-issued continuation epoch. None denotes a legacy observation.
    pub source_transition_epoch: Option<u64>,
    /// Optional version-1 source-issued typed Plan/Factor bridge commitment.
    /// Its presence does not by itself grant continuation: the cold reader
    /// must validate it against original source authority before admission.
    pub plan_factor_count_commitment700: Option<[u8; 32]>,
    pub multi_root_count_receipt703: Option<DurableMultiRootCountReceipt703>,
    pub mixed_count_sum_receipt707: Option<DurableMixedCountSumReceipt707>,
    pub forest_cohort_receipt732: Option<DurableForestCohortReceipt732>,
    pub query: kernel_query::RelExpr,
}

/// Exact original read dependencies for one private group predecessor. This
/// is retry identity, never source authority. The live WAL intent is reissued
/// independently against B1; retirement must keep this identity until txid expiry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableGroupObservationIdentity1219 {
    source: RevisionId,
    scalar: Vec<DurableCausalObservationCoordinate>,
    joint: Vec<DurableCausalObservationGroup>,
    relational: Vec<DurableRelationalCausalObservation>,
}

impl DurableGroupObservationIdentity1219 {
    pub fn new(
        source: RevisionId,
        mut scalar: Vec<DurableCausalObservationCoordinate>,
        mut joint: Vec<DurableCausalObservationGroup>,
        mut relational: Vec<DurableRelationalCausalObservation>,
    ) -> Option<Self> {
        scalar.sort();
        scalar.dedup();
        joint.sort();
        relational.sort_by_key(|item| item.observation_id);
        if scalar.is_empty() && joint.is_empty() && relational.is_empty() {
            return None;
        }
        if joint.windows(2).any(|w| w[0].group_id == w[1].group_id)
            || joint.iter().any(|g| {
                g.observed_fields.is_empty()
                    || g.observed_fields.windows(2).any(|w| w[0].0 >= w[1].0)
            })
            || relational
                .windows(2)
                .any(|w| w[0].observation_id == w[1].observation_id)
            || relational.iter().any(|o| {
                o.observed_revision > source
                    || relational
                        .first()
                        .is_none_or(|first| first.observed_revision != o.observed_revision)
                    || o.source_transition_epoch.is_none()
                    || o.intent_prefix
                        .segments_oldest_first()
                        .iter()
                        .any(|segment| segment.is_empty())
            })
        {
            return None;
        }
        Some(Self {
            source,
            scalar,
            joint,
            relational,
        })
    }

    pub fn source(&self) -> RevisionId {
        self.source
    }
    pub fn scalar(&self) -> &[DurableCausalObservationCoordinate] {
        &self.scalar
    }
    pub fn joint(&self) -> &[DurableCausalObservationGroup] {
        &self.joint
    }
    pub fn relational(&self) -> &[DurableRelationalCausalObservation] {
        &self.relational
    }

    pub(crate) fn from_intent(intent: &DurableTransactionIntent) -> Option<Self> {
        if !intent
            .client_guard_digest()
            .is_some_and(ClientIntentGuardDigest::is_atomic_group_guarded1219)
        {
            return None;
        }
        Self::new(
            intent.source_revision()?,
            intent.causal_observations().to_vec(),
            intent.causal_observation_groups().to_vec(),
            intent.relational_causal_observations().to_vec(),
        )
    }
}

use super::historical::DurableMigrationComplement;

/// Durable namespace for exact client retry identity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdempotencyEpoch(u64);

impl IdempotencyEpoch {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// Exact retry key. Raw client transaction ids may be reused only in a later
/// explicit idempotency epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DurableTransactionKey {
    pub epoch: IdempotencyEpoch,
    pub transaction_id: ClientTransactionId,
}

impl DurableTransactionKey {
    #[must_use]
    pub const fn new(epoch: IdempotencyEpoch, transaction_id: ClientTransactionId) -> Self {
        Self {
            epoch,
            transaction_id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurableEffectKind {
    RelationData,
    RelationRewrite,
    RelationResolution,
    MixedRevision,
    FullRevision,
    SchemaMigration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableCarrierPatch {
    pub carrier: SemanticId,
    pub target_present: bool,
    pub inserted: cfmd_allocator::PayloadVec<EntityId>,
    pub removed: cfmd_allocator::PayloadVec<EntityId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableFieldPatch {
    pub field: SemanticId,
    pub owner: EntityId,
    pub value: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableKeepsAlivePatch {
    pub parent: EntityId,
    pub target_present: bool,
    pub inserted: Vec<EntityId>,
    pub removed: Vec<EntityId>,
}

/// Canonical source-relative patch for the non-relation portion of one
/// `DatabaseState`.  Relation rows remain represented by
/// `DurableRelationMutation`; this patch covers exactly the orthogonal carrier,
/// field and lifecycle authorities.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DurableModelDeltaFields {
    pub carriers: Vec<DurableCarrierPatch>,
    pub fields: Vec<DurableFieldPatch>,
    pub lifecycle_entities_inserted: cfmd_allocator::PayloadVec<EntityId>,
    pub lifecycle_entities_removed: cfmd_allocator::PayloadVec<EntityId>,
    pub lifecycle_roots_inserted: cfmd_allocator::PayloadVec<EntityId>,
    pub lifecycle_roots_removed: cfmd_allocator::PayloadVec<EntityId>,
    pub lifecycle_keeps_alive: Vec<DurableKeepsAlivePatch>,
}

/// A frozen non-relation patch owns the seven builder arrays once. Cloning
/// a descriptor, its receipt, captured lineage or replay authority shares
/// this payload. Intent and realized semantics are still distinct fields;
/// callers can independently derive and compare either value in full.
#[derive(Debug, Clone, Default)]
pub struct DurableModelDelta(Option<cfmd_allocator::PayloadBox<DurableModelDeltaFields>>);

static EMPTY_MODEL_DELTA1705: DurableModelDeltaFields = DurableModelDeltaFields {
    carriers: Vec::new(),
    fields: Vec::new(),
    lifecycle_entities_inserted: cfmd_allocator::PayloadVec::new(),
    lifecycle_entities_removed: cfmd_allocator::PayloadVec::new(),
    lifecycle_roots_inserted: cfmd_allocator::PayloadVec::new(),
    lifecycle_roots_removed: cfmd_allocator::PayloadVec::new(),
    lifecycle_keeps_alive: Vec::new(),
};

impl DurableModelDeltaFields {
    /// Record-local lossless coalescing of identical member arrays. Semantic
    /// roles still carry their own signs, scopes and target-present flags;
    /// only immutable ordered payload bytes share an owner. No digest proof.
    fn share_identical_rosters1711(&mut self) {
        use cfmd_allocator::PayloadVec;
        use std::{cmp::Ordering, collections::BTreeSet};
        #[derive(PartialEq, Eq)]
        struct Roster(PayloadVec<EntityId>);
        impl Ord for Roster {
            fn cmp(&self, other: &Self) -> Ordering {
                self.0
                    .len()
                    .cmp(&other.0.len())
                    .then_with(|| self.0.cmp(&other.0))
            }
        }
        impl PartialOrd for Roster {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        let mut owners = BTreeSet::<Roster>::new();
        let mut share = |payload: &mut PayloadVec<EntityId>| {
            if payload.is_empty() {
                return;
            }
            let key = Roster(payload.clone());
            if let Some(owner) = owners.get(&key) {
                if !payload.ptr_eq(&owner.0) {
                    *payload = owner.0.clone();
                }
            } else {
                owners.insert(key);
            }
        };
        share(&mut self.lifecycle_entities_inserted);
        share(&mut self.lifecycle_entities_removed);
        share(&mut self.lifecycle_roots_inserted);
        share(&mut self.lifecycle_roots_removed);
        for patch in &mut self.carriers {
            share(&mut patch.inserted);
            share(&mut patch.removed);
        }
    }
}

impl DurableModelDelta {
    pub fn from_parts(mut parts: DurableModelDeltaFields) -> Self {
        if parts == EMPTY_MODEL_DELTA1705 {
            Self::default()
        } else {
            parts.share_identical_rosters1711();
            Self(Some(cfmd_allocator::PayloadBox::new(parts)))
        }
    }
    /// The canonical decoder admitted every member array into its exact
    /// record-local pool; do not compare/allocate those same rosters twice.
    pub(crate) fn from_checked_roster_parts1711(parts: DurableModelDeltaFields) -> Self {
        if parts == EMPTY_MODEL_DELTA1705 {
            Self::default()
        } else {
            Self(Some(cfmd_allocator::PayloadBox::new(parts)))
        }
    }
    pub fn into_parts(self) -> DurableModelDeltaFields {
        self.0
            .map_or_else(DurableModelDeltaFields::default, |p| p.into_inner())
    }
    pub fn shares_owner1705(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => a.ptr_eq(b),
            (None, None) => true,
            _ => false,
        }
    }
}
impl std::ops::Deref for DurableModelDelta {
    type Target = DurableModelDeltaFields;
    fn deref(&self) -> &Self::Target {
        self.0
            .as_ref()
            .map_or(&EMPTY_MODEL_DELTA1705, |p| p.as_ref())
    }
}
impl std::ops::DerefMut for DurableModelDelta {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0
            .get_or_insert_with(|| {
                cfmd_allocator::PayloadBox::new(DurableModelDeltaFields::default())
            })
            .make_mut()
    }
}
impl PartialEq for DurableModelDelta {
    fn eq(&self, other: &Self) -> bool {
        self.shares_owner1705(other)
            || std::ops::Deref::deref(self) == std::ops::Deref::deref(other)
    }
}
impl Eq for DurableModelDelta {}

#[cfg(test)]
#[test]
fn cont1705_model_payload_clone_and_copy_on_write_keep_exact_durable_identity() {
    let frozen = DurableModelDelta::from_parts(DurableModelDeltaFields {
        lifecycle_entities_inserted: (1..=4096).map(EntityId::new).collect(),
        lifecycle_roots_inserted: (1..=4096).map(EntityId::new).collect(),
        ..Default::default()
    });
    let independent = DurableModelDelta::from_parts((&*frozen).clone());
    assert!(!frozen.shares_owner1705(&independent));
    assert_eq!(frozen, independent);
    let mut shared = frozen.clone();
    assert!(frozen.shares_owner1705(&shared));
    let before = shared.lifecycle_entities_inserted.as_ptr();
    assert_eq!(before, frozen.lifecycle_entities_inserted.as_ptr());
    shared.lifecycle_roots_inserted.push(EntityId::new(4097));
    assert_eq!(frozen, independent);
    assert!(!frozen.shares_owner1705(&shared));
    assert_ne!(frozen, shared);
    assert_eq!(frozen.lifecycle_roots_inserted.len(), 4096);
    let mut empty = DurableModelDelta::default();
    let _ = empty.fields.as_mut_slice();
    assert_eq!(empty, DurableModelDelta::default());
}

/// Reusable operation-local coordinates for exact model roundtrips.
/// The caller selects the lifetime/domain; no model root or payload is retained.
#[derive(Debug)]
pub struct HistoricalModelRoundtripScratch1056<
    A: std::alloc::Allocator = cfmd_allocator::HistoryScratchAllocation,
> {
    members: Vec<(EntityId, usize, bool), A>,
    carriers: Vec<(SemanticId, bool, usize), A>,
    edges: Vec<(EntityId, bool, usize), A>,
    fields: Vec<((SemanticId, EntityId), bool, usize), A>,
}

impl<A: std::alloc::Allocator + Copy> HistoricalModelRoundtripScratch1056<A> {
    pub fn new_in(allocator: A) -> Self {
        Self {
            members: Vec::new_in(allocator),
            carriers: Vec::new_in(allocator),
            edges: Vec::new_in(allocator),
            fields: Vec::new_in(allocator),
        }
    }
}

impl Default for HistoricalModelRoundtripScratch1056 {
    fn default() -> Self {
        Self::new_in(cfmd_allocator::HistoryScratchAllocation)
    }
}

/// Compare forward(reverse(after)) with after on one set coordinate. An
/// absent container resets its entire membership, including unlisted members.
/// Otherwise only mentioned members can differ. Last writes win, including
/// noncanonical duplicate/overlapping edits (same semantics as apply_to).
fn model_set_roundtrip1056<'a, A: std::alloc::Allocator>(
    before_count: Option<usize>,
    before_contains: impl Fn(EntityId) -> bool,
    patches: impl Iterator<Item = (bool, &'a [EntityId], &'a [EntityId])>,
    events: &mut Vec<(EntityId, usize, bool), A>,
) -> bool {
    events.clear();
    let mut present = before_count.is_some();
    let mut reset = false;
    for (target_present, inserted, removed) in patches {
        if !target_present || !present {
            events.clear();
            reset = true;
        }
        present = target_present;
        if !present {
            continue;
        }
        for &entity in removed {
            events.push((entity, events.len(), false));
        }
        for &entity in inserted {
            events.push((entity, events.len(), true));
        }
    }
    if present != before_count.is_some() {
        return false;
    }
    if !present {
        return true;
    }
    events.sort_unstable_by_key(|&(entity, sequence, _)| (entity, sequence));
    let mut restored = 0usize;
    for group in events.chunk_by(|a, b| a.0 == b.0) {
        let &(entity, _, final_present) = group.last().expect("nonempty group");
        let original = before_contains(entity);
        if final_present != original {
            return false;
        }
        restored += usize::from(original);
    }
    // No unrelated original member may be lost by a whole-container reset.
    !reset || Some(restored) == before_count
}

fn model_map_roundtrip1056<K: Copy + Ord, P, A: std::alloc::Allocator>(
    reverse: &[P],
    forward: &[P],
    key: impl Fn(&P) -> K,
    parts: impl for<'a> Fn(&'a P) -> (bool, &'a [EntityId], &'a [EntityId]),
    before_count: impl Fn(K) -> Option<usize>,
    before_contains: impl Fn(K, EntityId) -> bool,
    coordinates: &mut Vec<(K, bool, usize), A>,
    members: &mut Vec<(EntityId, usize, bool), A>,
) -> bool {
    coordinates.clear();
    coordinates.extend(
        reverse
            .iter()
            .enumerate()
            .map(|(i, patch)| (key(patch), false, i)),
    );
    coordinates.extend(
        forward
            .iter()
            .enumerate()
            .map(|(i, patch)| (key(patch), true, i)),
    );
    coordinates.sort_unstable();
    coordinates.chunk_by(|a, b| a.0 == b.0).all(|group| {
        let coordinate = group[0].0;
        model_set_roundtrip1056(
            before_count(coordinate),
            |entity| before_contains(coordinate, entity),
            group.iter().map(|&(_, forward_patch, i)| {
                parts(if forward_patch {
                    &forward[i]
                } else {
                    &reverse[i]
                })
            }),
            members,
        )
    })
}

impl DurableModelDelta {
    /// Exact equality of the old reverse/forward roundtrip without cloning and
    /// rebuilding the control endpoint. For live publication use the inverse
    /// as self and the forward delta as reverse, over the source endpoint.
    /// This does not authorize records or prove the canonical complement.
    pub fn certifies_reverse_roundtrip1056<A: std::alloc::Allocator>(
        &self,
        reverse: &Self,
        after: kernel_model::ModelNonRelationView<'_>,
        scratch: &mut HistoricalModelRoundtripScratch1056<A>,
    ) -> bool {
        if !model_map_roundtrip1056(
            &reverse.carriers,
            &self.carriers,
            |p| p.carrier,
            |p| (p.target_present, &p.inserted, &p.removed),
            |kind| after.carriers.get(&kind).map(|set| set.len()),
            |kind, entity| {
                after
                    .carriers
                    .get(&kind)
                    .is_some_and(|set| set.contains(&entity))
            },
            &mut scratch.carriers,
            &mut scratch.members,
        ) {
            return false;
        }
        if !model_map_roundtrip1056(
            &reverse.lifecycle_keeps_alive,
            &self.lifecycle_keeps_alive,
            |p| p.parent,
            |p| (p.target_present, &p.inserted, &p.removed),
            |parent| {
                after
                    .lifecycle
                    .keeps_alive
                    .get(&parent)
                    .map(|set| set.len())
            },
            |parent, entity| {
                after
                    .lifecycle
                    .keeps_alive
                    .get(&parent)
                    .is_some_and(|set| set.contains(&entity))
            },
            &mut scratch.edges,
            &mut scratch.members,
        ) {
            return false;
        }
        if !model_set_roundtrip1056(
            Some(after.lifecycle.entities.len()),
            |entity| after.lifecycle.entities.contains(&entity),
            [
                (
                    true,
                    reverse.lifecycle_entities_inserted.as_slice(),
                    reverse.lifecycle_entities_removed.as_slice(),
                ),
                (
                    true,
                    self.lifecycle_entities_inserted.as_slice(),
                    self.lifecycle_entities_removed.as_slice(),
                ),
            ]
            .into_iter(),
            &mut scratch.members,
        ) {
            return false;
        }
        if !model_set_roundtrip1056(
            Some(after.lifecycle.roots.len()),
            |entity| after.lifecycle.roots.contains(&entity),
            [
                (
                    true,
                    reverse.lifecycle_roots_inserted.as_slice(),
                    reverse.lifecycle_roots_removed.as_slice(),
                ),
                (
                    true,
                    self.lifecycle_roots_inserted.as_slice(),
                    self.lifecycle_roots_removed.as_slice(),
                ),
            ]
            .into_iter(),
            &mut scratch.members,
        ) {
            return false;
        }
        scratch.fields.clear();
        scratch.fields.extend(
            reverse
                .fields
                .iter()
                .enumerate()
                .map(|(i, p)| ((p.field, p.owner), false, i)),
        );
        scratch.fields.extend(
            self.fields
                .iter()
                .enumerate()
                .map(|(i, p)| ((p.field, p.owner), true, i)),
        );
        scratch.fields.sort_unstable();
        scratch.fields.chunk_by(|a, b| a.0 == b.0).all(|group| {
            let &(coordinate, forward, i) = group.last().expect("nonempty group");
            let patch = if forward {
                &self.fields[i]
            } else {
                &reverse.fields[i]
            };
            patch.value.as_ref() == after.fields.get(&coordinate)
        })
    }
}

/// Visits the ordered union of two finite coordinate maps without allocating
/// a third map of keys. The exact ordered graph union is the common model-delta
/// operation for fields, carriers and keeps-alive coordinates.
fn visit_ordered_coordinate_union<'a, K: Ord + 'a, V: 'a>(
    source: impl Iterator<Item = (&'a K, &'a V)>,
    target: impl Iterator<Item = (&'a K, &'a V)>,
    mut visit: impl FnMut(&'a K, Option<&'a V>, Option<&'a V>),
) {
    let mut source = source.peekable();
    let mut target = target.peekable();
    loop {
        match (source.peek(), target.peek()) {
            (Some((source_key, _)), Some((target_key, _))) => match source_key.cmp(target_key) {
                std::cmp::Ordering::Less => {
                    let (key, value) = source.next().expect("peeked source coordinate");
                    visit(key, Some(value), None);
                }
                std::cmp::Ordering::Greater => {
                    let (key, value) = target.next().expect("peeked target coordinate");
                    visit(key, None, Some(value));
                }
                std::cmp::Ordering::Equal => {
                    let (key, old) = source.next().expect("peeked source coordinate");
                    let (_, new) = target.next().expect("peeked target coordinate");
                    visit(key, Some(old), Some(new));
                }
            },
            (Some(_), None) => {
                let (key, value) = source.next().expect("peeked source coordinate");
                visit(key, Some(value), None);
            }
            (None, Some(_)) => {
                let (key, value) = target.next().expect("peeked target coordinate");
                visit(key, None, Some(value));
            }
            (None, None) => break,
        }
    }
}

impl DurableModelDelta {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.carriers.is_empty()
            && self.fields.is_empty()
            && self.lifecycle_entities_inserted.is_empty()
            && self.lifecycle_entities_removed.is_empty()
            && self.lifecycle_roots_inserted.is_empty()
            && self.lifecycle_roots_removed.is_empty()
            && self.lifecycle_keeps_alive.is_empty()
    }

    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn between(source: &DatabaseState, target: &DatabaseState) -> Self {
        Self::between_nonrelation(source.non_relation_view(), target.non_relation_view())
    }

    /// Exact non-relation delta; no relation catalog is accepted by this API.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn between_nonrelation(
        source: kernel_model::ModelNonRelationView<'_>,
        target: kernel_model::ModelNonRelationView<'_>,
    ) -> Self {
        let _phase = cfmd_allocator::AllocationPhase::start("model1063_between");
        let mut carriers = Vec::new();
        if !source.carriers.shares_storage_with(target.carriers) {
            visit_ordered_coordinate_union(
                source.carriers.iter(),
                target.carriers.iter(),
                |carrier, source_set, target_set| {
                    let mut inserted = Vec::new();
                    let mut removed = Vec::new();
                    match (source_set, target_set) {
                        (Some(source_set), Some(target_set)) => {
                            source_set.visit_exact_changes(
                                target_set,
                                |entity, in_source, in_target| match (in_source, in_target) {
                                    (true, false) => removed.push(*entity),
                                    (false, true) => inserted.push(*entity),
                                    _ => {}
                                },
                            );
                        }
                        (Some(source_set), None) => removed.extend(source_set.iter().copied()),
                        (None, Some(target_set)) => inserted.extend(target_set.iter().copied()),
                        (None, None) => {
                            unreachable!("ordered coordinate union emitted empty coordinate")
                        }
                    }
                    if source_set.is_some() != target_set.is_some()
                        || !inserted.is_empty()
                        || !removed.is_empty()
                    {
                        carriers.push(DurableCarrierPatch {
                            carrier: *carrier,
                            target_present: target_set.is_some(),
                            inserted: inserted.into(),
                            removed: removed.into(),
                        });
                    }
                },
            );
        }

        let mut fields = Vec::new();
        source
            .fields
            .visit_exact_changes(&target.fields, |&(field, owner), _, target_value| {
                fields.push(DurableFieldPatch {
                    field,
                    owner,
                    value: target_value.cloned(),
                });
            });

        let (
            lifecycle_entities_inserted,
            lifecycle_entities_removed,
            lifecycle_roots_inserted,
            lifecycle_roots_removed,
            lifecycle_keeps_alive,
        ) = if source.lifecycle.shares_storage_with(&target.lifecycle) {
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
        } else {
            let mut lifecycle_entities_inserted = Vec::new();
            let mut lifecycle_entities_removed = Vec::new();
            source.lifecycle.entities.visit_exact_changes(
                &target.lifecycle.entities,
                |entity, in_source, in_target| match (in_source, in_target) {
                    (true, false) => lifecycle_entities_removed.push(*entity),
                    (false, true) => lifecycle_entities_inserted.push(*entity),
                    _ => {}
                },
            );
            let (lifecycle_roots_inserted, lifecycle_roots_removed) = if source
                .lifecycle
                .roots
                .shares_root_with(&source.lifecycle.entities)
                && target
                    .lifecycle
                    .roots
                    .shares_root_with(&target.lifecycle.entities)
            {
                (
                    lifecycle_entities_inserted.clone(),
                    lifecycle_entities_removed.clone(),
                )
            } else {
                let mut inserted = Vec::new();
                let mut removed = Vec::new();
                source.lifecycle.roots.visit_exact_changes(
                    &target.lifecycle.roots,
                    |entity, in_source, in_target| match (in_source, in_target) {
                        (true, false) => removed.push(*entity),
                        (false, true) => inserted.push(*entity),
                        _ => {}
                    },
                );
                (inserted, removed)
            };

            let mut lifecycle_keeps_alive = Vec::new();
            source.lifecycle.keeps_alive.visit_exact_changes(
                &target.lifecycle.keeps_alive,
                |parent, source_set, target_set| {
                    let (mut inserted, mut removed) = (Vec::new(), Vec::new());
                    match (source_set, target_set) {
                        (Some(source_values), Some(target_values)) => {
                            source_values.visit_exact_changes(target_values, |entity, from, to| {
                                if from && !to {
                                    removed.push(*entity);
                                } else if !from && to {
                                    inserted.push(*entity);
                                }
                            });
                        }
                        (None, Some(target_values)) => {
                            inserted.extend(target_values.iter().copied());
                        }
                        (Some(source_values), None) => {
                            removed.extend(source_values.iter().copied());
                        }
                        (None, None) => unreachable!("exact diff emitted empty coordinate"),
                    }
                    if source_set.is_some() == target_set.is_some()
                        && inserted.is_empty()
                        && removed.is_empty()
                    {
                        return;
                    }
                    lifecycle_keeps_alive.push(DurableKeepsAlivePatch {
                        parent: *parent,
                        target_present: target_set.is_some(),
                        inserted,
                        removed,
                    });
                },
            );
            (
                lifecycle_entities_inserted,
                lifecycle_entities_removed,
                lifecycle_roots_inserted,
                lifecycle_roots_removed,
                lifecycle_keeps_alive,
            )
        };

        Self::from_parts(DurableModelDeltaFields {
            carriers,
            fields,
            lifecycle_entities_inserted: lifecycle_entities_inserted.into(),
            lifecycle_entities_removed: lifecycle_entities_removed.into(),
            lifecycle_roots_inserted: lifecycle_roots_inserted.into(),
            lifecycle_roots_removed: lifecycle_roots_removed.into(),
            lifecycle_keeps_alive,
        })
    }

    /// Builds the exact inverse of this source-relative model delta without
    /// re-diffing the complete target endpoint.
    ///
    /// `self` is assumed to be the exact transition out of `source`.  Every
    /// inverse payload is therefore available either directly from the delta
    /// (set/lifecycle membership changes) or from the touched source
    /// coordinate (field value / container presence).  Complexity is
    /// proportional to the changed coordinates plus source-map lookups rather
    /// than to the cardinality of the complete retained model state.
    #[must_use]
    pub fn complement_from_source(&self, source: &DatabaseState) -> Self {
        self.complement_from_nonrelation(source.non_relation_view())
    }

    /// Inverse patch based only on the borrowed non-relation semantic source.
    #[must_use]
    pub fn complement_from_nonrelation(
        &self,
        source: kernel_model::ModelNonRelationView<'_>,
    ) -> Self {
        let _phase = cfmd_allocator::AllocationPhase::start("model1063_complement");
        let carriers = self
            .carriers
            .iter()
            .map(|patch| DurableCarrierPatch {
                carrier: patch.carrier,
                target_present: source.carriers.contains_key(&patch.carrier),
                inserted: (patch.removed.clone()).into(),
                removed: (patch.inserted.clone()).into(),
            })
            .collect();

        let fields = self
            .fields
            .iter()
            .map(|patch| DurableFieldPatch {
                field: patch.field,
                owner: patch.owner,
                value: source.fields.get(&(patch.field, patch.owner)).cloned(),
            })
            .collect();

        let lifecycle_keeps_alive = self
            .lifecycle_keeps_alive
            .iter()
            .map(|patch| DurableKeepsAlivePatch {
                parent: patch.parent,
                target_present: source.lifecycle.keeps_alive.contains_key(&patch.parent),
                inserted: patch.removed.clone(),
                removed: patch.inserted.clone(),
            })
            .collect();

        Self::from_parts(DurableModelDeltaFields {
            carriers,
            fields,
            lifecycle_entities_inserted: (self.lifecycle_entities_removed.clone()).into(),
            lifecycle_entities_removed: (self.lifecycle_entities_inserted.clone()).into(),
            lifecycle_roots_inserted: (self.lifecycle_roots_removed.clone()).into(),
            lifecycle_roots_removed: (self.lifecycle_roots_inserted.clone()).into(),
            lifecycle_keeps_alive,
        })
    }

    /// Certify the canonical forward delta and its source-derived complement
    /// without materializing a second pair of owned patches. The application
    /// semantics are remove-then-insert, with explicit container presence.
    /// A canonical patch is strictly ordered and changes each coordinate once.
    #[must_use]
    pub fn certifies_canonical_pair1063(
        &self,
        inverse: &Self,
        source: kernel_model::ModelNonRelationView<'_>,
    ) -> bool {
        let _phase = cfmd_allocator::AllocationPhase::start("model1063_canonical_pair");
        fn ordered<T: Ord>(values: &[T]) -> bool {
            values.windows(2).all(|p| p[0] < p[1])
        }
        fn members(
            inserted: &[EntityId],
            removed: &[EntityId],
            contains: impl Fn(&EntityId) -> bool,
        ) -> bool {
            ordered(inserted)
                && ordered(removed)
                && inserted.iter().all(|id| !contains(id))
                && removed.iter().all(contains)
        }
        fn container(
            before: Option<usize>,
            after: bool,
            inserted: &[EntityId],
            removed: &[EntityId],
            contains: impl Fn(&EntityId) -> bool,
        ) -> bool {
            // Deleting a container must enumerate every old member; no hidden
            // reset, redundant patch, or discarded insert is canonical.
            if !after && (before != Some(removed.len()) || !inserted.is_empty()) {
                return false;
            }
            (before.is_some() != after || !inserted.is_empty() || !removed.is_empty())
                && members(inserted, removed, contains)
        }
        if self.lifecycle_entities_inserted != inverse.lifecycle_entities_removed
            || self.lifecycle_entities_removed != inverse.lifecycle_entities_inserted
            || self.lifecycle_roots_inserted != inverse.lifecycle_roots_removed
            || self.lifecycle_roots_removed != inverse.lifecycle_roots_inserted
            || !members(
                &self.lifecycle_entities_inserted,
                &self.lifecycle_entities_removed,
                |id| source.lifecycle.entities.contains(id),
            )
        {
            return false;
        }
        let same_root_edit = source
            .lifecycle
            .roots
            .shares_root_with(&source.lifecycle.entities)
            && self.lifecycle_roots_inserted == self.lifecycle_entities_inserted
            && self.lifecycle_roots_removed == self.lifecycle_entities_removed;
        if !same_root_edit
            && !members(
                &self.lifecycle_roots_inserted,
                &self.lifecycle_roots_removed,
                |id| source.lifecycle.roots.contains(id),
            )
        {
            return false;
        }
        if self.carriers.len() != inverse.carriers.len()
            || !self
                .carriers
                .windows(2)
                .all(|p| p[0].carrier < p[1].carrier)
        {
            return false;
        }
        for (f, r) in self.carriers.iter().zip(&inverse.carriers) {
            let before = source.carriers.get(&f.carrier);
            let same_entity_edit = f.target_present
                && (!f.inserted.is_empty() || !f.removed.is_empty())
                && before.is_some_and(|set| set.shares_root_with(&source.lifecycle.entities))
                && f.inserted == self.lifecycle_entities_inserted
                && f.removed == self.lifecycle_entities_removed;
            if r.carrier != f.carrier
                || r.target_present != before.is_some()
                || r.inserted != f.removed
                || r.removed != f.inserted
                || (!same_entity_edit
                    && !container(
                        before.map(|s| s.len()),
                        f.target_present,
                        &f.inserted,
                        &f.removed,
                        |id| before.is_some_and(|s| s.contains(id)),
                    ))
            {
                return false;
            }
        }
        if self.fields.len() != inverse.fields.len()
            || !self
                .fields
                .windows(2)
                .all(|p| (p[0].field, p[0].owner) < (p[1].field, p[1].owner))
        {
            return false;
        }
        for (f, r) in self.fields.iter().zip(&inverse.fields) {
            let before = source.fields.get(&(f.field, f.owner));
            if (f.field, f.owner) != (r.field, r.owner)
                || f.value.as_ref() == before
                || r.value.as_ref() != before
            {
                return false;
            }
        }
        if self.lifecycle_keeps_alive.len() != inverse.lifecycle_keeps_alive.len()
            || !self
                .lifecycle_keeps_alive
                .windows(2)
                .all(|p| p[0].parent < p[1].parent)
        {
            return false;
        }
        for (f, r) in self
            .lifecycle_keeps_alive
            .iter()
            .zip(&inverse.lifecycle_keeps_alive)
        {
            let before = source.lifecycle.keeps_alive.get(&f.parent);
            if r.parent != f.parent
                || r.target_present != before.is_some()
                || r.inserted != f.removed
                || r.removed != f.inserted
                || !container(
                    before.map(|s| s.len()),
                    f.target_present,
                    &f.inserted,
                    &f.removed,
                    |id| before.is_some_and(|s| s.contains(id)),
                )
            {
                return false;
            }
        }
        true
    }

    pub fn apply_to(&self, state: &mut DatabaseState) {
        self.apply_to_nonrelation(state.non_relation_mut());
    }

    /// Apply only the orthogonal semantic coordinates. Relation rows remain
    /// exclusively owned by the physical/relation-effect publication path.
    pub fn apply_to_nonrelation(&self, state: kernel_model::ModelNonRelationMut<'_>) {
        self.apply_to_nonrelation_in1063(state, cfmd_allocator::MetadataAllocation);
    }

    pub fn apply_to_nonrelation_in1063<A: std::alloc::Allocator + Copy>(
        &self,
        mut state: kernel_model::ModelNonRelationMut<'_>,
        allocator: A,
    ) {
        let _phase = cfmd_allocator::AllocationPhase::start("model1063_apply");
        {
            let _phase = cfmd_allocator::AllocationPhase::start("model1063_membership");
            let entity_changed = !self.lifecycle_entities_removed.is_empty()
                || !self.lifecycle_entities_inserted.is_empty();
            let shares_entity_edit = |patch: &DurableCarrierPatch| {
                patch.target_present
                    && patch.inserted == self.lifecycle_entities_inserted
                    && patch.removed == self.lifecycle_entities_removed
            };
            let source_entities = (entity_changed
                && self.carriers.iter().any(|patch| {
                    shares_entity_edit(patch)
                        && state.carriers.get(&patch.carrier).map_or_else(
                            || state.lifecycle.entities.is_empty(),
                            |members| members.shares_root_with(&state.lifecycle.entities),
                        )
                }))
            .then(|| state.lifecycle.entities.clone());
            let root_changed = !self.lifecycle_roots_removed.is_empty()
                || !self.lifecycle_roots_inserted.is_empty();
            if entity_changed
                && self.lifecycle_entities_inserted == self.lifecycle_roots_inserted
                && self.lifecycle_entities_removed == self.lifecycle_roots_removed
                && (state
                    .lifecycle
                    .entities
                    .shares_root_with(&state.lifecycle.roots)
                    || (state.lifecycle.keeps_alive.is_empty()
                        && state.lifecycle.entities == state.lifecycle.roots))
            {
                let _phase = cfmd_allocator::AllocationPhase::start("model1068_shared_lifecycle");
                let lifecycle = &mut **state.lifecycle;
                lifecycle.entities.apply_member_delta1063(
                    &self.lifecycle_entities_inserted,
                    &self.lifecycle_entities_removed,
                );
                lifecycle.roots = lifecycle.entities.clone();
            } else {
                if entity_changed {
                    state.lifecycle.entities.apply_member_delta1063(
                        &self.lifecycle_entities_inserted,
                        &self.lifecycle_entities_removed,
                    );
                }
                if root_changed {
                    state.lifecycle.roots.apply_member_delta1063(
                        &self.lifecycle_roots_inserted,
                        &self.lifecycle_roots_removed,
                    );
                }
            }
            for patch in &self.carriers {
                if patch.target_present {
                    let shared = source_entities.as_ref().is_some_and(|before| {
                        shares_entity_edit(patch)
                            && state.carriers.get(&patch.carrier).map_or_else(
                                || before.is_empty(),
                                |members| members.shares_root_with(before),
                            )
                    });
                    if shared {
                        let _phase =
                            cfmd_allocator::AllocationPhase::start("model1068_shared_carrier");
                        state
                            .carriers
                            .insert(patch.carrier, state.lifecycle.entities.clone());
                    } else {
                        state
                            .carriers
                            .entry(patch.carrier)
                            .or_default()
                            .apply_member_delta1063(&patch.inserted, &patch.removed);
                    }
                } else {
                    state.carriers.remove(&patch.carrier);
                }
            }
            for patch in &self.lifecycle_keeps_alive {
                if patch.target_present {
                    if let Some(children) = state.lifecycle.keeps_alive.get_mut(&patch.parent) {
                        children.apply_member_delta1063(&patch.inserted, &patch.removed);
                    } else {
                        state
                            .lifecycle
                            .keeps_alive
                            .insert(patch.parent, Default::default());
                        state
                            .lifecycle
                            .keeps_alive
                            .get_mut(&patch.parent)
                            .expect("inserted container")
                            .apply_member_delta1063(&patch.inserted, &patch.removed);
                    }
                } else {
                    state.lifecycle.keeps_alive.remove(&patch.parent);
                }
            }
        }
        state.fields.apply_canonical_writes_in1065(
            self.fields
                .iter()
                .map(|patch| ((patch.field, patch.owner), patch.value.as_ref())),
            allocator,
        );
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableObjectFieldWrite {
    pub owner: EntityId,
    pub field: SemanticId,
    pub value: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "These flags record independent transaction validation facts."
)]
pub struct DurableRelationAuthorization {
    pub relation_write: bool,
    pub object_create: bool,
    pub object_delete: bool,
    pub relationship_attach: bool,
    pub relationship_detach: bool,
    pub relationship_move: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRelationMutation {
    pub relation: SemanticId,
    pub inserted: Vec<Vec<Value>>,
    pub removed: Vec<Vec<Value>>,
    pub object_field_writes: Vec<DurableObjectFieldWrite>,
    pub authorization: DurableRelationAuthorization,
}

impl DurableRelationMutation {
    /// Structural half of the object annotation contract, shared by live
    /// issuance, causal import and retired exact group retry identity.
    pub(crate) fn group_cascade1215(mutations: &[Self]) -> bool {
        mutations.iter().any(|m| !m.removed.is_empty())
            && mutations
                .iter()
                .all(|m| m.authorization.relation_write && m.object_field_writes.is_empty())
    }

    pub(crate) fn group_annotations1215(mutations: &[Self], delta: &DurableModelDelta) -> bool {
        if mutations.iter().any(|m| !m.object_field_writes.is_empty())
            && delta
                .fields
                .windows(2)
                .any(|p| (p[0].field, p[0].owner) >= (p[1].field, p[1].owner))
        {
            return false;
        }
        let mut seen = std::collections::BTreeSet::new();
        mutations.iter().all(|m| {
            (m.object_field_writes.is_empty()
                || (m.authorization.relation_write
                    && (!m.inserted.is_empty() || !m.removed.is_empty())))
                && m.object_field_writes
                    .windows(2)
                    .all(|w| (w[0].owner, w[0].field) < (w[1].owner, w[1].field))
                && m.object_field_writes.iter().all(|w| {
                    seen.insert((w.field, w.owner))
                        && delta
                            .fields
                            .binary_search_by_key(&(w.field, w.owner), |p| (p.field, p.owner))
                            .ok()
                            .is_some_and(|i| delta.fields[i].value.as_ref() == Some(&w.value))
                })
        })
    }
}

/// Durable identity of one semantic Rewrite family attached to one relation
/// mutation. Explicit user inputs/effects are not duplicated here: the exact
/// typed relation delta is persisted once in the same intent, while these IDs
/// preserve future merge/rebase meaning that endpoint equality cannot recover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DurableRelationRewriteIntent {
    pub relation: SemanticId,
    pub rewrite_spec: SemanticId,
    pub law_set: SemanticId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRelationResolution {
    pub relation_mutations: Vec<DurableRelationMutation>,
    pub rewrite_intents: Vec<DurableRelationRewriteIntent>,
    pub causal_parents: Vec<RevisionId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::large_enum_variant,
    reason = "Preserve inline state ownership without adding allocations."
)]
pub enum DurableRevisionChange {
    RelationData {
        semantic_revision: SemanticRevision,
        relation_mutations: Vec<DurableRelationMutation>,
        /// Exact Single-Carrier transition framing for relation-data revisions.
        /// Legacy relation mutations remain temporarily for intent/rebase compatibility.
        carrier_effect: Option<kernel_semantics::CarrierCommitEffect>,
    },
    MixedRevision {
        semantic_revision: SemanticRevision,
        relation_mutations: Vec<DurableRelationMutation>,
        model_delta: DurableModelDelta,
        /// Exact inverse/recovery material for the realized model-side effect.
        /// This belongs to publication/recovery authority, never client identity.
        model_complement: Option<Box<DurableModelDelta>>,
        /// Exact Single-Carrier transition framing for migrated mixed revisions.
        /// Legacy relation mutations remain temporarily for authorization/rebase
        /// compatibility while runtime consumers are cut over.
        carrier_effect: Option<kernel_semantics::CarrierCommitEffect>,
    },
    /// The canonical encoded target belongs exclusively to the client intent.
    /// The realized change is a shape certificate, not a second row payload.
    FullRevision,
    FullRevisionAndMaterializations,
    /// The migration program is owned once by the canonical intent.
    SchemaMigration,
}

impl DurableRevisionChange {
    /// Canonical causal projection of the exact durable PREPARE realization.
    /// When the Carrier owns the actual transition, its row mutations are not
    /// copied into a second causal payload; the original client intent remains
    /// unchanged and is independently compared at admission.
    #[must_use]
    pub fn canonical_causal_projection(&self) -> Self {
        match self {
            Self::RelationData {
                semantic_revision,
                carrier_effect: Some(carrier_effect),
                ..
            } => Self::RelationData {
                semantic_revision: *semantic_revision,
                relation_mutations: Vec::new(),
                carrier_effect: Some(carrier_effect.clone()),
            },
            Self::MixedRevision {
                semantic_revision,
                model_delta,
                model_complement,
                carrier_effect: Some(carrier_effect),
                ..
            } => Self::MixedRevision {
                semantic_revision: *semantic_revision,
                relation_mutations: Vec::new(),
                model_delta: model_delta.clone(),
                model_complement: model_complement.clone(),
                carrier_effect: Some(carrier_effect.clone()),
            },
            _ => self.clone(),
        }
    }

    /// Compare an already decoded causal payload to the canonical PREPARE
    /// projection without allocating a second projection of either endpoint.
    pub fn matches_causal_projection1069(&self, projected: &Self) -> bool {
        match (self, projected) {
            (
                Self::RelationData {
                    semantic_revision,
                    carrier_effect: Some(carrier),
                    ..
                },
                Self::RelationData {
                    semantic_revision: target_semantic,
                    relation_mutations,
                    carrier_effect: Some(target_carrier),
                },
            ) => {
                semantic_revision == target_semantic
                    && relation_mutations.is_empty()
                    && carrier == target_carrier
            }
            (
                Self::MixedRevision {
                    semantic_revision,
                    model_delta,
                    model_complement,
                    carrier_effect: Some(carrier),
                    ..
                },
                Self::MixedRevision {
                    semantic_revision: target_semantic,
                    relation_mutations,
                    model_delta: target_delta,
                    model_complement: target_complement,
                    carrier_effect: Some(target_carrier),
                },
            ) => {
                semantic_revision == target_semantic
                    && relation_mutations.is_empty()
                    && model_delta == target_delta
                    && model_complement == target_complement
                    && carrier == target_carrier
            }
            _ => self == projected,
        }
    }

    /// One realization-family law for full target and schema migration payloads.
    /// These families carry all canonical bytes in the intent; the change may
    /// only attest the matching shape, never supply an independent target.
    #[must_use]
    pub fn matches_canonical_intent(&self, intent: &DurableTransactionIntent) -> bool {
        match (self, intent) {
            (
                Self::FullRevision,
                DurableTransactionIntent::FullRevision {
                    materializations: None,
                    ..
                },
            )
            | (
                Self::FullRevisionAndMaterializations,
                DurableTransactionIntent::FullRevision {
                    materializations: Some(_),
                    ..
                },
            )
            | (Self::SchemaMigration, DurableTransactionIntent::SchemaMigration { .. }) => true,
            (
                Self::FullRevision | Self::FullRevisionAndMaterializations | Self::SchemaMigration,
                _,
            )
            | (
                _,
                DurableTransactionIntent::FullRevision { .. }
                | DurableTransactionIntent::SchemaMigration { .. },
            ) => false,
            _ => true,
        }
    }
}

/// Exact client-visible intent retained across WAL, checkpoint rotation and
/// restart. Relation-data transactions retain their immutable source/target
/// lineage plus the exact typed delta instead of duplicating the complete target
/// Revision. Full-revision replacements still retain canonical target bytes.
/// Canonical v1 lifetime designation on the original RelationData WAL intent.
/// Absence on pre-v1 histories never grants selective retirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationDataRetention805 {
    Forever,
    UntilEpoch(u64),
    UntilRevision(RevisionId),
}

impl RelationDataRetention805 {
    #[must_use]
    pub fn release_is_due(self, head: RevisionId, epoch: u64) -> bool {
        match self {
            Self::Forever => false,
            Self::UntilEpoch(deadline) => epoch >= deadline,
            Self::UntilRevision(deadline) => head >= deadline,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::large_enum_variant,
    reason = "Preserve inline state ownership without adding allocations."
)]
pub enum DurableTransactionIntent {
    RelationData {
        source_revision: RevisionId,
        target_revision: RevisionId,
        semantic_revision: SemanticRevision,
        relation_mutations: cfmd_allocator::PayloadVec<DurableRelationMutation>,
        client_guard_digest: Option<ClientIntentGuardDigest>,
        retention805: Option<RelationDataRetention805>,
        causal_observations: Vec<DurableCausalObservationCoordinate>,
        causal_observation_groups: Vec<DurableCausalObservationGroup>,
        relational_causal_observations: Vec<DurableRelationalCausalObservation>,
        semantic_modules: Vec<BuiltinSemanticModuleSpec>,
    },
    RelationRewrite {
        source_revision: RevisionId,
        target_revision: RevisionId,
        semantic_revision: SemanticRevision,
        relation_mutations: cfmd_allocator::PayloadVec<DurableRelationMutation>,
        rewrite_intents: Vec<DurableRelationRewriteIntent>,
        semantic_modules: Vec<BuiltinSemanticModuleSpec>,
    },
    RelationResolution {
        source_revision: RevisionId,
        target_revision: RevisionId,
        semantic_revision: SemanticRevision,
        relation_mutations: cfmd_allocator::PayloadVec<DurableRelationMutation>,
        rewrite_intents: Vec<DurableRelationRewriteIntent>,
        causal_parents: Vec<RevisionId>,
        semantic_modules: Vec<BuiltinSemanticModuleSpec>,
    },
    MixedRevision {
        source_revision: RevisionId,
        target_revision: RevisionId,
        semantic_revision: SemanticRevision,
        relation_mutations: cfmd_allocator::PayloadVec<DurableRelationMutation>,
        model_delta: DurableModelDelta,
        client_guard_digest: Option<ClientIntentGuardDigest>,
        causal_observations: Vec<DurableCausalObservationCoordinate>,
        causal_observation_groups: Vec<DurableCausalObservationGroup>,
        relational_causal_observations: Vec<DurableRelationalCausalObservation>,
        semantic_modules: Vec<BuiltinSemanticModuleSpec>,
    },
    FullRevision {
        target_revision: RevisionId,
        encoded_target_revision: Vec<u8>,
        materializations: Option<Vec<DurableMaterializationSpec>>,
        semantic_modules: Vec<BuiltinSemanticModuleSpec>,
    },
    SchemaMigration {
        source_revision: RevisionId,
        target_revision: RevisionId,
        program: kernel_transport::SchemaMigrationProgram,
        migration_complement: DurableMigrationComplement,
        semantic_modules: Arc<Vec<BuiltinSemanticModuleSpec>>,
    },
}

/// Canonical retry identity projected from a durable transaction record.
///
/// Realized publication state, recovery complements, formation/target revision
/// ids and executable deployment artifacts are intentionally absent.  They are
/// proof/recovery authorities, not part of the client request identity.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::large_enum_variant,
    reason = "Preserve inline state ownership without adding allocations."
)]
pub enum DurableClientIntent {
    RelationData {
        semantic_revision: SemanticRevision,
        relation_mutations: cfmd_allocator::PayloadVec<DurableRelationMutation>,
        guard_digest: Option<ClientIntentGuardDigest>,
        retention805: Option<RelationDataRetention805>,
    },
    MixedRevision {
        semantic_revision: SemanticRevision,
        relation_mutations: cfmd_allocator::PayloadVec<DurableRelationMutation>,
        model_delta: DurableModelDelta,
        guard_digest: Option<ClientIntentGuardDigest>,
    },
    RelationRewrite {
        semantic_revision: SemanticRevision,
        relation_mutations: cfmd_allocator::PayloadVec<DurableRelationMutation>,
        rewrite_intents: Vec<DurableRelationRewriteIntent>,
    },
    RelationResolution {
        semantic_revision: SemanticRevision,
        relation_mutations: cfmd_allocator::PayloadVec<DurableRelationMutation>,
        rewrite_intents: Vec<DurableRelationRewriteIntent>,
        causal_parents: Vec<RevisionId>,
    },
    FullRevision {
        encoded_target_revision: Vec<u8>,
        materializations: Option<Vec<DurableMaterializationSpec>>,
    },
    SchemaMigration {
        program: kernel_transport::SchemaMigrationProgram,
        migration_complement: Option<DurableMigrationComplement>,
    },
}

/// Borrowed exact retry projection of an already verified durable effect.
/// This view does not own or copy mutation rows and is never stored as a second authority.
#[derive(Debug, PartialEq, Eq)]
pub enum DurableClientIntentView<'a> {
    RelationData {
        semantic_revision: SemanticRevision,
        mutations: &'a [DurableRelationMutation],
        guard: Option<ClientIntentGuardDigest>,
        retention805: Option<RelationDataRetention805>,
    },
    MixedRevision {
        semantic_revision: SemanticRevision,
        mutations: &'a [DurableRelationMutation],
        delta: &'a DurableModelDelta,
        guard: Option<ClientIntentGuardDigest>,
    },
    RelationRewrite {
        semantic_revision: SemanticRevision,
        mutations: &'a [DurableRelationMutation],
        rewrites: &'a [DurableRelationRewriteIntent],
    },
    RelationResolution {
        semantic_revision: SemanticRevision,
        mutations: &'a [DurableRelationMutation],
        rewrites: &'a [DurableRelationRewriteIntent],
        parents: &'a [RevisionId],
    },
    FullRevision {
        target: &'a [u8],
        materializations: Option<&'a [DurableMaterializationSpec]>,
    },
    SchemaMigration {
        program: &'a kernel_transport::SchemaMigrationProgram,
        migration_complement: Option<&'a DurableMigrationComplement>,
    },
}

impl<'a> From<&'a DurableClientIntent> for DurableClientIntentView<'a> {
    fn from(intent: &'a DurableClientIntent) -> Self {
        match intent {
            DurableClientIntent::RelationData {
                semantic_revision,
                relation_mutations,
                guard_digest,
                retention805,
            } => Self::RelationData {
                semantic_revision: *semantic_revision,
                mutations: relation_mutations,
                guard: *guard_digest,
                retention805: *retention805,
            },
            DurableClientIntent::MixedRevision {
                semantic_revision,
                relation_mutations,
                model_delta,
                guard_digest,
            } => Self::MixedRevision {
                semantic_revision: *semantic_revision,
                mutations: relation_mutations,
                delta: model_delta,
                guard: *guard_digest,
            },
            DurableClientIntent::RelationRewrite {
                semantic_revision,
                relation_mutations,
                rewrite_intents,
            } => Self::RelationRewrite {
                semantic_revision: *semantic_revision,
                mutations: relation_mutations,
                rewrites: rewrite_intents,
            },
            DurableClientIntent::RelationResolution {
                semantic_revision,
                relation_mutations,
                rewrite_intents,
                causal_parents,
            } => Self::RelationResolution {
                semantic_revision: *semantic_revision,
                mutations: relation_mutations,
                rewrites: rewrite_intents,
                parents: causal_parents,
            },
            DurableClientIntent::FullRevision {
                encoded_target_revision,
                materializations,
            } => Self::FullRevision {
                target: encoded_target_revision,
                materializations: materializations.as_deref(),
            },
            DurableClientIntent::SchemaMigration {
                program,
                migration_complement,
            } => Self::SchemaMigration {
                program,
                migration_complement: migration_complement.as_ref(),
            },
        }
    }
}

impl<'a> From<&'a DurableTransactionIntent> for DurableClientIntentView<'a> {
    fn from(intent: &'a DurableTransactionIntent) -> Self {
        match intent {
            DurableTransactionIntent::RelationData {
                semantic_revision,
                relation_mutations,
                client_guard_digest,
                retention805,
                ..
            } => Self::RelationData {
                semantic_revision: *semantic_revision,
                mutations: relation_mutations,
                guard: *client_guard_digest,
                retention805: *retention805,
            },
            DurableTransactionIntent::MixedRevision {
                semantic_revision,
                relation_mutations,
                model_delta,
                client_guard_digest,
                ..
            } => Self::MixedRevision {
                semantic_revision: *semantic_revision,
                mutations: relation_mutations,
                delta: model_delta,
                guard: *client_guard_digest,
            },
            DurableTransactionIntent::RelationRewrite {
                semantic_revision,
                relation_mutations,
                rewrite_intents,
                ..
            } => Self::RelationRewrite {
                semantic_revision: *semantic_revision,
                mutations: relation_mutations,
                rewrites: rewrite_intents,
            },
            DurableTransactionIntent::RelationResolution {
                semantic_revision,
                relation_mutations,
                rewrite_intents,
                causal_parents,
                ..
            } => Self::RelationResolution {
                semantic_revision: *semantic_revision,
                mutations: relation_mutations,
                rewrites: rewrite_intents,
                parents: causal_parents,
            },
            DurableTransactionIntent::FullRevision {
                encoded_target_revision,
                materializations,
                ..
            } => Self::FullRevision {
                target: encoded_target_revision,
                materializations: materializations.as_deref(),
            },
            DurableTransactionIntent::SchemaMigration {
                program,
                migration_complement,
                ..
            } => Self::SchemaMigration {
                program,
                migration_complement: Some(migration_complement),
            },
        }
    }
}

/// A sealed request owns its intent. A revision-producing request refers to the
/// exact causal record instead of retaining a second copy of its row mutations.
#[derive(Debug, Clone)]
pub enum DurableCommittedIntentAuthority {
    Sealed(Arc<DurableClientIntent>),
    RetiredCarrierH0002(Arc<RetiredCarrierIntentH0002>),
    Effect(Arc<super::causal::DurableRevisionEffectRecord>),
}

#[derive(Debug)]
pub struct RetiredCarrierIntentH0002 {
    intent: DurableClientIntent,
    identity: [[u8; 32]; 2],
}

impl DurableCommittedIntentAuthority {
    fn view(&self) -> DurableClientIntentView<'_> {
        match self {
            Self::Sealed(intent) => DurableClientIntentView::from(intent.as_ref()),
            Self::RetiredCarrierH0002(retired) => DurableClientIntentView::from(&retired.intent),
            Self::Effect(effect) => DurableClientIntentView::from(&effect.intent),
        }
    }
}

impl PartialEq for DurableCommittedIntentAuthority {
    fn eq(&self, other: &Self) -> bool {
        let same_retired_identity = match (self, other) {
            (Self::RetiredCarrierH0002(a), Self::RetiredCarrierH0002(b)) => {
                a.identity == b.identity
            }
            (Self::RetiredCarrierH0002(_), _) | (_, Self::RetiredCarrierH0002(_)) => false,
            _ => true,
        };
        same_retired_identity && self.view() == other.view()
    }
}
impl Eq for DurableCommittedIntentAuthority {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableCommittedTransaction {
    pub target_revision: RevisionId,
    pub intent: DurableCommittedIntentAuthority,
    native_cohort_retry_identity1162: Result<Option<[u8; 32]>, CodecError>,
    atomic_group_retry1213: Option<(crate::DurableAtomicGroup1213, RevisionId)>,
    guarded_group_retry1219: Option<Arc<DurableGroupObservationIdentity1219>>,
}

impl DurableCommittedTransaction {
    #[must_use]
    pub fn from_descriptor_intent(
        target_revision: RevisionId,
        intent: &DurableTransactionIntent,
    ) -> Self {
        Self::from_client_intent(target_revision, intent.client_intent_owned())
            .with_native_cohort_retry_identity1162(
                crate::metadata::native_cohort_retry_identity1162(
                    intent.relational_causal_observations(),
                ),
            )
            .with_guarded_group_retry1219(
                DurableGroupObservationIdentity1219::from_intent(intent).map(Arc::new),
            )
    }

    #[must_use]
    pub fn from_client_intent(target_revision: RevisionId, intent: DurableClientIntent) -> Self {
        Self {
            target_revision,
            intent: DurableCommittedIntentAuthority::Sealed(Arc::new(intent)),
            native_cohort_retry_identity1162: Ok(None),
            atomic_group_retry1213: None,
            guarded_group_retry1219: None,
        }
    }

    #[must_use]
    pub fn from_effect(effect: Arc<super::causal::DurableRevisionEffectRecord>) -> Self {
        Self {
            target_revision: effect.target_revision,
            native_cohort_retry_identity1162: crate::metadata::native_cohort_retry_identity1162(
                effect.intent.relational_causal_observations(),
            ),
            atomic_group_retry1213: effect
                .atomic_group1213
                .map(|group| (group, effect.source_revision)),
            guarded_group_retry1219: DurableGroupObservationIdentity1219::from_intent(
                &effect.intent,
            )
            .map(Arc::new),
            intent: DurableCommittedIntentAuthority::Effect(effect),
        }
    }

    #[must_use]
    pub const fn target_revision(&self) -> RevisionId {
        self.target_revision
    }

    pub fn borrowed_client_intent(&self) -> DurableClientIntentView<'_> {
        self.intent.view()
    }

    #[must_use]
    pub(crate) fn shared_effect(&self) -> Option<&Arc<super::causal::DurableRevisionEffectRecord>> {
        match &self.intent {
            DurableCommittedIntentAuthority::Effect(effect) => Some(effect),
            DurableCommittedIntentAuthority::Sealed(_)
            | DurableCommittedIntentAuthority::RetiredCarrierH0002(_) => None,
        }
    }

    pub(crate) fn native_cohort_retry_identity1162(&self) -> Result<Option<[u8; 32]>, CodecError> {
        self.native_cohort_retry_identity1162
    }

    pub(crate) fn with_native_cohort_retry_identity1162(
        mut self,
        identity: Result<Option<[u8; 32]>, CodecError>,
    ) -> Self {
        self.native_cohort_retry_identity1162 = identity;
        self
    }

    pub fn atomic_group_retry1213(&self) -> Option<(crate::DurableAtomicGroup1213, RevisionId)> {
        self.atomic_group_retry1213
    }

    pub(crate) fn with_atomic_group_retry1213(
        mut self,
        identity: Option<(crate::DurableAtomicGroup1213, RevisionId)>,
    ) -> Self {
        self.atomic_group_retry1213 = identity;
        self
    }

    pub fn guarded_group_retry1219(&self) -> Option<&DurableGroupObservationIdentity1219> {
        self.guarded_group_retry1219.as_deref()
    }

    pub(crate) fn with_guarded_group_retry1219(
        mut self,
        identity: Option<Arc<DurableGroupObservationIdentity1219>>,
    ) -> Self {
        self.guarded_group_retry1219 = identity;
        self
    }

    pub(crate) fn validate_atomic_group_retry1213(
        &self,
        tx: ClientTransactionId,
    ) -> Result<(), &'static str> {
        let guarded = self
            .client_guard_digest()
            .is_some_and(ClientIntentGuardDigest::is_atomic_group_guarded1219);
        if guarded != self.guarded_group_retry1219.is_some()
            || (guarded && self.atomic_group_retry1213.is_none())
        {
            return Err("guarded group retry lacks exact observation identity");
        }
        if let Some((group, source)) = self.atomic_group_retry1213 {
            group.validate(tx, source, self.target_revision)?;
            if self
                .guarded_group_retry1219()
                .is_some_and(|identity| identity.source() != source)
            {
                return Err("guarded group retry belongs to another prefix");
            }
            let plain = match self.borrowed_client_intent() {
                DurableClientIntentView::RelationData {
                    guard,
                    retention805: None,
                    mutations,
                    ..
                } if guard.is_none()
                    || guard == Some(ClientIntentGuardDigest::atomic_group_guarded1219()) =>
                {
                    !mutations.is_empty()
                        && mutations.iter().all(|m| m.object_field_writes.is_empty())
                }
                DurableClientIntentView::RelationData {
                    guard: Some(guard),
                    retention805: None,
                    mutations,
                    ..
                } if guard
                    .group_historical1217()
                    .is_some_and(|(_, target)| target <= source) =>
                {
                    !mutations.is_empty()
                        && mutations.iter().all(|m| {
                            m.object_field_writes.is_empty()
                                && m.authorization == DurableRelationAuthorization::default()
                        })
                }
                DurableClientIntentView::MixedRevision {
                    guard,
                    delta,
                    mutations,
                    ..
                } if guard.is_none()
                    || guard == Some(ClientIntentGuardDigest::atomic_group_guarded1219()) =>
                {
                    !delta.is_empty()
                        && DurableRelationMutation::group_annotations1215(mutations, delta)
                }
                DurableClientIntentView::MixedRevision {
                    guard: Some(guard),
                    delta,
                    mutations,
                    ..
                } if guard
                    .group_historical1217()
                    .is_some_and(|(_, target)| target <= source) =>
                {
                    !delta.is_empty()
                        && mutations.iter().all(|m| {
                            m.object_field_writes.is_empty()
                                && m.authorization == DurableRelationAuthorization::default()
                        })
                }
                DurableClientIntentView::MixedRevision {
                    guard: Some(guard),
                    mutations,
                    ..
                } if guard.is_atomic_group_cascade1215() => {
                    DurableRelationMutation::group_cascade1215(mutations)
                }
                _ => false,
            };
            if !plain || (!guarded && self.native_cohort_retry_identity1162 != Ok(None)) {
                return Err("atomic group retry outside original member grammar");
            }
        }
        Ok(())
    }

    /// Bind exact original observations even after causal retirement. The
    /// compact canonical digest is retry identity only, not a replay proof.
    #[must_use]
    pub fn matches_native_cohort_retry1162(
        &self,
        requested: &[DurableRelationalCausalObservation],
    ) -> bool {
        let (Ok(saved), Ok(proposed)) = (
            self.native_cohort_retry_identity1162(),
            crate::metadata::native_cohort_retry_identity1162(requested),
        ) else {
            return false;
        };
        if saved != proposed {
            return false;
        }
        if saved.is_none() {
            return true;
        }
        let Some(effect) = self.shared_effect() else {
            return true;
        };
        let mut ordered = requested.to_vec();
        ordered.sort_by_key(|item| item.observation_id);
        effect.intent.relational_causal_observations() == ordered.as_slice()
    }

    pub fn client_intent_owned(&self) -> DurableClientIntent {
        match &self.intent {
            DurableCommittedIntentAuthority::Sealed(intent) => intent.as_ref().clone(),
            DurableCommittedIntentAuthority::RetiredCarrierH0002(retired) => retired.intent.clone(),
            DurableCommittedIntentAuthority::Effect(effect) => effect.intent.client_intent_owned(),
        }
    }

    pub(crate) fn retire_effect_h0002(&self) -> Result<Self, CodecError> {
        let Some(effect) = self.shared_effect() else {
            return Ok(self.clone());
        };
        let intent = self.client_intent_owned();
        if let DurableRevisionChange::RelationData {
            carrier_effect: Some(carrier),
            ..
        } = &effect.change
        {
            return Ok(Self::from_retired_carrier_h0002(
                self.target_revision,
                intent,
                [
                    crate::metadata::carrier_retry_digest_h0002(carrier, false)?,
                    crate::metadata::carrier_retry_digest_h0002(carrier, true)?,
                ],
            )
            .with_native_cohort_retry_identity1162(self.native_cohort_retry_identity1162)
            .with_atomic_group_retry1213(self.atomic_group_retry1213)
            .with_guarded_group_retry1219(self.guarded_group_retry1219.clone()));
        }
        Ok(Self::from_client_intent(self.target_revision, intent)
            .with_native_cohort_retry_identity1162(self.native_cohort_retry_identity1162)
            .with_atomic_group_retry1213(self.atomic_group_retry1213)
            .with_guarded_group_retry1219(self.guarded_group_retry1219.clone()))
    }

    pub(crate) fn from_retired_carrier_h0002(
        target_revision: RevisionId,
        intent: DurableClientIntent,
        identity: [[u8; 32]; 2],
    ) -> Self {
        Self {
            target_revision,
            intent: DurableCommittedIntentAuthority::RetiredCarrierH0002(Arc::new(
                RetiredCarrierIntentH0002 { intent, identity },
            )),
            native_cohort_retry_identity1162: Ok(None),
            atomic_group_retry1213: None,
            guarded_group_retry1219: None,
        }
    }

    pub(crate) fn retired_carrier_identity_h0002(&self) -> Option<[[u8; 32]; 2]> {
        match &self.intent {
            DurableCommittedIntentAuthority::RetiredCarrierH0002(retired) => Some(retired.identity),
            _ => None,
        }
    }

    /// Only the committed retry ledger may admit an exact finite retry once
    /// its original causal record is legally retired. This is not live effect
    /// or inverse authority. The digest assumes SHA-256 collision resistance.
    pub fn matches_retired_carrier_h0002(
        &self,
        submitted: &kernel_semantics::CarrierCommitEffect,
        guard: ClientIntentGuardDigest,
    ) -> bool {
        let Some(identity) = self.retired_carrier_identity_h0002() else {
            return false;
        };
        let include_order = !submitted.delete_order1110().is_empty();
        self.target_revision == submitted.target_revision()
            && self
                .client_guard_digest()
                .is_none_or(|saved| saved == guard)
            && crate::metadata::carrier_retry_digest_h0002(submitted, include_order)
                .is_ok_and(|digest| digest == identity[usize::from(include_order)])
    }

    #[must_use]
    pub fn same_client_intent(&self, requested: &DurableTransactionIntent) -> bool {
        self.borrowed_client_intent() == DurableClientIntentView::from(requested)
            && self.guarded_group_retry1219()
                == DurableGroupObservationIdentity1219::from_intent(requested).as_ref()
            && self.matches_native_cohort_retry1162(requested.relational_causal_observations())
    }

    #[must_use]
    pub fn same_sealed_intent(&self, requested: &DurableClientIntent) -> bool {
        self.borrowed_client_intent() == DurableClientIntentView::from(requested)
    }

    #[must_use]
    pub fn is_schema_migration(&self) -> bool {
        matches!(
            self.borrowed_client_intent(),
            DurableClientIntentView::SchemaMigration { .. }
        )
    }

    #[must_use]
    pub fn resolution_parents(&self) -> Option<&[RevisionId]> {
        match self.borrowed_client_intent() {
            DurableClientIntentView::RelationResolution { parents, .. } => Some(parents),
            _ => None,
        }
    }

    #[must_use]
    pub fn matches_mixed_client_intent(
        &self,
        semantic_revision: SemanticRevision,
        relation_mutations: &[DurableRelationMutation],
        model_delta: &DurableModelDelta,
        guard_digest: Option<ClientIntentGuardDigest>,
    ) -> bool {
        self.borrowed_client_intent()
            == DurableClientIntentView::MixedRevision {
                semantic_revision,
                mutations: relation_mutations,
                delta: model_delta,
                guard: guard_digest,
            }
    }

    #[must_use]
    pub fn client_guard_digest(&self) -> Option<ClientIntentGuardDigest> {
        match self.borrowed_client_intent() {
            DurableClientIntentView::RelationData { guard, .. }
            | DurableClientIntentView::MixedRevision { guard, .. } => guard,
            _ => None,
        }
    }
}

impl DurableTransactionIntent {
    /// The designation is part of the original immutable WAL intent and its retry
    /// projection. It cannot be supplied by a later checkpoint/read-only caller.
    #[must_use]
    pub fn with_relation_retention805(mut self, retention: RelationDataRetention805) -> Self {
        if let Self::RelationData { retention805, .. } = &mut self {
            *retention805 = Some(retention);
        }
        self
    }

    #[must_use]
    pub fn relation_retention805(&self) -> Option<RelationDataRetention805> {
        match self {
            Self::RelationData { retention805, .. } => *retention805,
            _ => None,
        }
    }

    /// Returns whether two durable realizations carry the same client-visible
    /// semantic intent even when they were certified against different live
    /// revisions.
    ///
    /// Source/target revision ids and source-relative recovery complements are
    /// realization metadata, not the logical request identity.  Relation and
    /// mixed-data intents therefore compare their canonical forward effect and
    /// pinned semantic authority.  Full replacements, schema migrations and
    /// causal resolutions remain exact because their endpoint/parent identity
    /// is part of the requested operation itself.
    #[must_use]
    pub fn client_intent_owned(&self) -> DurableClientIntent {
        match self {
            Self::RelationData {
                semantic_revision,
                relation_mutations,
                client_guard_digest,
                retention805,
                ..
            } => DurableClientIntent::RelationData {
                semantic_revision: *semantic_revision,
                relation_mutations: relation_mutations.clone(),
                guard_digest: *client_guard_digest,
                retention805: *retention805,
            },
            Self::MixedRevision {
                semantic_revision,
                relation_mutations,
                model_delta,
                client_guard_digest,
                ..
            } => DurableClientIntent::MixedRevision {
                semantic_revision: *semantic_revision,
                relation_mutations: relation_mutations.clone(),
                model_delta: model_delta.clone(),
                guard_digest: *client_guard_digest,
            },
            Self::RelationRewrite {
                semantic_revision,
                relation_mutations,
                rewrite_intents,
                ..
            } => DurableClientIntent::RelationRewrite {
                semantic_revision: *semantic_revision,
                relation_mutations: relation_mutations.clone(),
                rewrite_intents: rewrite_intents.clone(),
            },
            Self::RelationResolution {
                semantic_revision,
                relation_mutations,
                rewrite_intents,
                causal_parents,
                ..
            } => DurableClientIntent::RelationResolution {
                semantic_revision: *semantic_revision,
                relation_mutations: relation_mutations.clone(),
                rewrite_intents: rewrite_intents.clone(),
                causal_parents: causal_parents.clone(),
            },
            Self::FullRevision {
                encoded_target_revision,
                materializations,
                ..
            } => DurableClientIntent::FullRevision {
                encoded_target_revision: encoded_target_revision.clone(),
                materializations: materializations.clone(),
            },
            Self::SchemaMigration {
                program,
                migration_complement,
                ..
            } => DurableClientIntent::SchemaMigration {
                program: program.clone(),
                migration_complement: Some(migration_complement.clone()),
            },
        }
    }

    #[must_use]
    pub fn same_client_intent(&self, other: &Self) -> bool {
        DurableClientIntentView::from(self) == DurableClientIntentView::from(other)
    }

    #[must_use]
    pub fn matches_mixed_client_intent(
        &self,
        semantic_revision: SemanticRevision,
        relation_mutations: &[DurableRelationMutation],
        model_delta: &DurableModelDelta,
        guard_digest: Option<ClientIntentGuardDigest>,
    ) -> bool {
        DurableClientIntentView::from(self)
            == DurableClientIntentView::MixedRevision {
                semantic_revision,
                mutations: relation_mutations,
                delta: model_delta,
                guard: guard_digest,
            }
    }

    #[must_use]
    pub const fn client_guard_digest(&self) -> Option<ClientIntentGuardDigest> {
        match self {
            Self::RelationData {
                client_guard_digest,
                ..
            }
            | Self::MixedRevision {
                client_guard_digest,
                ..
            } => *client_guard_digest,
            _ => None,
        }
    }

    #[must_use]
    pub fn with_client_guard_digest(mut self, digest: Option<ClientIntentGuardDigest>) -> Self {
        match &mut self {
            Self::RelationData {
                client_guard_digest,
                ..
            }
            | Self::MixedRevision {
                client_guard_digest,
                ..
            } => {
                *client_guard_digest = digest;
            }
            _ => debug_assert!(digest.is_none()),
        }
        self
    }

    #[must_use]
    pub fn with_causal_observations(
        mut self,
        coordinates: impl IntoIterator<Item = DurableCausalObservationCoordinate>,
    ) -> Self {
        let mut coordinates = coordinates.into_iter().collect::<Vec<_>>();
        coordinates.sort();
        coordinates.dedup();
        match &mut self {
            Self::RelationData {
                causal_observations,
                ..
            }
            | Self::MixedRevision {
                causal_observations,
                ..
            } => {
                *causal_observations = coordinates;
            }
            _ => debug_assert!(coordinates.is_empty()),
        }
        self
    }

    #[must_use]
    pub fn with_causal_observation_groups(
        mut self,
        groups: impl IntoIterator<Item = DurableCausalObservationGroup>,
    ) -> Self {
        let mut groups = groups.into_iter().collect::<Vec<_>>();
        groups.sort();
        groups.dedup();
        match &mut self {
            Self::RelationData {
                causal_observation_groups,
                ..
            }
            | Self::MixedRevision {
                causal_observation_groups,
                ..
            } => {
                *causal_observation_groups = groups;
            }
            _ => debug_assert!(groups.is_empty()),
        }
        self
    }

    #[must_use]
    pub fn causal_observations(&self) -> &[DurableCausalObservationCoordinate] {
        match self {
            Self::RelationData {
                causal_observations,
                ..
            }
            | Self::MixedRevision {
                causal_observations,
                ..
            } => causal_observations,
            _ => &[],
        }
    }

    #[must_use]
    pub fn causal_observation_groups(&self) -> &[DurableCausalObservationGroup] {
        match self {
            Self::RelationData {
                causal_observation_groups,
                ..
            }
            | Self::MixedRevision {
                causal_observation_groups,
                ..
            } => causal_observation_groups,
            _ => &[],
        }
    }

    #[must_use]
    pub fn with_relational_causal_observations(
        mut self,
        observations: impl IntoIterator<Item = DurableRelationalCausalObservation>,
    ) -> Self {
        let mut observations = observations.into_iter().collect::<Vec<_>>();
        observations.sort_by_key(|observation| observation.observation_id);
        observations.dedup_by(|right, left| {
            if left.observation_id == right.observation_id {
                debug_assert_eq!(left, right);
                true
            } else {
                false
            }
        });
        match &mut self {
            Self::RelationData {
                relational_causal_observations,
                ..
            }
            | Self::MixedRevision {
                relational_causal_observations,
                ..
            } => {
                *relational_causal_observations = observations;
            }
            _ => debug_assert!(observations.is_empty()),
        }
        self
    }

    #[must_use]
    pub fn relational_causal_observations(&self) -> &[DurableRelationalCausalObservation] {
        match self {
            Self::RelationData {
                relational_causal_observations,
                ..
            }
            | Self::MixedRevision {
                relational_causal_observations,
                ..
            } => relational_causal_observations,
            _ => &[],
        }
    }

    #[must_use]
    pub const fn effect_kind(&self) -> DurableEffectKind {
        match self {
            Self::RelationData { .. } => DurableEffectKind::RelationData,
            Self::RelationRewrite { .. } => DurableEffectKind::RelationRewrite,
            Self::RelationResolution { .. } => DurableEffectKind::RelationResolution,
            Self::MixedRevision { .. } => DurableEffectKind::MixedRevision,
            Self::FullRevision { .. } => DurableEffectKind::FullRevision,
            Self::SchemaMigration { .. } => DurableEffectKind::SchemaMigration,
        }
    }

    pub fn relation_data(
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        mut relation_mutations: Vec<DurableRelationMutation>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        relation_mutations.sort_by_key(|mutation| mutation.relation);
        if relation_mutations
            .windows(2)
            .any(|pair| pair[0].relation == pair[1].relation)
        {
            return Err(CodecError::CollectionTooLarge);
        }
        let semantic_modules = registry
            .builtin_modules_for_context(target.semantic_context())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::RelationData {
            source_revision,
            target_revision: target.id(),
            semantic_revision,
            relation_mutations: relation_mutations.into(),
            client_guard_digest: None,
            retention805: None,
            causal_observations: Vec::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: Vec::new(),
            semantic_modules,
        })
    }

    pub fn relation_data_residual(
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        client_semantic_revision: SemanticRevision,
        mut client_mutations: Vec<DurableRelationMutation>,
        mut realized_mutations: Vec<DurableRelationMutation>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        client_mutations.sort_by_key(|mutation| mutation.relation);
        realized_mutations.sort_by_key(|mutation| mutation.relation);
        if client_mutations
            .windows(2)
            .any(|pair| pair[0].relation == pair[1].relation)
            || realized_mutations
                .windows(2)
                .any(|pair| pair[0].relation == pair[1].relation)
        {
            return Err(CodecError::CollectionTooLarge);
        }
        let semantic_modules = registry
            .builtin_modules_for_context(target.semantic_context())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::RelationData {
            source_revision,
            target_revision: target.id(),
            semantic_revision: client_semantic_revision,
            relation_mutations: client_mutations.into(),
            client_guard_digest: None,
            retention805: None,
            causal_observations: Vec::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: Vec::new(),
            semantic_modules,
        })
    }

    pub fn relation_rewrites(
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        mut relation_mutations: Vec<DurableRelationMutation>,
        mut rewrite_intents: Vec<DurableRelationRewriteIntent>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        relation_mutations.sort_by_key(|mutation| mutation.relation);
        rewrite_intents.sort_by_key(|intent| intent.relation);
        if relation_mutations
            .windows(2)
            .any(|pair| pair[0].relation == pair[1].relation)
            || rewrite_intents
                .windows(2)
                .any(|pair| pair[0].relation == pair[1].relation)
            || relation_mutations.len() != rewrite_intents.len()
            || relation_mutations
                .iter()
                .zip(&rewrite_intents)
                .any(|(mutation, intent)| mutation.relation != intent.relation)
        {
            return Err(CodecError::CollectionTooLarge);
        }
        let semantic_modules = registry
            .builtin_modules_for_context(target.semantic_context())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::RelationRewrite {
            source_revision,
            target_revision: target.id(),
            semantic_revision,
            relation_mutations: relation_mutations.into(),
            rewrite_intents,
            semantic_modules,
        })
    }

    pub fn relation_resolution(
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        mut resolution: DurableRelationResolution,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        resolution
            .relation_mutations
            .sort_by_key(|mutation| mutation.relation);
        resolution
            .rewrite_intents
            .sort_by_key(|intent| intent.relation);
        resolution.causal_parents.sort();
        if resolution
            .relation_mutations
            .windows(2)
            .any(|pair| pair[0].relation == pair[1].relation)
            || resolution
                .rewrite_intents
                .windows(2)
                .any(|pair| pair[0].relation == pair[1].relation)
            || resolution.relation_mutations.len() != resolution.rewrite_intents.len()
            || resolution
                .relation_mutations
                .iter()
                .zip(&resolution.rewrite_intents)
                .any(|(mutation, intent)| mutation.relation != intent.relation)
            || resolution.causal_parents.len() < 2
            || resolution
                .causal_parents
                .windows(2)
                .any(|pair| pair[0] == pair[1])
            || resolution
                .causal_parents
                .binary_search(&source_revision)
                .is_err()
        {
            return Err(CodecError::CollectionTooLarge);
        }
        let semantic_modules = registry
            .builtin_modules_for_context(target.semantic_context())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::RelationResolution {
            source_revision,
            target_revision: target.id(),
            semantic_revision,
            relation_mutations: resolution.relation_mutations.into(),
            rewrite_intents: resolution.rewrite_intents,
            causal_parents: resolution.causal_parents,
            semantic_modules,
        })
    }

    pub fn mixed_revision(
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        mut relation_mutations: Vec<DurableRelationMutation>,
        model_delta: DurableModelDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        relation_mutations.sort_by_key(|mutation| mutation.relation);
        if relation_mutations
            .windows(2)
            .any(|pair| pair[0].relation == pair[1].relation)
        {
            return Err(CodecError::CollectionTooLarge);
        }
        let semantic_modules = registry
            .builtin_modules_for_context(target.semantic_context())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::MixedRevision {
            source_revision,
            target_revision: target.id(),
            semantic_revision,
            relation_mutations: relation_mutations.into(),
            model_delta,
            client_guard_digest: None,
            causal_observations: Vec::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: Vec::new(),
            semantic_modules,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn mixed_revision_residual(
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        client_semantic_revision: SemanticRevision,
        mut client_relation_mutations: Vec<DurableRelationMutation>,
        client_model_delta: DurableModelDelta,
        mut realized_relation_mutations: Vec<DurableRelationMutation>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        client_relation_mutations.sort_by_key(|mutation| mutation.relation);
        realized_relation_mutations.sort_by_key(|mutation| mutation.relation);
        if client_relation_mutations
            .windows(2)
            .any(|pair| pair[0].relation == pair[1].relation)
            || realized_relation_mutations
                .windows(2)
                .any(|pair| pair[0].relation == pair[1].relation)
        {
            return Err(CodecError::CollectionTooLarge);
        }
        let semantic_modules = registry
            .builtin_modules_for_context(target.semantic_context())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::MixedRevision {
            source_revision,
            target_revision: target.id(),
            semantic_revision: client_semantic_revision,
            relation_mutations: client_relation_mutations.into(),
            model_delta: client_model_delta,
            client_guard_digest: None,
            causal_observations: Vec::new(),
            causal_observation_groups: Vec::new(),
            relational_causal_observations: Vec::new(),
            semantic_modules,
        })
    }

    pub fn revision(
        target: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        let semantic_modules = registry
            .builtin_modules_for_context(target.semantic_context())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::FullRevision {
            target_revision: target.id(),
            encoded_target_revision: checkpoint::encode_revision(target)?,
            materializations: None,
            semantic_modules,
        })
    }

    pub fn revision_and_materializations(
        target: &kernel_revision::Revision,
        materializations: &[DurableMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        let mut materializations = materializations.to_vec();
        materializations.sort_by_key(|spec| spec.id);
        if materializations
            .windows(2)
            .any(|pair| pair[0].id == pair[1].id)
        {
            return Err(CodecError::CollectionTooLarge);
        }
        let semantic_modules = registry
            .builtin_modules_for_context(target.semantic_context())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::FullRevision {
            target_revision: target.id(),
            encoded_target_revision: checkpoint::encode_revision(target)?,
            materializations: Some(materializations),
            semantic_modules,
        })
    }

    pub fn schema_migration(
        source_revision: RevisionId,
        target_revision: RevisionId,
        program: kernel_transport::SchemaMigrationProgram,
        migration_complement: DurableMigrationComplement,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        migration_complement
            .validate()
            .map_err(|_| CodecError::CollectionTooLarge)?;
        if migration_complement.target_schema != program.target().schema.revision {
            return Err(CodecError::CollectionTooLarge);
        }
        let semantic_modules = registry
            .builtin_modules_for_context(program.target())
            .map_err(|_| CodecError::SemanticModuleUnavailable)?;
        Ok(Self::SchemaMigration {
            source_revision,
            target_revision,
            program,
            migration_complement,
            semantic_modules: Arc::new(semantic_modules),
        })
    }

    #[must_use]
    pub const fn target_revision(&self) -> RevisionId {
        match self {
            Self::RelationData {
                target_revision, ..
            }
            | Self::RelationRewrite {
                target_revision, ..
            }
            | Self::RelationResolution {
                target_revision, ..
            }
            | Self::MixedRevision {
                target_revision, ..
            }
            | Self::FullRevision {
                target_revision, ..
            }
            | Self::SchemaMigration {
                target_revision, ..
            } => *target_revision,
        }
    }

    #[must_use]
    pub const fn is_exact(&self) -> bool {
        matches!(
            self,
            Self::RelationData { .. }
                | Self::RelationRewrite { .. }
                | Self::RelationResolution { .. }
                | Self::MixedRevision { .. }
                | Self::FullRevision { .. }
                | Self::SchemaMigration { .. }
        )
    }

    #[must_use]
    pub const fn source_revision(&self) -> Option<RevisionId> {
        match self {
            Self::RelationData {
                source_revision, ..
            }
            | Self::RelationRewrite {
                source_revision, ..
            }
            | Self::RelationResolution {
                source_revision, ..
            }
            | Self::SchemaMigration {
                source_revision, ..
            }
            | Self::MixedRevision {
                source_revision, ..
            } => Some(*source_revision),
            Self::FullRevision { .. } => None,
        }
    }
}

#[cfg(test)]
#[test]
fn cont1050_unguarded_plan_retry_identity_is_exact_and_bounded() {
    let source = RevisionId::new(4);
    let current = native_unguarded_plan_guard1050(source);
    let earlier = native_unguarded_plan_guard1050(RevisionId::new(3));
    let future = native_unguarded_plan_guard1050(RevisionId::new(5));
    assert_ne!(current, earlier);
    assert!(is_native_unguarded_plan_guard1050(current, source));
    assert!(is_native_unguarded_plan_guard1050(earlier, source));
    assert!(!is_native_unguarded_plan_guard1050(future, source));
    let mut forged = current;
    forged.0[31] ^= 1;
    assert!(!is_native_unguarded_plan_guard1050(forged, source));
    assert!(!is_native_unguarded_plan_guard1050(
        ClientIntentGuardDigest::canonical(b"unrelated"),
        source
    ));
}

#[cfg(test)]
mod cont1056_sparse_model_roundtrip_tests {
    use super::*;

    fn next(seed: &mut u64, bound: u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed % bound
    }

    fn entities(seed: &mut u64) -> Vec<EntityId> {
        (0..next(seed, 5))
            .map(|_| EntityId::new(next(seed, 5) as u128))
            .collect()
    }

    fn patch(seed: &mut u64) -> DurableModelDelta {
        let carriers = (0..next(seed, 4))
            .map(|_| DurableCarrierPatch {
                carrier: SemanticId::new(next(seed, 3) as u128),
                target_present: next(seed, 2) == 1,
                inserted: (entities(seed)).into(),
                removed: (entities(seed)).into(),
            })
            .collect();
        let fields = (0..next(seed, 5))
            .map(|_| DurableFieldPatch {
                field: SemanticId::new(next(seed, 3) as u128),
                owner: EntityId::new(next(seed, 5) as u128),
                value: (next(seed, 2) == 1).then(|| Value::I64(next(seed, 3) as i64)),
            })
            .collect();
        let lifecycle_keeps_alive = (0..next(seed, 4))
            .map(|_| DurableKeepsAlivePatch {
                parent: EntityId::new(next(seed, 5) as u128),
                target_present: next(seed, 2) == 1,
                inserted: entities(seed),
                removed: entities(seed),
            })
            .collect();
        DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
            carriers,
            fields,
            lifecycle_keeps_alive,
            lifecycle_entities_inserted: (entities(seed)).into(),
            lifecycle_entities_removed: (entities(seed)).into(),
            lifecycle_roots_inserted: (entities(seed)).into(),
            lifecycle_roots_removed: (entities(seed)).into(),
        })
    }

    #[test]
    fn cont1068_shared_lifecycle_matches_independent_set_oracle() {
        use std::collections::BTreeSet;
        let mut rng = 0xa31f_410a_15de_9911;
        let mut shared_cases = 0;
        for i in 0..4096 {
            let mut source = DatabaseState::default();
            let initial = entities(&mut rng);
            source.lifecycle.entities.extend(initial.iter().copied());
            if i % 3 == 0 {
                source.lifecycle.roots.extend(entities(&mut rng));
            } else {
                source.lifecycle.roots.extend(initial.iter().copied());
            }
            let original = source.clone();
            let mut d = patch(&mut rng);
            if i % 2 == 0 {
                d.lifecycle_roots_inserted = d.lifecycle_entities_inserted.clone();
                d.lifecycle_roots_removed = d.lifecycle_entities_removed.clone();
            }
            let mut expected_entities: BTreeSet<_> =
                source.lifecycle.entities.iter().copied().collect();
            let mut expected_roots: BTreeSet<_> = source.lifecycle.roots.iter().copied().collect();
            for e in &d.lifecycle_entities_removed {
                expected_entities.remove(e);
            }
            expected_entities.extend(d.lifecycle_entities_inserted.iter().copied());
            for e in &d.lifecycle_roots_removed {
                expected_roots.remove(e);
            }
            expected_roots.extend(d.lifecycle_roots_inserted.iter().copied());
            let should_share = source.lifecycle.entities == source.lifecycle.roots
                && d.lifecycle_entities_inserted == d.lifecycle_roots_inserted
                && d.lifecycle_entities_removed == d.lifecycle_roots_removed
                && (!d.lifecycle_entities_inserted.is_empty()
                    || !d.lifecycle_entities_removed.is_empty());
            d.apply_to(&mut source);
            assert!(
                source
                    .lifecycle
                    .entities
                    .iter()
                    .copied()
                    .eq(expected_entities)
            );
            assert!(source.lifecycle.roots.iter().copied().eq(expected_roots));
            if should_share {
                assert!(
                    source
                        .lifecycle
                        .entities
                        .shares_root_with(&source.lifecycle.roots)
                );
                shared_cases += 1;
            }
            assert!(
                original
                    .lifecycle
                    .entities
                    .iter()
                    .copied()
                    .eq(initial.iter().copied().collect::<BTreeSet<_>>())
            );
        }
        assert!(shared_cases > 500);
    }

    #[test]
    fn cont1068_shared_carrier_matches_independent_set_oracle() {
        use std::collections::{BTreeMap, BTreeSet};
        let mut rng = 0xe673_1734_b192_aa89;
        let (kind, other) = (SemanticId::new(106801), SemanticId::new(106802));
        let mut shared = 0;
        for i in 0..4096 {
            let mut source = DatabaseState::default();
            source.lifecycle.entities.extend(entities(&mut rng));
            source.lifecycle.roots = source.lifecycle.entities.clone();
            if i % 3 != 0 {
                source
                    .model
                    .carriers
                    .insert(kind, source.lifecycle.entities.clone());
            }
            source
                .model
                .carriers
                .insert(other, entities(&mut rng).into_iter().collect());
            let old = source.clone();
            let mut d = patch(&mut rng);
            d.carriers.clear();
            let members = (
                d.lifecycle_entities_inserted.clone(),
                d.lifecycle_entities_removed.clone(),
            );
            d.carriers.push(DurableCarrierPatch {
                carrier: kind,
                target_present: true,
                inserted: (members.0).into(),
                removed: (members.1).into(),
            });
            if i % 3 == 0 {
                d.carriers.push(DurableCarrierPatch {
                    carrier: kind,
                    target_present: false,
                    inserted: (Vec::new()).into(),
                    removed: (Vec::new()).into(),
                });
            }
            if i % 5 == 0 {
                d.carriers.push(DurableCarrierPatch {
                    carrier: kind,
                    target_present: true,
                    inserted: (entities(&mut rng)).into(),
                    removed: (entities(&mut rng)).into(),
                });
            }
            if i % 7 == 0 {
                let members = (
                    d.lifecycle_entities_inserted.clone(),
                    d.lifecycle_entities_removed.clone(),
                );
                d.carriers.push(DurableCarrierPatch {
                    carrier: other,
                    target_present: true,
                    inserted: (members.0).into(),
                    removed: (members.1).into(),
                });
            }
            let mut expected: BTreeMap<_, BTreeSet<_>> = old
                .model
                .carriers
                .iter()
                .map(|(&k, v)| (k, v.iter().copied().collect()))
                .collect();
            for p in &d.carriers {
                if p.target_present {
                    let set = expected.entry(p.carrier).or_default();
                    for id in &p.removed {
                        set.remove(id);
                    }
                    set.extend(p.inserted.iter().copied());
                } else {
                    expected.remove(&p.carrier);
                }
            }
            d.apply_to(&mut source);
            assert_eq!(source.model.carriers.len(), expected.len());
            for (&k, values) in &source.model.carriers {
                assert!(values.iter().copied().eq(expected[&k].iter().copied()));
            }
            if i % 3 != 0 && i % 5 != 0 {
                assert!(source.model.carriers[&kind].shares_root_with(&source.lifecycle.entities));
                shared += 1;
            }
            assert!(
                old.model
                    .carriers
                    .get(&kind)
                    .is_none_or(|v| v.shares_root_with(&old.lifecycle.entities))
            );
        }
        assert!(shared > 1000);
    }

    #[test]
    fn cont1068_shared_membership_certificate_rejects_forged_pairs() {
        use std::collections::BTreeSet;
        let kind = SemanticId::new(106803);
        let set = |mask: usize| {
            (0..4)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| EntityId::new(i as u128 + 1))
                .collect::<BTreeSet<_>>()
        };
        for before in 0..16 {
            let mut source = DatabaseState::default();
            source.lifecycle.entities.extend(set(before));
            source.lifecycle.roots = source.lifecycle.entities.clone();
            source
                .model
                .carriers
                .insert(kind, source.lifecycle.entities.clone());
            for after in 0..16 {
                let old = set(before);
                let new = set(after);
                let inserted: Vec<_> = new.difference(&old).copied().collect();
                let removed: Vec<_> = old.difference(&new).copied().collect();
                let mut forward = DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
                    lifecycle_entities_inserted: (inserted.clone()).into(),
                    lifecycle_entities_removed: (removed.clone()).into(),
                    lifecycle_roots_inserted: (inserted.clone()).into(),
                    lifecycle_roots_removed: (removed.clone()).into(),
                    ..Default::default()
                });
                if before != after {
                    forward.carriers.push(DurableCarrierPatch {
                        carrier: kind,
                        target_present: true,
                        inserted: inserted.into(),
                        removed: removed.into(),
                    });
                }
                let inverse = forward.complement_from_source(&source);
                assert!(forward.certifies_canonical_pair1063(&inverse, source.non_relation_view()));
                let mut target = source.clone();
                forward.apply_to(&mut target);
                assert!(
                    target
                        .lifecycle
                        .entities
                        .iter()
                        .copied()
                        .eq(new.iter().copied())
                );
                assert_eq!(DurableModelDelta::between(&source, &target), forward);
                let mut forged = inverse.clone();
                forged.lifecycle_roots_inserted.push(EntityId::new(99));
                assert!(!forward.certifies_canonical_pair1063(&forged, source.non_relation_view()));
                let mut forged = forward.clone();
                forged.lifecycle_entities_inserted.push(EntityId::new(99));
                forged.lifecycle_entities_inserted.push(EntityId::new(99));
                forged.lifecycle_roots_inserted = forged.lifecycle_entities_inserted.clone();
                let forged_inverse = forged.complement_from_source(&source);
                assert!(
                    !forged
                        .certifies_canonical_pair1063(&forged_inverse, source.non_relation_view())
                );
                if before != after {
                    let mut forged = forward.clone();
                    forged.carriers[0].target_present = false;
                    // A deletion may be valid only if it enumerates the complete source.
                    let expected = after == 0;
                    let forged_inverse = forged.complement_from_source(&source);
                    assert_eq!(
                        forged.certifies_canonical_pair1063(
                            &forged_inverse,
                            source.non_relation_view()
                        ),
                        expected
                    );
                }
            }
        }
    }

    #[test]
    fn cont1063_canonical_pair_matches_materialized_delta_oracle() {
        let mut seed = 0x91d1_490b_47ef_03a9;
        let mut accepted = 0;
        let mut rejected = 0;
        for i in 0..8192 {
            let mut source = DatabaseState::default();
            patch(&mut seed).apply_to(&mut source);
            let mut target = source.clone();
            patch(&mut seed).apply_to(&mut target);
            let mut forward = DurableModelDelta::between(&source, &target);
            let mut inverse = forward.complement_from_source(&source);
            match i % 8 {
                0 => forward = patch(&mut seed),
                1 => inverse = patch(&mut seed),
                2 => forward.fields.reverse(),
                3 => {
                    if let Some(p) = forward.carriers.first().cloned() {
                        forward.carriers.push(p);
                    }
                }
                4 => {
                    if let Some(p) = forward.lifecycle_keeps_alive.first_mut() {
                        p.target_present = !p.target_present;
                    }
                }
                5 => {
                    forward.lifecycle_entities_inserted.push(EntityId::new(0));
                }
                _ => {}
            }
            let mut actual = source.clone();
            forward.apply_to(&mut actual);
            let expected = DurableModelDelta::between(&source, &actual) == forward
                && forward.complement_from_source(&source) == inverse;
            let result = forward.certifies_canonical_pair1063(&inverse, source.non_relation_view());
            assert_eq!(result, expected, "case {i}");
            if result {
                accepted += 1;
                inverse.apply_to(&mut actual);
                assert_eq!(actual, source);
            } else {
                rejected += 1;
            }
        }
        assert!(accepted > 1000 && rejected > 1000);
    }

    #[test]
    fn cont1056_sparse_roundtrip_matches_independent_full_model_oracle() {
        let mut seed = 0x71d1_490b_47ef_03a9;
        let mut scratch = HistoricalModelRoundtripScratch1056::default();
        let mut live_scratch =
            HistoricalModelRoundtripScratch1056::new_in(cfmd_allocator::MetadataAllocation);
        let mut accepted = 0usize;
        let mut rejected = 0usize;
        for i in 0..8192 {
            let mut after = DatabaseState::default();
            patch(&mut seed).apply_to(&mut after);
            let mut before = after.clone();
            patch(&mut seed).apply_to(&mut before);
            let reverse = if i % 3 == 0 {
                patch(&mut seed)
            } else {
                DurableModelDelta::between(&after, &before)
            };
            let forward = if i % 3 == 1 {
                DurableModelDelta::between(&before, &after)
            } else {
                patch(&mut seed)
            };
            let result = forward.certifies_reverse_roundtrip1056(
                &reverse,
                after.non_relation_view(),
                &mut scratch,
            );
            let mut oracle = after.clone();
            reverse.apply_to(&mut oracle);
            forward.apply_to(&mut oracle);
            assert_eq!(result, oracle == after, "case {i}");
            let result = reverse.certifies_reverse_roundtrip1056(
                &forward,
                after.non_relation_view(),
                &mut live_scratch,
            );
            let mut oracle = after.clone();
            forward.apply_to(&mut oracle);
            reverse.apply_to(&mut oracle);
            assert_eq!(result, oracle == after, "opposite orientation {i}");
            let result = forward.certifies_reverse_roundtrip1056(
                &reverse,
                after.non_relation_view(),
                &mut scratch,
            );
            accepted += usize::from(result);
            rejected += usize::from(!result);
        }
        assert!(accepted > 2000 && rejected > 4000);
    }

    #[test]
    fn cont1056_sparse_roundtrip_rejects_unlisted_members_lost_by_reset() {
        let kind = SemanticId::new(7);
        let a = EntityId::new(1);
        let b = EntityId::new(2);
        let mut after = DatabaseState::default();
        after.model.carriers.entry(kind).or_default().extend([a, b]);
        let reverse = DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
            carriers: vec![DurableCarrierPatch {
                carrier: kind,
                target_present: false,
                inserted: (vec![]).into(),
                removed: (vec![]).into(),
            }],
            ..Default::default()
        });
        let mut forward = DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
            carriers: vec![DurableCarrierPatch {
                carrier: kind,
                target_present: true,
                inserted: (vec![a]).into(),
                removed: (vec![]).into(),
            }],
            ..Default::default()
        });
        let mut scratch = HistoricalModelRoundtripScratch1056::default();
        assert!(!forward.certifies_reverse_roundtrip1056(
            &reverse,
            after.non_relation_view(),
            &mut scratch
        ));
        forward.carriers[0].inserted.push(b);
        assert!(forward.certifies_reverse_roundtrip1056(
            &reverse,
            after.non_relation_view(),
            &mut scratch
        ));
        forward.carriers[0].target_present = false;
        assert!(!forward.certifies_reverse_roundtrip1056(
            &reverse,
            after.non_relation_view(),
            &mut scratch
        ));
    }
}

#[cfg(test)]
#[test]
fn cont1069_borrowed_causal_projection_matches_owned_oracle() {
    let semantic = SemanticRevision::new(
        kernel_types::SchemaRevisionId::new(1),
        kernel_types::SemanticEnvId::new(2),
    );
    let carrier = kernel_semantics::CarrierCommitEffect::new(
        RevisionId::new(1),
        RevisionId::new(2),
        Vec::new(),
    );
    let mutations = vec![DurableRelationMutation {
        relation: SemanticId::new(3),
        inserted: vec![vec![Value::I64(5)]],
        removed: Vec::new(),
        object_field_writes: Vec::new(),
        authorization: DurableRelationAuthorization::default(),
    }];
    let mut variants = vec![
        DurableRevisionChange::FullRevision,
        DurableRevisionChange::FullRevisionAndMaterializations,
        DurableRevisionChange::SchemaMigration,
    ];
    for use_carrier in [false, true] {
        for nonempty in [false, true] {
            let carrier_effect = use_carrier.then(|| carrier.clone());
            let relation_mutations = if nonempty {
                mutations.clone()
            } else {
                Vec::new()
            };
            variants.push(DurableRevisionChange::RelationData {
                semantic_revision: semantic,
                relation_mutations: relation_mutations.clone(),
                carrier_effect: carrier_effect.clone(),
            });
            for complement in [None, Some(Box::new(DurableModelDelta::default()))] {
                variants.push(DurableRevisionChange::MixedRevision {
                    semantic_revision: semantic,
                    relation_mutations: relation_mutations.clone(),
                    model_delta: DurableModelDelta::default(),
                    model_complement: complement,
                    carrier_effect: carrier_effect.clone(),
                });
            }
        }
    }
    for left in &variants {
        for right in &variants {
            assert_eq!(
                left.matches_causal_projection1069(right),
                left.canonical_causal_projection() == *right
            );
        }
    }
}
