#[cfg(test)]
mod pass643_create_ref_proof;

use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use kernel_identity::DenseEntityIds;
use kernel_lifecycle::DenseLifecycleProjection;
use kernel_model::{DatabaseState, LiveRefSensitivityIndex, ModelError};
use kernel_schema::{RelationSemantics, SemanticContext};
use kernel_semantics::{
    CarrierCommitEffect, CarrierMutation, SchemaAuthority, SchemaAuthorityError, SchemaBinding,
    SchemaProjection, SemanticError, SemanticRegistry, SourceOccurrenceHandle,
};
use kernel_types::{RevisionId, SemanticRevision};
use kernel_validation::{
    DenseTypeExtents, ModelRuleWitnessState, RelationMutationFootprint, RelationRuleSource,
    RuleEvaluationError, ValidationError, validate_appended_object_fields_with_extents,
    validate_certified_source_bound_field_transition,
    validate_certified_source_bound_fields_with_relation_rules,
    validate_model_rule_witnesses_for_relation_mutations,
    validate_relation_delta_insertions_rowless_with_extents,
    validate_relation_delta_insertions_with_extents,
    validate_relations_structural_with_extents_selective,
    validate_relations_with_extents_selective, validate_state_with_extents_projected,
    validate_state_with_extents_projected_mixed_fields,
};

#[derive(Debug, Clone)]
struct RelationOnlyProvenance {
    identity: Arc<()>,
    source_identity: Option<Arc<()>>,
    touched_relations: Arc<BTreeSet<kernel_types::SemanticId>>,
}

impl RelationOnlyProvenance {
    fn root() -> Self {
        Self {
            identity: Arc::new(()),
            source_identity: None,
            touched_relations: Arc::new(BTreeSet::new()),
        }
    }

    fn derived(source: &Self, touched_relations: BTreeSet<kernel_types::SemanticId>) -> Self {
        Self {
            identity: Arc::new(()),
            source_identity: Some(Arc::clone(&source.identity)),
            touched_relations: Arc::new(touched_relations),
        }
    }

    fn certifies_from(
        &self,
        source: &Self,
        touched_relations: &BTreeSet<kernel_types::SemanticId>,
    ) -> bool {
        self.source_identity.as_ref().is_some_and(|identity| {
            Arc::ptr_eq(identity, &source.identity)
                && self.touched_relations.as_ref() == touched_relations
        })
    }
}

// Provenance is non-semantic runtime evidence. Two Revisions compare by their
// logical contents, not by which certified construction path produced them.
impl PartialEq for RelationOnlyProvenance {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for RelationOnlyProvenance {}

#[derive(Debug, Clone)]
struct ExactObjectDeleteProvenance {
    source_identity: Arc<()>,
    touched_relations: Arc<BTreeSet<kernel_types::SemanticId>>,
}

impl ExactObjectDeleteProvenance {
    fn derived(
        source: &RelationOnlyProvenance,
        touched_relations: BTreeSet<kernel_types::SemanticId>,
    ) -> Self {
        Self {
            source_identity: Arc::clone(&source.identity),
            touched_relations: Arc::new(touched_relations),
        }
    }

    fn certifies_from(
        &self,
        source: &RelationOnlyProvenance,
        touched_relations: &BTreeSet<kernel_types::SemanticId>,
    ) -> bool {
        Arc::ptr_eq(&self.source_identity, &source.identity)
            && self.touched_relations.as_ref() == touched_relations
    }
}

// Provenance is proof metadata, not semantic Revision contents.
impl PartialEq for ExactObjectDeleteProvenance {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for ExactObjectDeleteProvenance {}

/// Ephemeral proof that one mixed object transition was planned from an exact
/// source Revision and these exact changed relation coordinates.
///
/// Unlike Revision provenance this artifact is not retained by snapshots.  It
/// exists only across the plan -> publication boundary, so a publisher can
/// consume the already-certified relation effects without replaying whole
/// source relation endpoints.
#[derive(Debug, Clone)]
pub struct CertifiedMixedTransitionProof {
    carrier_effect: CarrierCommitEffect,
    source_advances: BTreeMap<kernel_types::SemanticId, kernel_query::RelationBaseDeltaAdvance>,
}

impl CertifiedMixedTransitionProof {
    #[must_use]
    pub fn with_source_advances(
        mut self,
        advances: BTreeMap<kernel_types::SemanticId, kernel_query::RelationBaseDeltaAdvance>,
    ) -> Self {
        self.source_advances = advances;
        self
    }

    #[must_use]
    pub fn source_advances(
        &self,
    ) -> &BTreeMap<kernel_types::SemanticId, kernel_query::RelationBaseDeltaAdvance> {
        &self.source_advances
    }

    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.carrier_effect.source_revision()
    }

    #[must_use]
    pub const fn target_revision(&self) -> RevisionId {
        self.carrier_effect.target_revision()
    }

    #[must_use]
    pub const fn carrier_effect(&self) -> &CarrierCommitEffect {
        &self.carrier_effect
    }

    /// Certify a validated object successor whose complete relation change is
    /// an exact append-only extension of the immutable source rows. The kernel
    /// verifies the shared physical-independent Carrier root, its exact suffix,
    /// every untouched relation root, and the source-bound Carrier event stream.
    /// This certificate is transient; it is never a second persistent owner.
    /// Unsupported/non-append transitions deliberately return `None` so the
    /// generic runtime replays the claimed delta against the source instead.
    #[must_use]
    pub fn from_validated_append_only_object_successor(
        source: &Revision,
        target: &Revision,
        deltas: &BTreeMap<kernel_types::SemanticId, kernel_query::RelationDelta>,
        carrier_effect: CarrierCommitEffect,
    ) -> Option<Self> {
        if source.id == target.id
            || source.schema_binding != target.schema_binding
            || deltas.is_empty()
            || source.state.model.relations.len() != target.state.model.relations.len()
        {
            return None;
        }
        // Bind each claimed event to the actual immutable Carrier occurrence
        // stored at the corresponding target suffix position, not merely to
        // equal row values.  This rules out forged/misordered occurrence IDs.
        let mut creates =
            BTreeMap::<kernel_types::SemanticId, Vec<&Arc<kernel_model::Carrier>>>::new();
        for mutation in carrier_effect.mutations() {
            let CarrierMutation::Create { new } = mutation else {
                return None;
            };
            let kernel_model::CarrierOwner::Relation(relation) = new.owner() else {
                return None;
            };
            creates.entry(relation).or_default().push(new);
        }
        for (&relation, delta) in deltas {
            let previous = source.state.model.relations.get_shared(&relation)?;
            let next = target.state.model.relations.get_shared(&relation)?;
            let events = creates.get(&relation)?;
            if events.len() != delta.inserted.len() {
                return None;
            }
            for (offset, event) in events.iter().enumerate() {
                if !Arc::ptr_eq(next.carrier_at(previous.len() + offset)?, event) {
                    return None;
                }
            }
        }
        let proof = Self {
            carrier_effect,
            source_advances: BTreeMap::new(),
        };
        if !proof.certifies_relation_deltas(source.id, target.id, deltas) {
            return None;
        }
        for (&relation, next) in &target.state.model.relations {
            let previous = source.state.model.relations.get_shared(&relation)?;
            if let Some(delta) = deltas.get(&relation) {
                if !delta.removed.is_empty() || delta.inserted.is_empty() {
                    return None;
                }
                // Pointer-equal source base + identical tombstone root + exact
                // persistent tail prefix proves the *whole* successor sequence
                // without a row-by-row reconstruction of the previous N rows.
                if !next.certifies_appended_rows_from(previous, &delta.inserted) {
                    return None;
                }
            } else if !next.shares_storage_with(previous) {
                return None;
            }
        }
        Some(proof)
    }

    /// Certifies an existing-object scalar mixed UPDATE using the exact
    /// Carrier roots and source-bound B1 receipts already produced upstream.
    /// The source and target row occurrences are checked by immutable Arc
    /// identity, not by re-materializing the relation.
    #[must_use]
    pub fn from_validated_scalar_mixed_successor(
        source: &Revision,
        target: &Revision,
        deltas: &BTreeMap<kernel_types::SemanticId, kernel_query::RelationDelta>,
        carrier_effect: CarrierCommitEffect,
        witnesses: &BTreeMap<kernel_types::SemanticId, &kernel_query::RelationBaseWitness>,
        advances: &BTreeMap<kernel_types::SemanticId, kernel_query::RelationBaseDeltaAdvance>,
    ) -> Option<Self> {
        if deltas.is_empty() || deltas.len() != advances.len() {
            return None;
        }
        let proof = Self {
            carrier_effect,
            source_advances: advances.clone(),
        };
        if !proof.certifies_relation_deltas(source.id, target.id, deltas) {
            return None;
        }
        for (&relation, delta) in deltas {
            let witness = witnesses.get(&relation).copied()?;
            let advance = advances.get(&relation)?;
            if !advance.certifies_transition(witness, target.id, delta) {
                return None;
            }
        }
        for mutation in proof.carrier_effect.mutations() {
            let (old, new) = match mutation {
                CarrierMutation::Create { new } => (None, Some(new)),
                CarrierMutation::Delete { old, .. } => (Some(old), None),
                CarrierMutation::Update { old, new, .. } => (Some(old), Some(new)),
            };
            for (carrier, from_source) in old
                .into_iter()
                .map(|carrier| (carrier, true))
                .chain(new.into_iter().map(|carrier| (carrier, false)))
            {
                let kernel_model::CarrierOwner::Relation(relation) = carrier.owner() else {
                    return None;
                };
                let witness = if from_source {
                    witnesses.get(&relation).copied()?
                } else {
                    advances.get(&relation)?.successor()
                };
                let position = witness.logical_position_of_handle(carrier.occurrence())?;
                let rows = if from_source {
                    source.state.model.relations.get_shared(&relation)?
                } else {
                    target.state.model.relations.get_shared(&relation)?
                };
                if !Arc::ptr_eq(rows.carrier_at(position)?, carrier) {
                    return None;
                }
            }
        }
        Some(proof)
    }

    #[must_use]
    pub fn relation_occurrence_handles(
        &self,
        relation: kernel_types::SemanticId,
    ) -> (
        Vec<kernel_types::StableRowHandle>,
        Vec<kernel_types::StableRowHandle>,
    ) {
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        for mutation in self.carrier_effect.mutations() {
            match mutation {
                CarrierMutation::Create { new }
                    if new.owner() == kernel_model::CarrierOwner::Relation(relation) =>
                {
                    inserted.push(new.occurrence());
                }
                CarrierMutation::Update { source, new, .. }
                    if source.owner == kernel_model::CarrierOwner::Relation(relation) =>
                {
                    removed.push(source.occurrence);
                    inserted.push(new.occurrence());
                }
                CarrierMutation::Delete { source, .. }
                    if source.owner == kernel_model::CarrierOwner::Relation(relation) =>
                {
                    removed.push(source.occurrence);
                }
                _ => {}
            }
        }
        (removed, inserted)
    }

    #[must_use]
    pub fn certifies_relation_deltas(
        &self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        relation_deltas: &BTreeMap<kernel_types::SemanticId, kernel_query::RelationDelta>,
    ) -> bool {
        if self.source_revision() != source_revision || self.target_revision() != target_revision {
            return false;
        }
        let mut derived = BTreeMap::<
            kernel_types::SemanticId,
            (
                Vec<&Vec<kernel_model::Value>>,
                Vec<&Vec<kernel_model::Value>>,
            ),
        >::new();
        for mutation in self.carrier_effect.mutations() {
            match mutation {
                CarrierMutation::Create { new } => {
                    let kernel_model::CarrierOwner::Relation(relation) = new.owner() else {
                        return false;
                    };
                    let Some(row) = new.relation_row() else {
                        return false;
                    };
                    derived.entry(relation).or_default().0.push(row);
                }
                CarrierMutation::Update { source, old, new } => {
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        return false;
                    };
                    if old.owner() != source.owner
                        || new.owner() != source.owner
                        || old.occurrence() != source.occurrence
                    {
                        return false;
                    }
                    let (Some(old_row), Some(new_row)) = (old.relation_row(), new.relation_row())
                    else {
                        return false;
                    };
                    let entry = derived.entry(relation).or_default();
                    entry.1.push(old_row);
                    entry.0.push(new_row);
                }
                CarrierMutation::Delete { source, old } => {
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        return false;
                    };
                    if old.owner() != source.owner || old.occurrence() != source.occurrence {
                        return false;
                    }
                    let Some(row) = old.relation_row() else {
                        return false;
                    };
                    derived.entry(relation).or_default().1.push(row);
                }
            }
        }
        if derived.len() != relation_deltas.len() {
            return false;
        }
        derived.into_iter().all(|(relation, (inserted, removed))| {
            relation_deltas.get(&relation).is_some_and(|delta| {
                delta.inserted.len() == inserted.len()
                    && delta.removed.len() == removed.len()
                    && delta.inserted.iter().zip(inserted).all(|(a, b)| a == b)
                    && delta.removed.iter().zip(removed).all(|(a, b)| a == b)
            })
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevisionError {
    InvalidModel(ModelError),
    InvalidSemantics(SemanticError),
    InvalidTypedModel(ValidationError),
    InvalidRelationOnlyTransition,
}

impl From<ModelError> for RevisionError {
    fn from(value: ModelError) -> Self {
        Self::InvalidModel(value)
    }
}

/// Borrowed semantic/schema issuer contract for rowless durable intents.
/// This intentionally has no `state()` or relation-row accessor.
pub trait RevisionSemanticAuthority {
    fn id(&self) -> RevisionId;
    fn semantic_context(&self) -> &SemanticContext;
    fn schema_binding(&self) -> &SchemaBinding;
}

/// Row-free projection from the same semantic authority as the pinned
/// Physical root. Callers must independently verify the Physical epoch;
/// this trait cannot issue or certify relation rows or historical witnesses.
pub trait RevisionNonRelationAuthority: RevisionSemanticAuthority {
    fn source_non_relation_view(&self) -> kernel_model::ModelNonRelationView<'_>;
    fn clone_source_non_relation_state(&self) -> kernel_model::ModelNonRelationState;
}

/// A projection of an already admitted semantic authority into a row-free
/// candidate. A snapshot issuer MUST bind it to the same Physical epoch before
/// clients use it: this trait alone does not certify relation rows or a commit.
/// Both full and rowless revisions implement the same operation; no fallback
/// or retained base-row catalogue is involved.
pub trait RevisionRowlessProjectionAuthority: RevisionNonRelationAuthority {
    fn clone_source_rowless_projection464(&self) -> RowlessRevisionCandidate;
}

/// Certified semantic authority for a revision identity without claiming that
/// its entire logical `DatabaseState` is materialized in one representation.
///
/// This is the ownership seam used by mixed physical migration views: schema
/// and semantic environment can become authoritative atomically while relation
/// coordinates remain physically split across source and target epochs. A full
/// [`Revision`] remains the stronger certificate that additionally owns and
/// validates a complete materialized state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionSemanticHead {
    id: RevisionId,
    schema_binding: SchemaBinding,
}

impl RevisionSemanticAuthority for RevisionSemanticHead {
    fn id(&self) -> RevisionId {
        self.id
    }

    fn semantic_context(&self) -> &SemanticContext {
        self.schema_binding.context()
    }

    fn schema_binding(&self) -> &SchemaBinding {
        &self.schema_binding
    }
}

impl RevisionRowlessProjectionAuthority for Revision {
    fn clone_source_rowless_projection464(&self) -> RowlessRevisionCandidate {
        self.clone_rowless_candidate_without_rows()
    }
}

impl RevisionNonRelationAuthority for Revision {
    fn source_non_relation_view(&self) -> kernel_model::ModelNonRelationView<'_> {
        self.state.non_relation_view()
    }

    fn clone_source_non_relation_state(&self) -> kernel_model::ModelNonRelationState {
        self.state.clone_non_relation_state()
    }
}

impl RevisionSemanticAuthority for Revision {
    fn id(&self) -> RevisionId {
        self.id
    }

    fn semantic_context(&self) -> &SemanticContext {
        self.schema_binding.context()
    }

    fn schema_binding(&self) -> &SchemaBinding {
        &self.schema_binding
    }
}

impl RevisionSemanticHead {
    pub fn build(
        id: RevisionId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Self, RevisionError> {
        let schema_binding = SchemaAuthority::certify(context, registry)
            .map_err(RevisionError::from_schema_authority_error)?;
        Ok(Self { id, schema_binding })
    }

    #[must_use]
    pub const fn id(&self) -> RevisionId {
        self.id
    }

    #[must_use]
    pub fn semantic_revision(&self) -> SemanticRevision {
        self.schema_binding.semantic_revision()
    }

    #[must_use]
    pub fn semantic_context(&self) -> &SemanticContext {
        self.schema_binding.context()
    }

    #[must_use]
    pub fn schema_binding(&self) -> &SchemaBinding {
        &self.schema_binding
    }
}

/// Dense revision-local validation basis whose value depends only on the
/// entity universe, lifecycle graph and pinned schema -- never on relation
/// tuples. Relation-data-only revisions therefore share this root exactly;
/// full/schema/lifecycle reconstruction builds a new root.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RevisionDenseBasis {
    entities: Arc<DenseEntityIds>,
    lifecycle: DenseLifecycleProjection,
    type_extents: DenseTypeExtents,
}

#[derive(Debug, Clone)]
pub struct Revision {
    id: RevisionId,
    schema_binding: SchemaBinding,
    state: DatabaseState,
    dense_basis: Arc<RevisionDenseBasis>,
    live_ref_sensitivity: LiveRefSensitivityIndex,
    model_rule_witnesses: ModelRuleWitnessState,
    relation_only_provenance: RelationOnlyProvenance,
    exact_object_delete_provenance: Option<ExactObjectDeleteProvenance>,
}

/// Source-validated semantic candidate without any retained base-row owner.
/// A runtime may publish this only after independently admitting its physical
/// root and all durability/causal authority; this type cannot self-certify a root.
#[derive(Debug, Clone)]
pub struct RowlessRevisionCandidate {
    id: RevisionId,
    schema_binding: SchemaBinding,
    non_relation_state: kernel_model::ModelNonRelationState,
    dense_basis: Arc<RevisionDenseBasis>,
    live_ref_sensitivity: LiveRefSensitivityIndex,
    model_rule_witnesses: ModelRuleWitnessState,
    relation_only_provenance: RelationOnlyProvenance,
    exact_object_delete_provenance: Option<ExactObjectDeleteProvenance>,
}

/// Signed B1 edit plus the rank mapping of in-place occurrence replacements.
/// Every replacement is one removal and one insertion in the logical delta,
/// but it must not be treated as a row retirement followed by an append.
pub struct RowlessRelationChange1052<'a> {
    pub relation: kernel_types::SemanticId,
    pub removed_positions: &'a [usize],
    pub inserted: &'a [Vec<kernel_model::Value>],
    pub inserted_handles: &'a [kernel_types::StableRowHandle],
    pub replacements: &'a [(usize, usize)],
    pub footprint: RelationMutationFootprint,
}

/// Operation-local exact changes over a source-issued flat identity frame.
pub struct FlatMembershipBasis1057<A: std::alloc::Allocator> {
    pub ids: Arc<DenseEntityIds>,
    pub extents: DenseTypeExtents,
    entity_changes: Vec<(kernel_types::EntityId, bool), A>,
    membership_changes: Vec<(kernel_types::SemanticId, kernel_types::EntityId), A>,
    pub losses: Vec<kernel_types::EntityId, A>,
    memberships_changed: bool,
}

impl<A: std::alloc::Allocator> FlatMembershipBasis1057<A> {
    #[must_use]
    pub fn memberships_changed(&self) -> bool {
        self.memberships_changed
    }
}

/// Every relation capable of containing an object identity participates in
/// the cascade incidence proof. Recursive type binders cannot synthesize a
/// reference unless some scalar leaf contains one.
pub fn object_incidence_relation_i0004(
    schema: &kernel_schema::Schema,
    relation: &kernel_schema::RelationDef,
) -> bool {
    fn references(ty: &kernel_schema::TypeExpr) -> bool {
        use kernel_schema::{ScalarType, TypeExpr};
        match ty {
            TypeExpr::Scalar(ScalarType::LiveEntityRef(_) | ScalarType::HistoricalEntityId(_)) => {
                true
            }
            TypeExpr::Scalar(_) | TypeExpr::Var(_) => false,
            TypeExpr::Product(fields) | TypeExpr::Sum(fields) => fields.values().any(references),
            TypeExpr::Option(child)
            | TypeExpr::Seq(child)
            | TypeExpr::Mu { body: child, .. }
            | TypeExpr::Set { element: child, .. }
            | TypeExpr::Bag { element: child, .. } => references(child),
            TypeExpr::Map { key, value, .. } => references(key) || references(value),
        }
    }
    schema.object(relation.id).is_some()
        || schema.owned_relationship(relation.id).is_some()
        || relation.columns.iter().any(references)
}

/// Schema-side proof of an exact incidence coordinate bijection. The verified
/// migration transport supplies maps derived from its actual projection ASTs.
/// The proof borrows those contexts and cannot be reused for other epochs.
pub struct MigrationIncidenceCorrespondenceI0013<'a> {
    source: &'a SemanticContext,
    target: &'a SemanticContext,
    mappings: std::borrow::Cow<'a, BTreeMap<kernel_types::SemanticId, Vec<usize>>>,
}

/// Immutable named owner of already certified structural migration incidence.
/// The maps cannot be rebound to a different source or target by a caller.
#[derive(Debug, PartialEq, Eq)]
pub struct OwnedMigrationIncidence1410 {
    source: SemanticContext,
    target: SemanticContext,
    mappings: BTreeMap<kernel_types::SemanticId, Vec<usize>>,
}
impl OwnedMigrationIncidence1410 {
    pub fn borrow1410(&self) -> MigrationIncidenceCorrespondenceI0013<'_> {
        MigrationIncidenceCorrespondenceI0013 {
            source: &self.source,
            target: &self.target,
            mappings: std::borrow::Cow::Borrowed(&self.mappings),
        }
    }
}
impl<'a> MigrationIncidenceCorrespondenceI0013<'a> {
    pub fn into_owned1410(self) -> OwnedMigrationIncidence1410 {
        OwnedMigrationIncidence1410 {
            source: self.source.clone(),
            target: self.target.clone(),
            mappings: self.mappings.into_owned(),
        }
    }
    pub fn certify(
        source: &'a SemanticContext,
        target: &'a SemanticContext,
        mappings: BTreeMap<kernel_types::SemanticId, Vec<usize>>,
    ) -> Option<Self> {
        let a = &source.schema;
        let b = &target.schema;
        if a.objects().count() != b.objects().count()
            || a.owned_relationships().count() != b.owned_relationships().count()
        {
            return None;
        }
        if a.objects().next().is_none() && a.owned_relationships().next().is_none() {
            return mappings.is_empty().then_some(Self {
                source,
                target,
                mappings: std::borrow::Cow::Owned(mappings),
            });
        }
        if !source
            .environment
            .definitionally_equivalent(&target.environment)
            || a.schema_access() != b.schema_access()
        {
            return None;
        }
        let old = || {
            a.relations()
                .filter(|r| object_incidence_relation_i0004(a, r))
        };
        let new = b
            .relations()
            .filter(|r| object_incidence_relation_i0004(b, r));
        if !old().map(|r| r.id).eq(new.map(|r| r.id)) || old().count() != mappings.len() {
            return None;
        }
        for from in old() {
            let to = b.relation(from.id)?;
            let map = mappings.get(&from.id)?;
            let (eq_a, eq_b) = match (&from.semantics, &to.semantics) {
                (
                    RelationSemantics::Set {
                        column_equivalences: x,
                    },
                    RelationSemantics::Set {
                        column_equivalences: y,
                    },
                )
                | (
                    RelationSemantics::Bag {
                        column_equivalences: x,
                    },
                    RelationSemantics::Bag {
                        column_equivalences: y,
                    },
                ) => (x, y),
                _ => return None,
            };
            if map.len() != from.columns.len()
                || map.len() != to.columns.len()
                || eq_a.len() != map.len()
                || eq_b.len() != map.len()
            {
                return None;
            }
            let mut used = BTreeSet::new();
            for (j, &i) in map.iter().enumerate() {
                if !used.insert(i)
                    || from.columns.get(i) != to.columns.get(j)
                    || eq_a.get(i) != eq_b.get(j)
                    || a.relation_column_rules(from.id, i) != b.relation_column_rules(from.id, j)
                {
                    return None;
                }
                // Arbitrary predicates over incidence column identities require
                // their own conjugacy proof. Keep them outside new permutations.
                if i != j
                    && (!a.model_rules().is_empty()
                        || !b.model_rules().is_empty()
                        || a.relation_column_rules(from.id, i)
                            .iter()
                            .any(|r| matches!(r, kernel_schema::FieldRule::Expr(_))))
                {
                    return None;
                }
            }
            if used.len() != map.len() || used.iter().copied().ne(0..map.len()) {
                return None;
            }
        }
        for old in a.objects() {
            let new = b.object(old.relation)?;
            let from = a.relation_column_ordinal(old.relation, old.identity_column)?;
            let to = b.relation_column_ordinal(new.relation, new.identity_column)?;
            if old.entity_type != new.entity_type
                || mappings.get(&old.relation)?.get(to) != Some(&from)
            {
                return None;
            }
        }
        for old in a.owned_relationships() {
            let new = b.owned_relationship(old.relation)?;
            let from = a.relation_column_ordinal(old.relation, old.target_column)?;
            let to = b.relation_column_ordinal(new.relation, new.target_column)?;
            if old.target_relation != new.target_relation
                || old.orphan_policy != new.orphan_policy
                || mappings.get(&old.relation)?.get(to) != Some(&from)
            {
                return None;
            }
        }
        Some(Self {
            source,
            target,
            mappings: std::borrow::Cow::Owned(mappings),
        })
    }
    pub fn certifies(&self, source: &SemanticContext, target: &SemanticContext) -> bool {
        self.source == source && self.target == target
    }
    pub fn covers(&self, relation: kernel_types::SemanticId) -> bool {
        self.mappings.contains_key(&relation)
    }
}

/// The nonrelation source graph transfers through a verified incidence
/// correspondence, with independent target field and entity validation.
pub fn preserves_migration_field_nonrelation_contract_i0007(
    a: &SemanticContext,
    b: &SemanticContext,
    incidence: &MigrationIncidenceCorrespondenceI0013<'_>,
) -> bool {
    if !a.schema.migration_membership_equivalent_i0010(&b.schema) || !incidence.certifies(a, b) {
        return false;
    }
    if [a, b].into_iter().any(|context| {
        context.schema.capabilities().next().is_some()
            || context.schema.all_entity_rules().next().is_some()
    }) && !a.environment.definitionally_equivalent(&b.environment)
    {
        return false;
    }
    true
}

/// The source nonrelation certificate transfers only across identical
/// membership, field and entity constraints and a certified incidence map.
pub fn preserves_identity_nonrelation_contract_i0004(
    a: &SemanticContext,
    b: &SemanticContext,
    incidence: &MigrationIncidenceCorrespondenceI0013<'_>,
) -> bool {
    a.schema.migration_base_equivalent(&b.schema)
        && a.schema.fields().eq(b.schema.fields())
        && a.schema.all_field_rules().eq(b.schema.all_field_rules())
        && a.schema.all_entity_rules().eq(b.schema.all_entity_rules())
        && (a.schema.fields().next().is_none()
            && a.schema.capabilities().next().is_none()
            && a.schema.all_entity_rules().next().is_none()
            || a.environment.definitionally_equivalent(&b.environment))
        && incidence.certifies(a, b)
}

impl RowlessRevisionCandidate {
    /// Shared checkpoint nonrelation validation. Historical admission needs
    /// exact extents, not a new revision/ref-index owner.
    pub fn validate_checkpoint_nonrelation_basis1055(
        context: &SemanticContext,
        registry: &SemanticRegistry,
        view: kernel_model::ModelNonRelationView<'_>,
    ) -> Result<(Arc<DenseEntityIds>, DenseTypeExtents), RevisionError> {
        // The native decoder preserves the serialized lifecycle verbatim.
        // Reject noncanonical lifecycle and orphaned carrier membership rather
        // than silently normalizing away missing persisted edges.
        let canonical = if view.lifecycle.keeps_alive.is_empty() {
            // With no edges, normalize() is exactly roots intersect entities.
            // The graph is a fixed point iff the two original sets are equal.
            view.lifecycle.roots == view.lifecycle.entities
        } else {
            *view.lifecycle == view.lifecycle.normalize().into()
        };
        if !canonical {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        for carrier in view.carriers.values() {
            if carrier
                .iter()
                .any(|entity| !view.lifecycle.entities.contains(entity))
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
        }
        let dense_entities = Arc::new(
            DenseEntityIds::compile_ordered(view.lifecycle.entities.iter())
                .map_err(|_| RevisionError::InvalidRelationOnlyTransition)?,
        );
        let extents = DenseTypeExtents::compile_from_carrier_rows(
            view.carriers
                .iter()
                .map(|(&kind, members)| (kind, members.iter().copied())),
            &context.schema,
            &dense_entities,
        );
        kernel_validation::validate_checkpoint_non_relation_with_extents(
            context, registry, view, &extents,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        Ok((dense_entities, extents))
    }

    /// Reconstructs the typed semantic authority for an independently admitted
    /// checkpoint epoch from its non-relation state and borrowed physical rows.
    /// The caller must bind `source` to the *same* CRC-checked checkpoint/physical
    /// epoch; this candidate does NOT certify WAL continuity or durable ACK.
    /// No FiniteModel, DatabaseState or Vec of relation rows is constructed.
    pub fn build_checkpoint_from_admitted_source(
        id: RevisionId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        non_relation_state: kernel_model::ModelNonRelationState,
        source: &dyn RelationRuleSource,
    ) -> Result<Self, RevisionError> {
        let binding = SchemaBinding::certify_source_or_new(None, context, registry)
            .map_err(RevisionError::from_schema_authority_error)?;
        let view = non_relation_state.view();
        let (dense_entities, extents) =
            Self::validate_checkpoint_nonrelation_basis1055(context, registry, view)?;
        let relation_ids = context
            .schema
            .relations()
            .map(|relation| relation.id)
            .collect::<Vec<_>>();
        // Both structural validation and reverse-reference compilation consume
        // the same admitted borrowed row stream. No second read of Physical is
        // required: the reference index receives only validated occurrences.
        let compiled_rules = kernel_validation::CompiledRulePlan::compile(context);
        let live_refs = LiveRefSensitivityIndex::compile_from_non_relation_rows(
            view,
            &dense_entities,
            relation_ids.iter().copied(),
            |relation| source.pin_native_order1117(relation),
            |relation, visitor| {
                let mut validation_error = None;
                let mut ordinal = 0usize;
                let visited = source.visit_rule_rows(relation, &mut |row| {
                    if let Err(error) =
                        kernel_validation::validate_checkpoint_relation_row_with_extents(
                            context,
                            registry,
                            &extents,
                            relation,
                            ordinal,
                            row,
                            &compiled_rules,
                        )
                    {
                        validation_error = Some(error);
                        return Err(RuleEvaluationError::TypeMismatch);
                    }
                    visitor(row);
                    ordinal += 1;
                    Ok(())
                });
                if let Some(error) = validation_error {
                    return Err(RevisionError::InvalidTypedModel(error));
                }
                visited.map_err(|_| RevisionError::InvalidRelationOnlyTransition)
            },
        )?
        .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
        if live_refs.has_unresolved_targets() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let witnesses = ModelRuleWitnessState::build_from_source(context, registry, source)
            .map_err(|_| RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation))?;
        for rule_index in 0..witnesses.len() {
            if !witnesses.is_satisfied(context, rule_index).map_err(|_| {
                RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
            })? {
                return Err(RevisionError::InvalidTypedModel(
                    ValidationError::ModelRuleViolation { rule_index },
                ));
            }
        }
        let dense_lifecycle = DenseLifecycleProjection::compile_with_shared_ids(
            view.lifecycle,
            Arc::clone(&dense_entities),
        );
        Ok(Self {
            id,
            schema_binding: binding,
            non_relation_state,
            dense_basis: Arc::new(RevisionDenseBasis {
                entities: dense_entities,
                lifecycle: dense_lifecycle,
                type_extents: extents,
            }),
            live_ref_sensitivity: live_refs,
            model_rule_witnesses: witnesses,
            relation_only_provenance: RelationOnlyProvenance::root(),
            exact_object_delete_provenance: None,
        })
    }
}

impl RowlessRevisionCandidate {
    /// Constructs a non-row successor from already source-issued B1 delta
    /// positions and a separately pinned target physical cursor. The result
    /// still requires the runtime to admit the physical/causal commit root.
    pub fn derive_source_issued_relation_successor(
        &self,
        id: RevisionId,
        registry: &SemanticRegistry,
        changes: &[RowlessRelationChange1052<'_>],
        source: &(impl RelationRuleSource + RelationMutationSource),
        target: &(impl RelationRuleSource + RelationMutationSource),
    ) -> Result<Self, RevisionError> {
        if id == self.id || source.source_revision() != self.id || target.source_revision() != id {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let (refs, footprints) = self.advance_rowless_relation_refs1052(
            registry,
            &self.dense_basis.type_extents,
            &self.dense_basis.entities,
            changes,
            target,
        )?;
        let witnesses = self.advance_rowless_rule_witnesses1099(registry, changes, source)?;
        if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some() {
            let independent =
                ModelRuleWitnessState::build_from_source(self.semantic_context(), registry, target)
                    .map_err(|_| {
                        RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
                    })?;
            if independent != witnesses {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
        }
        validate_model_rule_witnesses_for_relation_mutations(
            self.semantic_context(),
            &witnesses,
            &footprints,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        Ok(Self {
            id,
            schema_binding: SchemaBinding::certify_source_or_new(
                Some(&self.schema_binding),
                self.semantic_context(),
                registry,
            )
            .map_err(RevisionError::from_schema_authority_error)?,
            non_relation_state: self.non_relation_state.clone(),
            dense_basis: Arc::clone(&self.dense_basis),
            live_ref_sensitivity: refs,
            model_rule_witnesses: witnesses,
            // This preparatory head is not a durable root seal. The runtime
            // must bind source-issued continuity and durable ACK before it
            // may issue lineage-sensitive relation-only provenance.
            relation_only_provenance: RelationOnlyProvenance::root(),
            exact_object_delete_provenance: None,
        })
    }

    fn advance_rowless_rule_witnesses1099(
        &self,
        registry: &SemanticRegistry,
        changes: &[RowlessRelationChange1052<'_>],
        source: &dyn RelationRuleSource,
    ) -> Result<ModelRuleWitnessState, RevisionError> {
        let mut witnesses = self.model_rule_witnesses.clone();
        if witnesses.is_empty() || changes.is_empty() {
            return Ok(witnesses);
        }
        let plan = kernel_validation::CompiledRulePlan::compile(self.semantic_context());
        for change in changes {
            witnesses = witnesses
                .apply_source_relation_delta1099(
                    self.semantic_context(),
                    registry,
                    &plan,
                    source,
                    change.relation,
                    &change.footprint,
                    change.removed_positions,
                    change.inserted,
                )
                .map_err(|_| {
                    RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
                })?;
        }
        Ok(witnesses)
    }

    fn advance_rowless_relation_refs1052(
        &self,
        registry: &SemanticRegistry,
        extents: &DenseTypeExtents,
        ids: &DenseEntityIds,
        changes: &[RowlessRelationChange1052<'_>],
        target: &impl RelationRuleSource,
    ) -> Result<
        (
            LiveRefSensitivityIndex,
            BTreeMap<kernel_types::SemanticId, RelationMutationFootprint>,
        ),
        RevisionError,
    > {
        let mut refs = self.live_ref_sensitivity.clone();
        let mut footprints = BTreeMap::new();
        for change in changes {
            if footprints
                .insert(change.relation, change.footprint.clone())
                .is_some()
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            validate_relation_delta_insertions_rowless_with_extents(
                &self.schema_binding,
                registry,
                extents,
                change.relation,
                change.inserted,
            )
            .map_err(RevisionError::InvalidTypedModel)?;
            refs = if let Some(order) = target.pin_native_order1117(change.relation) {
                refs.with_native_relation_delta1117(
                    change.relation,
                    change.removed_positions,
                    change.inserted,
                    change.inserted_handles,
                    change.replacements,
                    order,
                    ids,
                )
            } else {
                refs.with_relation_finite_delta1052(
                    change.relation,
                    change.removed_positions,
                    change.inserted,
                    change.replacements,
                    ids,
                )
            }
            .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
        }
        Ok((refs, footprints))
    }

    /// Shared live/historical classification; the admitted source supplies the
    /// unchanged carrier and lifecycle proof. No second entity or row owner.
    pub fn derive_flat_membership_basis1057<A: std::alloc::Allocator + Copy>(
        &self,
        view: kernel_model::ModelNonRelationView<'_>,
        allocator: A,
    ) -> Result<Option<FlatMembershipBasis1057<A>>, RevisionError> {
        self.derive_membership_basis1119(view, allocator, false)
    }

    fn derive_membership_basis1119<A: std::alloc::Allocator + Copy>(
        &self,
        view: kernel_model::ModelNonRelationView<'_>,
        allocator: A,
        admitted_graph: bool,
    ) -> Result<Option<FlatMembershipBasis1057<A>>, RevisionError> {
        let source = self.non_relation_view();
        let invalid = RevisionError::InvalidRelationOnlyTransition;
        if !admitted_graph
            && (!source.lifecycle.keeps_alive.is_empty() || !view.lifecycle.keeps_alive.is_empty())
        {
            return Ok(None);
        }
        let mut entities = Vec::new_in(allocator);
        view.lifecycle.entities.visit_exact_changes(
            &source.lifecycle.entities,
            |e, present, old| {
                if present != old {
                    entities.push((*e, present));
                }
            },
        );
        // Ordered exact diff already emits every changed coordinate once.
        // Equal immutable roots at both endpoints certify the identical diff.
        // Otherwise compare the ordered root stream without a second buffer.
        if !admitted_graph
            && !(source
                .lifecycle
                .roots
                .shares_root_with(&source.lifecycle.entities)
                && view
                    .lifecycle
                    .roots
                    .shares_root_with(&view.lifecycle.entities))
        {
            let mut expected = entities.iter();
            let mut equal = true;
            view.lifecycle
                .roots
                .visit_exact_changes(&source.lifecycle.roots, |e, present, old| {
                    if present != old && expected.next() != Some(&(*e, present)) {
                        equal = false;
                    }
                });
            if !equal || expected.next().is_some() {
                return Err(invalid);
            }
        }
        let mut changes = Vec::new_in(allocator);
        let mut catalog_changes = Vec::new_in(allocator);
        let empty = Default::default();
        for (&kind, before) in source.carriers {
            let after = match view.carriers.get(&kind) {
                Some(after) => after,
                None => {
                    catalog_changes.push((kind, false));
                    &empty
                }
            };
            if before.shares_root_with(&source.lifecycle.entities)
                && after.shares_root_with(&view.lifecycle.entities)
            {
                changes.extend(entities.iter().map(|(entity, _)| (kind, *entity)));
                continue;
            }
            let mut valid = true;
            after.visit_exact_changes(before, |e, present, old| {
                if present != old {
                    valid &= !present || view.lifecycle.entities.contains(e);
                    changes.push((kind, *e));
                }
            });
            if !valid
                || entities
                    .iter()
                    .any(|(e, present)| !*present && after.contains(e))
            {
                return Err(invalid);
            }
        }
        for (&kind, after) in view.carriers {
            if source.carriers.contains_key(&kind) {
                continue;
            }
            catalog_changes.push((kind, true));
            for &entity in after {
                if !view.lifecycle.entities.contains(&entity) {
                    return Err(invalid);
                }
                changes.push((kind, entity));
            }
        }
        let memberships_changed =
            !entities.is_empty() || !changes.is_empty() || !catalog_changes.is_empty();
        let ids = if entities
            .iter()
            .any(|(e, present)| *present && self.dense_basis.entities.local(*e).is_none())
        {
            Arc::new(
                self.dense_basis
                    .entities
                    .with_retained_sorted_additions1059(
                        entities
                            .iter()
                            .filter_map(|(e, present)| present.then_some(*e)),
                        allocator,
                    )
                    .ok_or_else(|| invalid.clone())?,
            )
        } else {
            Arc::clone(&self.dense_basis.entities)
        };
        let mut losses = Vec::new_in(allocator);
        losses.extend(
            entities
                .iter()
                .filter_map(|(e, present)| (!present).then_some(*e)),
        );
        let extent_phase = cfmd_allocator::AllocationPhase::start("membership1059_extents");
        let extents = self
            .dense_basis
            .type_extents
            .with_carrier_changes1057(
                &self.semantic_context().schema,
                Arc::clone(&ids),
                view,
                &changes,
                &catalog_changes,
                allocator,
                &mut losses,
            )
            .ok_or_else(|| invalid.clone())?;
        drop(extent_phase);
        losses.sort_unstable();
        losses.dedup();
        Ok(Some(FlatMembershipBasis1057 {
            ids,
            extents,
            entity_changes: entities,
            membership_changes: changes,
            losses,
            memberships_changed,
        }))
    }

    /// Source-issued mixed derivative for flat lifecycle authority.
    /// Admission requires the existing runtime source zero-VMF certificate;
    /// this semantic candidate alone is not a durable or zero-VMF receipt.
    /// Membership changes include surviving-entity subtype edits; lost
    /// extents revalidate exact surviving consumer coordinates.
    /// Graph/capability/entity-rule transitions are a distinct validation
    /// class, not an alternative publication or row owner.
    pub fn derive_flat_mixed_successor1052(
        &self,
        id: RevisionId,
        registry: &SemanticRegistry,
        target_state: &kernel_model::ModelNonRelationState,
        changes: &[RowlessRelationChange1052<'_>],
        target: &impl RelationRuleSource,
    ) -> Result<Option<Self>, RevisionError> {
        self.derive_mixed_successor_impl1119(
            id,
            registry,
            target_state,
            changes,
            None,
            target,
            false,
            true,
        )
    }

    pub fn derive_flat_mixed_successor_from_source1118(
        &self,
        id: RevisionId,
        registry: &SemanticRegistry,
        target_state: &kernel_model::ModelNonRelationState,
        changes: &[RowlessRelationChange1052<'_>],
        source: &(impl RelationRuleSource + RelationMutationSource),
        target: &(impl RelationRuleSource + RelationMutationSource),
    ) -> Result<Option<Self>, RevisionError> {
        if source.source_revision() != self.id || target.source_revision() != id {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        self.derive_mixed_successor_impl1119(
            id,
            registry,
            target_state,
            changes,
            Some(source),
            target,
            false,
            true,
        )
    }

    /// Source semantic authority already admitted the complete nonrelation graph.
    /// Migration preserves those definitions and shares that immutable state,
    /// so only the target's dense coordinates and relation proofs need updating.
    pub fn derive_admitted_migration_mixed_successor1119(
        &self,
        id: RevisionId,
        registry: &SemanticRegistry,
        admitted_source: &Self,
        incidence: &MigrationIncidenceCorrespondenceI0013<'_>,
        changes: &[RowlessRelationChange1052<'_>],
        source: &(impl RelationRuleSource + RelationMutationSource),
        target: &(impl RelationRuleSource + RelationMutationSource),
    ) -> Result<Option<Self>, RevisionError> {
        let a = admitted_source.semantic_context();
        let b = self.semantic_context();
        if source.source_revision() != self.id
            || target.source_revision() != id
            || admitted_source.id.raw().checked_add(1) != Some(id.raw())
            || self.id >= id
            || !preserves_identity_nonrelation_contract_i0004(a, b, incidence)
        {
            return Ok(None);
        }
        self.derive_mixed_successor_impl1119(
            id,
            registry,
            &admitted_source.non_relation_state,
            changes,
            Some(source),
            target,
            true,
            false,
        )
    }

    /// Target-epoch derivative from a certified private root and the exact
    /// admitted source graph. Only fields are transported. Membership edits
    /// require identical semantic environments and the independent target
    /// literal reference-loss preview before PREPARE.
    pub fn derive_migration_field_successor_i0002(
        &self,
        id: RevisionId,
        registry: &SemanticRegistry,
        admitted_source: &Self,
        incidence: &MigrationIncidenceCorrespondenceI0013<'_>,
        target_state: &kernel_model::ModelNonRelationState,
        changes: &[RowlessRelationChange1052<'_>],
        source: &(impl RelationRuleSource + RelationMutationSource),
        target: &(impl RelationRuleSource + RelationMutationSource),
    ) -> Result<Option<Self>, RevisionError> {
        let before = self.non_relation_view();
        let after = target_state.view();
        let admitted = admitted_source.non_relation_view();
        let a = admitted_source.semantic_context();
        let b = self.semantic_context();
        if source.source_revision() != self.id
            || target.source_revision() != id
            || self.id >= id
            || admitted_source.id.raw().checked_add(1) != Some(id.raw())
            || !preserves_migration_field_nonrelation_contract_i0007(a, b, incidence)
            || !admitted.carriers.shares_storage_with(after.carriers)
            || !admitted.lifecycle.shares_storage_with(after.lifecycle)
        {
            return Ok(None);
        }
        let same_graph = before.carriers.shares_storage_with(after.carriers)
            && before.lifecycle.shares_storage_with(after.lifecycle);
        if !same_graph && !a.environment.definitionally_equivalent(&b.environment) {
            return Ok(None);
        }
        self.derive_mixed_successor_impl1119(
            id,
            registry,
            target_state,
            changes,
            Some(source),
            target,
            true,
            true,
        )
    }

    fn derive_mixed_successor_impl1119(
        &self,
        id: RevisionId,
        registry: &SemanticRegistry,
        target_state: &kernel_model::ModelNonRelationState,
        changes: &[RowlessRelationChange1052<'_>],
        relation_source: Option<&dyn RelationRuleSource>,
        target: &impl RelationRuleSource,
        admitted_graph: bool,
        validate_entity_contracts: bool,
    ) -> Result<Option<Self>, RevisionError> {
        let source = self.non_relation_view();
        let view = target_state.view();
        let context = self.semantic_context();
        if !admitted_graph
            && (!source.lifecycle.keeps_alive.is_empty() || !view.lifecycle.keeps_alive.is_empty())
        {
            return Ok(None);
        }
        if id == self.id {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let invalid = RevisionError::InvalidRelationOnlyTransition;
        let Some(basis) = self.derive_membership_basis1119(
            view,
            cfmd_allocator::MetadataAllocation,
            admitted_graph,
        )?
        else {
            return Ok(None);
        };
        let FlatMembershipBasis1057 {
            ids,
            extents,
            entity_changes,
            membership_changes,
            losses,
            ..
        } = basis;
        let lifecycle_phase = cfmd_allocator::AllocationPhase::start("membership1059_lifecycle");
        let lifecycle = if admitted_graph {
            self.dense_basis.lifecycle.with_admitted_graph_changes1119(
                source.lifecycle,
                view.lifecycle,
                Arc::clone(&ids),
                cfmd_allocator::MetadataAllocation,
            )
        } else {
            self.dense_basis.lifecycle.with_flat_root_changes1058(
                Arc::clone(&ids),
                entity_changes.iter().copied(),
                cfmd_allocator::MetadataAllocation,
            )
        }
        .ok_or_else(|| invalid.clone())?;
        drop(lifecycle_phase);
        let refs_phase = cfmd_allocator::AllocationPhase::start("membership1059_refs");
        let (refs, _) =
            self.advance_rowless_relation_refs1052(registry, &extents, &ids, changes, target)?;
        let refs = if source.fields.shares_storage_with(view.fields) {
            refs
        } else {
            let _phase = cfmd_allocator::AllocationPhase::start("membership1061_field_delta");
            refs.with_field_delta(source.fields, view.fields, &ids)
        };
        drop(refs_phase);
        if refs.has_unresolved_targets()
            || entity_changes.iter().any(|(entity, present)| {
                !*present
                    && ids
                        .local(*entity)
                        .is_some_and(|local| refs.has_consumers1052(local))
            })
        {
            return Err(invalid);
        }
        // The target reverse index gives exact logical ranks after relation
        // changes. Only relations with surviving consumers of lost extents
        // are visited; no new ref index or materialized row catalog.
        let mut affected = Vec::new_in(cfmd_allocator::MetadataAllocation);
        for &entity in &losses {
            let local = ids.local(entity).ok_or_else(|| invalid.clone())?;
            refs.visit_relation_consumer_positions1055(local, |relation, rank| {
                affected.push((relation, rank));
            })
            .ok_or_else(|| invalid.clone())?;
        }
        affected.sort_unstable();
        affected.dedup();
        if !affected.is_empty() {
            let rules = kernel_validation::CompiledRulePlan::compile(context);
            for group in affected.chunk_by(|a, b| a.0 == b.0) {
                let relation = group[0].0;
                target.visit_rule_ranks1058(relation, &mut group.iter().map(|(_, rank)| *rank), &mut |rank, row| {
                    kernel_validation::validate_checkpoint_relation_row_with_extents(
                        context, registry, &extents, relation, rank, row, &rules,
                    ).map_err(|_| RuleEvaluationError::TypeMismatch)?;
                    for (column, value) in row.iter().enumerate() {
                        if !kernel_validation::checkpoint_value_has_zero_live_ref_measure1055(
                            value, &kernel_validation::DynamicViolationLocation::RelationCell { relation, row: rank, column }, &extents,
                        ).map_err(|_| RuleEvaluationError::TypeMismatch)? { return Err(RuleEvaluationError::TypeMismatch); }
                    }
                    Ok(())
                }).map_err(|_| invalid.clone())?;
            }
        }
        let field_phase =
            cfmd_allocator::AllocationPhase::start("membership1062_sparse_field_validation");
        // Source checkpoint has zero VMF, schema/registry authority is pinned,
        // and unchanged field constraints. Changed values, surviving field
        // owners losing membership and consumers of lost extents invalidate
        // the local field proof. Entity-level constraints are checked below.
        let mut field_coordinates = Vec::new_in(cfmd_allocator::MetadataAllocation);
        view.fields
            .visit_exact_changes(source.fields, |coordinate, current, _| {
                if current.is_some() {
                    field_coordinates.push(*coordinate);
                }
            });
        for entity in losses {
            let local = ids.local(entity).ok_or_else(|| invalid.clone())?;
            field_coordinates.extend(
                view.fields
                    .owner_field_ids1062(entity)
                    .map(|&field| (field, entity)),
            );
            field_coordinates.extend(refs.field_consumer_coordinates1062(local).copied());
        }
        field_coordinates.sort_unstable();
        field_coordinates.dedup();
        if !field_coordinates.is_empty() {
            let rules = kernel_validation::CompiledRulePlan::compile(context);
            for (field, entity) in field_coordinates {
                let value = view
                    .fields
                    .get(&(field, entity))
                    .ok_or_else(|| invalid.clone())?;
                kernel_validation::validate_checkpoint_field_with_extents1062(
                    context, registry, &extents, &rules, field, entity, value,
                )
                .map_err(RevisionError::InvalidTypedModel)?;
                registry
                    .validate_values(context, std::iter::once(value))
                    .map_err(|err| {
                        RevisionError::InvalidTypedModel(ValidationError::Semantic(err))
                    })?;
                if !kernel_validation::checkpoint_value_has_zero_live_ref_measure1055(
                    value,
                    &kernel_validation::DynamicViolationLocation::Field { field, entity },
                    &extents,
                )
                .map_err(RevisionError::InvalidTypedModel)?
                {
                    return Err(invalid.clone());
                }
            }
        }
        drop(field_phase);
        // On an ordinary source successor, membership gains/losses and
        // field writes (including deletes) are the complete dependency set
        // of required-field and same-entity rules. The migration branch
        // can skip this only for identical source/target constraints.
        // Transformed field successors independently validate target contracts.
        if validate_entity_contracts
            && (context.schema.capabilities().next().is_some()
                || context.schema.all_entity_rules().next().is_some())
        {
            let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0004_entity_contracts");
            let mut affected = Vec::new_in(cfmd_allocator::MetadataAllocation);
            affected.extend(entity_changes.iter().map(|(entity, _)| *entity));
            affected.extend(membership_changes.iter().map(|(_, entity)| *entity));
            view.fields
                .visit_exact_changes(source.fields, |(_, entity), _, _| affected.push(*entity));
            affected.sort_unstable();
            affected.dedup();
            if !affected.is_empty() {
                let rules = kernel_validation::CompiledRulePlan::compile(context);
                kernel_validation::validate_changed_entity_contracts_i0004(
                    context, registry, view, &extents, &rules, &affected,
                )
                .map_err(RevisionError::InvalidTypedModel)?;
            }
        }
        let witnesses = if let Some(source) = relation_source {
            self.advance_rowless_rule_witnesses1099(registry, changes, source)?
        } else {
            ModelRuleWitnessState::build_from_source(context, registry, target).map_err(|_| {
                RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
            })?
        };
        for rule_index in 0..witnesses.len() {
            if !witnesses.is_satisfied(context, rule_index).map_err(|_| {
                RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
            })? {
                return Err(RevisionError::InvalidTypedModel(
                    ValidationError::ModelRuleViolation { rule_index },
                ));
            }
        }
        if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some() {
            let full = Self::build_checkpoint_from_admitted_source(
                id,
                context,
                registry,
                target_state.clone(),
                target,
            )?;
            if !extents.equivalent_memberships1052(&full.dense_basis.type_extents)
                || lifecycle.live_entities() != full.dense_basis.lifecycle.live_entities()
                || witnesses != full.model_rule_witnesses
                || (0..ids.len()).any(|index| {
                    let entity = ids.external_at(index).expect("dense coordinate");
                    let actual = ids.local(entity).and_then(|local| refs.consumers(local));
                    let expected = full
                        .dense_basis
                        .entities
                        .local(entity)
                        .and_then(|local| full.live_ref_sensitivity.consumers(local));
                    actual != expected
                })
            {
                return Err(invalid);
            }
        }
        Ok(Some(Self {
            id,
            schema_binding: SchemaBinding::certify_source_or_new(
                Some(&self.schema_binding),
                context,
                registry,
            )
            .map_err(RevisionError::from_schema_authority_error)?,
            non_relation_state: target_state.clone(),
            dense_basis: Arc::new(RevisionDenseBasis {
                entities: ids,
                lifecycle,
                type_extents: extents,
            }),
            live_ref_sensitivity: refs,
            model_rule_witnesses: witnesses,
            relation_only_provenance: RelationOnlyProvenance::root(),
            exact_object_delete_provenance: None,
        }))
    }

    #[must_use]
    pub const fn id(&self) -> RevisionId {
        self.id
    }

    #[must_use]
    pub fn semantic_context(&self) -> &SemanticContext {
        self.schema_binding.context()
    }

    #[must_use]
    pub fn schema_binding(&self) -> &SchemaBinding {
        &self.schema_binding
    }

    /// Join independently admitted but exactly equal checkpoint schema owners.
    /// The semantic state is unchanged; registry validation is never bypassed.
    pub fn bind_equal_schema1076(
        &mut self,
        binding: &SchemaBinding,
        registry: &SemanticRegistry,
    ) -> Result<(), RevisionError> {
        if binding.context() != self.semantic_context() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        self.schema_binding =
            SchemaBinding::certify_source_or_new(Some(binding), self.semantic_context(), registry)
                .map_err(RevisionError::from_schema_authority_error)?;
        Ok(())
    }

    #[must_use]
    pub fn non_relation_view(&self) -> kernel_model::ModelNonRelationView<'_> {
        self.non_relation_state.view()
    }

    #[must_use]
    pub fn clone_non_relation_state(&self) -> kernel_model::ModelNonRelationState {
        self.non_relation_state.clone()
    }

    pub fn bind_native_reference_orders1117(
        &mut self,
        source: &impl RelationRuleSource,
    ) -> Result<(), RevisionError> {
        self.live_ref_sensitivity
            .bind_native_orders1117(|relation| source.pin_native_order1117(relation))
            .ok_or(RevisionError::InvalidRelationOnlyTransition)
    }

    /// Exact row-free semantic equality to the original decoded checkpoint.
    /// B1 rows must be verified separately against the pinned native issuer.
    #[must_use]
    pub fn matches_full_checkpoint_semantics832(&self, full: &Revision) -> bool {
        self.id == full.id
            && self.schema_binding == full.schema_binding
            && self.non_relation_state == full.state.clone_non_relation_state()
            && self.dense_basis == full.dense_basis
            && self.live_ref_sensitivity.observationally_equivalent832(
                &full.live_ref_sensitivity,
                &self.dense_basis.entities,
            )
            && self.model_rule_witnesses == full.model_rule_witnesses
            && self.relation_only_provenance == full.relation_only_provenance
            && self.exact_object_delete_provenance == full.exact_object_delete_provenance
    }

    /// A checkpoint-style proof may be rebuilt over the target physical root,
    /// but it must retain the source-issued schema authority of the in-flight
    /// transition rather than minting a new and unrelated binding identity.
    pub fn bind_existing_successor_schema_authority(
        &mut self,
        issued: &SchemaBinding,
    ) -> Result<(), RevisionError> {
        if self.semantic_context() != issued.context() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        self.schema_binding = issued.clone();
        Ok(())
    }

    #[must_use]
    pub const fn model_rule_witnesses(&self) -> &ModelRuleWitnessState {
        &self.model_rule_witnesses
    }

    #[must_use]
    pub fn semantic_head(&self) -> RevisionSemanticHead {
        RevisionSemanticHead {
            id: self.id,
            schema_binding: self.schema_binding.clone(),
        }
    }

    #[must_use]
    pub fn dense_lifecycle1119(&self) -> &DenseLifecycleProjection {
        &self.dense_basis.lifecycle
    }

    #[must_use]
    pub fn dense_entity_ids(&self) -> Arc<DenseEntityIds> {
        Arc::clone(&self.dense_basis.entities)
    }

    #[must_use]
    pub fn dense_type_extents(&self) -> &DenseTypeExtents {
        &self.dense_basis.type_extents
    }

    #[must_use]
    pub fn live_ref_sensitivity(&self) -> &LiveRefSensitivityIndex {
        &self.live_ref_sensitivity
    }

    #[must_use]
    pub fn certifies_relation_only_from(
        &self,
        source: &Self,
        touched: &BTreeSet<kernel_types::SemanticId>,
    ) -> bool {
        self.relation_only_provenance
            .certifies_from(&source.relation_only_provenance, touched)
    }

    #[must_use]
    pub fn certifies_exact_object_delete_from(
        &self,
        source: &Self,
        touched: &BTreeSet<kernel_types::SemanticId>,
    ) -> bool {
        self.exact_object_delete_provenance
            .as_ref()
            .is_some_and(|provenance| {
                provenance.certifies_from(&source.relation_only_provenance, touched)
            })
    }
}

impl RevisionRowlessProjectionAuthority for RowlessRevisionCandidate {
    fn clone_source_rowless_projection464(&self) -> RowlessRevisionCandidate {
        self.clone()
    }
}

impl RevisionNonRelationAuthority for RowlessRevisionCandidate {
    fn source_non_relation_view(&self) -> kernel_model::ModelNonRelationView<'_> {
        self.non_relation_state.view()
    }

    fn clone_source_non_relation_state(&self) -> kernel_model::ModelNonRelationState {
        self.non_relation_state.clone()
    }
}

impl RevisionSemanticAuthority for RowlessRevisionCandidate {
    fn id(&self) -> RevisionId {
        self.id
    }

    fn semantic_context(&self) -> &SemanticContext {
        self.schema_binding.context()
    }

    fn schema_binding(&self) -> &SchemaBinding {
        &self.schema_binding
    }
}

impl PartialEq for Revision {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.schema_binding.semantic_revision() == other.schema_binding.semantic_revision()
            && self.schema_binding == other.schema_binding
            && self.state == other.state
            && self.dense_basis == other.dense_basis
            && self.live_ref_sensitivity == other.live_ref_sensitivity
            && self.model_rule_witnesses == other.model_rule_witnesses
            && self.relation_only_provenance == other.relation_only_provenance
            && self.exact_object_delete_provenance == other.exact_object_delete_provenance
    }
}

impl Eq for Revision {}

/// Source-relative, borrowed authority for exact DELETE/UPDATE operands.
///
/// MAIN must supply an issuer-pinned physical cursor; this trait does not
/// certify its own implementation. A lookup failure is a hard rejection, never
/// a fallback to the retained semantic rows. Stable handles are logical,
/// independent of physical page IDs and physical relocation generations.
pub trait RelationMutationSource {
    fn source_revision(&self) -> RevisionId;

    fn row_at_handle(
        &self,
        relation: kernel_types::SemanticId,
        handle: kernel_types::StableRowHandle,
    ) -> Option<Vec<kernel_model::Value>>;
}

/// A source-certified relation transition waiting for one terminal publication.
/// Until finalization the candidate only retains the exact Carrier effect;
/// its source DatabaseState's relation root remains untouched. This is a
/// transaction-local intent, not another published relation authority.
#[derive(Debug)]
enum PendingRootedRelationPatch {
    Carrier {
        target_revision: RevisionId,
        source_count: usize,
        removed_positions: Vec<usize>,
        inserted: Vec<Arc<kernel_model::Carrier>>,
    },
    LegacyToCarrier {
        target_revision: RevisionId,
        source_count: usize,
        removed_positions: Vec<usize>,
        // Retain only the original shared source root and B1 identity metadata.
        // No source row or survivor Carrier payload is copied at staging.
        source_rows: kernel_model::SharedRelationRows,
        source_handles: Vec<kernel_types::StableRowHandle>,
        inserted: Vec<Arc<kernel_model::Carrier>>,
    },
}

/// Ephemeral *successor* model-rule reader for one source-certified relation
/// transition. No mutable FiniteModel, retained payload or second relation
/// catalog is constructed: unchanged relations use the issued source, touched
/// Carrier relations visit the exact survivor stream and inserted occurrences.
struct RootedSuccessorRuleCursor<'a> {
    source: &'a dyn RelationRuleSource,
    patches: &'a BTreeMap<kernel_types::SemanticId, PendingRootedRelationPatch>,
}

impl RelationRuleSource for RootedSuccessorRuleCursor<'_> {
    fn visit_rule_rows(
        &self,
        relation: kernel_types::SemanticId,
        visitor: &mut dyn FnMut(&[kernel_model::Value]) -> Result<(), RuleEvaluationError>,
    ) -> Result<(), RuleEvaluationError> {
        match self.patches.get(&relation) {
            None => self.source.visit_rule_rows(relation, visitor),
            Some(PendingRootedRelationPatch::LegacyToCarrier {
                source_count,
                removed_positions,
                source_rows,
                source_handles,
                inserted,
                ..
            }) => {
                let removed = removed_positions.iter().copied().collect::<BTreeSet<_>>();
                if removed.len() != removed_positions.len()
                    || removed
                        .iter()
                        .next_back()
                        .is_some_and(|last| *last >= *source_count)
                    || source_handles.len() != *source_count
                    || source_rows.len() != *source_count
                {
                    return Err(RuleEvaluationError::TypeMismatch);
                }
                let mut count = 0usize;
                self.source.visit_rule_rows(relation, &mut |row| {
                    let ordinal = count;
                    count = count
                        .checked_add(1)
                        .ok_or(RuleEvaluationError::TypeMismatch)?;
                    if source_handles.get(ordinal).is_none() {
                        return Err(RuleEvaluationError::TypeMismatch);
                    }
                    // A legacy source image must agree with the independent
                    // physical issuer; do not convert stale semantic rows.
                    if source_rows.get(ordinal).map(Vec::as_slice) != Some(row) {
                        return Err(RuleEvaluationError::TypeMismatch);
                    }
                    if removed.contains(&ordinal) {
                        Ok(())
                    } else {
                        visitor(row)
                    }
                })?;
                if count != *source_count {
                    return Err(RuleEvaluationError::TypeMismatch);
                }
                for carrier in inserted {
                    visitor(
                        carrier
                            .relation_row()
                            .ok_or(RuleEvaluationError::TypeMismatch)?,
                    )?;
                }
                Ok(())
            }
            Some(PendingRootedRelationPatch::Carrier {
                source_count,
                removed_positions,
                inserted,
                ..
            }) => {
                let removed = removed_positions.iter().copied().collect::<BTreeSet<_>>();
                if removed.len() != removed_positions.len()
                    || removed
                        .iter()
                        .next_back()
                        .is_some_and(|last| *last >= *source_count)
                {
                    return Err(RuleEvaluationError::TypeMismatch);
                }
                let mut count = 0usize;
                self.source.visit_rule_rows(relation, &mut |row| {
                    let ordinal = count;
                    count = count
                        .checked_add(1)
                        .ok_or(RuleEvaluationError::TypeMismatch)?;
                    if removed.contains(&ordinal) {
                        Ok(())
                    } else {
                        visitor(row)
                    }
                })?;
                // A forged or stale source row stream cannot silently produce
                // a different successor by shifting the physical ordinals.
                if count != *source_count {
                    return Err(RuleEvaluationError::TypeMismatch);
                }
                for carrier in inserted {
                    visitor(
                        carrier
                            .relation_row()
                            .ok_or(RuleEvaluationError::TypeMismatch)?,
                    )?;
                }
                Ok(())
            }
        }
    }
}

/// An exact, source-issued object relation mutation and its pinned B1 witness.
pub struct ObjectCarrierDelta539<'a> {
    pub relation: kernel_types::SemanticId,
    pub delta: &'a kernel_query::RelationDelta,
    pub witness: &'a kernel_query::RelationBaseWitness,
}

/// Source-bound Carrier/ownership proof without a retained full semantic state.
/// The transient full Revision compatibility target is constructed separately.
struct ObjectCarrierCertificate543 {
    source_revision: RevisionId,
    source_identity: Arc<()>,
    carrier_effect: Option<CarrierCommitEffect>,
    deltas: BTreeMap<kernel_types::SemanticId, kernel_query::RelationDelta>,
    source_advances: BTreeMap<kernel_types::SemanticId, kernel_query::RelationBaseDeltaAdvance>,
    successor_witnesses: BTreeMap<kernel_types::SemanticId, kernel_query::RelationBaseWitness>,
}

impl ObjectCarrierCertificate543 {
    pub fn successor_witnesses(
        &self,
    ) -> &BTreeMap<kernel_types::SemanticId, kernel_query::RelationBaseWitness> {
        &self.successor_witnesses
    }

    /// Derives exactly one successor from the staged Carrier receipts and typed
    /// object projection, retaining the original delete, scalar and lifecycle proofs.
    pub fn into_successor(
        self,
        state: DatabaseState,
        target_revision: RevisionId,
        source: &Revision,
        registry: &SemanticRegistry,
        removed_memberships: &[(kernel_types::SemanticId, kernel_types::EntityId)],
        removed_positions: &BTreeMap<kernel_types::SemanticId, Vec<usize>>,
        source_witnesses: &BTreeMap<kernel_types::SemanticId, &kernel_query::RelationBaseWitness>,
    ) -> Result<(Revision, Option<CertifiedMixedTransitionProof>), RevisionError> {
        let Self {
            source_revision,
            source_identity,
            carrier_effect,
            deltas,
            source_advances,
            ..
        } = self;
        if source_revision != source.id
            || !Arc::ptr_eq(&source_identity, &source.relation_only_provenance.identity)
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let deletion_only = !removed_memberships.is_empty()
            && deltas.values().all(|delta| delta.inserted.is_empty());
        if deletion_only {
            if let Some(effect) = carrier_effect {
                let (revision, proof) = Revision::build_exact_object_delete_successor(
                    target_revision,
                    source,
                    registry,
                    state,
                    removed_memberships,
                    &deltas,
                    removed_positions,
                    effect,
                )?;
                return Ok((revision, Some(proof.with_source_advances(source_advances))));
            }
        }

        let fast = Revision::build_certified_scalar_mixed_successor(
            target_revision,
            source,
            registry,
            &state,
            &deltas,
            source_witnesses,
            &source_advances,
        )?;
        let fast = fast.and_then(|revision| {
            let proof = CertifiedMixedTransitionProof::from_validated_scalar_mixed_successor(
                source,
                &revision,
                &deltas,
                carrier_effect.as_ref()?.clone(),
                source_witnesses,
                &source_advances,
            )?;
            Some((revision, proof))
        });
        let (revision, proof) = if let Some((revision, proof)) = fast {
            (revision, Some(proof))
        } else {
            (
                Revision::build_monotone_object_successor_with_source_witnesses(
                    target_revision,
                    source,
                    registry,
                    state,
                    source_witnesses,
                )?,
                None,
            )
        };
        let proof = proof.or_else(|| {
            carrier_effect.and_then(|effect| {
                CertifiedMixedTransitionProof::from_validated_append_only_object_successor(
                    source, &revision, &deltas, effect,
                )
            })
        });
        Ok((
            revision,
            proof.map(|proof| proof.with_source_advances(source_advances)),
        ))
    }
}

impl Revision {
    /// Stages exact relation Carrier effects against pinned Physical/B1 witnesses.
    fn stage_object_carriers539(
        &self,
        target_revision: RevisionId,
        registry: &SemanticRegistry,
        changes: &[ObjectCarrierDelta539<'_>],
    ) -> Result<(DatabaseState, ObjectCarrierCertificate543), RevisionError> {
        let mut candidate = self.relation_update_candidate();
        let mut deltas = BTreeMap::new();
        let mut source_advances = BTreeMap::new();
        let mut successor_witnesses = BTreeMap::new();
        for change in changes {
            if deltas.contains_key(&change.relation) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            let next = candidate.stage_relation_delta_carriers_with_receipt(
                change.relation,
                target_revision,
                change.delta,
                change.witness,
                registry,
            )?;
            successor_witnesses.insert(change.relation, next.successor().clone());
            source_advances.insert(change.relation, next);
            deltas.insert(change.relation, change.delta.clone());
        }
        let (state, carrier_effect) = candidate.into_state_and_carrier_effect(target_revision)?;
        Ok((
            state,
            ObjectCarrierCertificate543 {
                source_revision: self.id,
                source_identity: Arc::clone(&self.relation_only_provenance.identity),
                carrier_effect,
                deltas,
                source_advances,
                successor_witnesses,
            },
        ))
    }

    /// Derives the exact object successor from certified relation witnesses and
    /// a nonrelation projection. No full DatabaseState leaves the kernel.
    #[allow(clippy::too_many_arguments)]
    pub fn derive_object_successor542(
        &self,
        target_revision: RevisionId,
        registry: &SemanticRegistry,
        changes: &[ObjectCarrierDelta539<'_>],
        source_witnesses: &BTreeMap<kernel_types::SemanticId, &kernel_query::RelationBaseWitness>,
        removed_memberships: &[(kernel_types::SemanticId, kernel_types::EntityId)],
        owned_target_constraints: &[(kernel_types::SemanticId, kernel_types::EntityId)],
        project: impl FnOnce(kernel_model::ModelNonRelationMut<'_>) -> Result<(), RevisionError>,
    ) -> Result<(Self, Option<CertifiedMixedTransitionProof>), RevisionError> {
        let (mut state, certificate) =
            self.stage_object_carriers539(target_revision, registry, changes)?;
        for &(relation, target) in owned_target_constraints {
            let witness = certificate
                .successor_witnesses
                .get(&relation)
                .or_else(|| source_witnesses.get(&relation).copied())
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            if witness.historical_entity_occurrence_count(1, target) != 0 {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
        }
        let mut removed_positions = BTreeMap::<kernel_types::SemanticId, Vec<usize>>::new();
        if !removed_memberships.is_empty()
            && certificate
                .deltas
                .values()
                .all(|delta| delta.inserted.is_empty())
        {
            if let Some(effect) = certificate.carrier_effect.as_ref() {
                for mutation in effect.mutations() {
                    let Some(source) = mutation.source() else {
                        continue;
                    };
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        continue;
                    };
                    if source.revision != self.id {
                        return Err(RevisionError::InvalidRelationOnlyTransition);
                    }
                    let witness = source_witnesses
                        .get(&relation)
                        .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                    let position = witness
                        .logical_position_of_handle(source.occurrence)
                        .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                    removed_positions
                        .entry(relation)
                        .or_default()
                        .push(position);
                }
                for positions in removed_positions.values_mut() {
                    positions.sort_unstable();
                    positions.dedup();
                }
            }
        }
        project(state.non_relation_mut())?;
        certificate.into_successor(
            state,
            target_revision,
            self,
            registry,
            removed_memberships,
            &removed_positions,
            source_witnesses,
        )
    }
}

#[derive(Debug)]
pub struct RelationUpdateCandidate<'a> {
    source: &'a Revision,
    state: Cow<'a, DatabaseState>,
    touched_relations: BTreeSet<kernel_types::SemanticId>,
    validation_footprints: BTreeMap<kernel_types::SemanticId, RelationMutationFootprint>,
    model_rule_witnesses: Option<ModelRuleWitnessState>,
    delta_structurally_certified: BTreeSet<kernel_types::SemanticId>,
    live_ref_sensitivity: LiveRefSensitivityIndex,
    live_ref_recompile_relations: BTreeSet<kernel_types::SemanticId>,
    carrier_mutations: Option<Vec<CarrierMutation>>,
    // Source-rooted relation-only COMMIT stages exact effects here and
    // materializes the semantic compatibility image only at final build.
    pending_rooted_relation_patches: BTreeMap<kernel_types::SemanticId, PendingRootedRelationPatch>,
}

impl RelationUpdateCandidate<'_> {
    #[must_use]
    pub fn state(&self) -> &DatabaseState {
        &self.state
    }

    pub fn replace_relation_rows(
        &mut self,
        relation: kernel_types::SemanticId,
        rows: Vec<Vec<kernel_model::Value>>,
    ) {
        self.state.to_mut().model.relations.insert(relation, rows);
        self.touched_relations.insert(relation);
        self.validation_footprints
            .insert(relation, RelationMutationFootprint::full());
        self.model_rule_witnesses = None;
        self.live_ref_recompile_relations.insert(relation);
    }

    /// Migration integration path: installs one relation whose authoritative rows
    /// are the immutable Carrier occurrences themselves. Legacy row storage is not
    /// retained beside this root. Validation/rule/live-ref state is rebuilt from
    /// the Carrier-backed relation view during candidate publication.
    pub fn replace_relation_carriers(
        &mut self,
        relation: kernel_types::SemanticId,
        rows: Vec<Arc<kernel_model::Carrier>>,
    ) -> Result<(), RevisionError> {
        if !self
            .state
            .to_mut()
            .model
            .relations
            .insert_carriers(relation, rows)
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        self.touched_relations.insert(relation);
        self.validation_footprints
            .insert(relation, RelationMutationFootprint::full());
        self.model_rule_witnesses = None;
        self.live_ref_recompile_relations.insert(relation);
        Ok(())
    }

    /// Persistent Carrier-authority patch. This method intentionally refuses a
    /// legacy-owned relation rather than materializing/falling back to Vec<Value>.
    pub fn patch_relation_carriers(
        &mut self,
        relation: kernel_types::SemanticId,
        removed_positions: &[usize],
        inserted: Vec<Arc<kernel_model::Carrier>>,
    ) -> Result<(), RevisionError> {
        if !self
            .state
            .to_mut()
            .model
            .relations
            .patch_carriers_persistent(relation, removed_positions, inserted)
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        self.touched_relations.insert(relation);
        self.validation_footprints
            .entry(relation)
            .and_modify(|existing| *existing = RelationMutationFootprint::full())
            .or_insert_with(RelationMutationFootprint::full);
        self.model_rule_witnesses = None;
        self.live_ref_recompile_relations.insert(relation);
        Ok(())
    }

    #[allow(
        clippy::needless_pass_by_value,
        reason = "Carrier publication consumes owned candidate rows at this boundary."
    )]
    /// Source-relative Carrier row replacement used by typed/object updates after
    /// a relation has crossed the Carrier authority boundary. The physical
    /// occurrence handle is retained while the immutable payload is replaced at
    /// the target revision; no legacy row root is materialized.
    pub fn patch_relation_carrier_rows_with_footprint(
        &mut self,
        relation: kernel_types::SemanticId,
        target_revision: RevisionId,
        removed_positions: &[usize],
        inserted: Vec<Vec<kernel_model::Value>>,
        footprint: RelationMutationFootprint,
    ) -> Result<(), RevisionError> {
        if removed_positions.len() != inserted.len() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let rows = self
            .state
            .model
            .relations
            .get_shared(&relation)
            .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
        if !rows.is_carrier_owned() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }

        let mut removed = Vec::with_capacity(removed_positions.len());
        let mut carriers = Vec::with_capacity(inserted.len());
        for (position, row) in removed_positions.iter().copied().zip(inserted.iter()) {
            let carrier = rows
                .carrier_at(position)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            if carrier.owner() != kernel_model::CarrierOwner::Relation(relation) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            removed.push(
                carrier
                    .relation_row()
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?
                    .clone(),
            );
            carriers.push(Arc::new(kernel_model::Carrier::new_relation_occurrence(
                relation,
                Arc::new(row.clone()),
                target_revision,
                carrier.occurrence(),
                Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
            )));
        }

        if !self
            .state
            .to_mut()
            .model
            .relations
            .patch_carriers_persistent(relation, removed_positions, carriers)
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        if let Some(witnesses) = &self.model_rule_witnesses {
            self.model_rule_witnesses = match witnesses.apply_relation_delta(
                &self.source.schema_binding,
                relation,
                &footprint,
                &removed,
                &inserted,
            ) {
                Ok(next) => Some(next),
                Err(kernel_validation::RuleEvaluationError::Semantic) => None,
                Err(_) => {
                    return Err(RevisionError::InvalidTypedModel(
                        ValidationError::ModelRuleEvaluation,
                    ));
                }
            };
        }
        self.touched_relations.insert(relation);
        self.validation_footprints
            .entry(relation)
            .and_modify(|existing| {
                if *existing != footprint {
                    *existing = RelationMutationFootprint::full();
                }
            })
            .or_insert(footprint);
        self.live_ref_recompile_relations.insert(relation);
        Ok(())
    }

    pub fn patch_relation_rows(
        &mut self,
        relation: kernel_types::SemanticId,
        removed_positions: &[usize],
        inserted: Vec<Vec<kernel_model::Value>>,
    ) -> Result<(), RevisionError> {
        self.patch_relation_rows_with_footprint(
            relation,
            removed_positions,
            inserted,
            RelationMutationFootprint::full(),
        )
    }

    #[allow(
        clippy::needless_pass_by_value,
        reason = "Preserve the existing value-taking boundary contract."
    )]
    pub fn patch_relation_rows_with_footprint(
        &mut self,
        relation: kernel_types::SemanticId,
        removed_positions: &[usize],
        inserted: Vec<Vec<kernel_model::Value>>,
        footprint: RelationMutationFootprint,
    ) -> Result<(), RevisionError> {
        let removed = if removed_positions.is_empty() {
            Vec::new()
        } else {
            let rows = self
                .state
                .model
                .relations
                .get_shared(&relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            removed_positions
                .iter()
                .map(|position| {
                    rows.get(*position)
                        .cloned()
                        .ok_or(RevisionError::InvalidRelationOnlyTransition)
                })
                .collect::<Result<Vec<_>, _>>()?
        };
        if !self.state.to_mut().model.relations.patch_persistent(
            relation,
            removed_positions,
            inserted.clone(),
        ) {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        if let Some(witnesses) = &self.model_rule_witnesses {
            self.model_rule_witnesses = match witnesses.apply_relation_delta(
                &self.source.schema_binding,
                relation,
                &footprint,
                &removed,
                &inserted,
            ) {
                Ok(next) => Some(next),
                Err(kernel_validation::RuleEvaluationError::Semantic) => None,
                Err(_) => {
                    return Err(RevisionError::InvalidTypedModel(
                        ValidationError::ModelRuleEvaluation,
                    ));
                }
            };
        }
        self.touched_relations.insert(relation);
        self.validation_footprints
            .entry(relation)
            .and_modify(|existing| {
                if *existing != footprint {
                    *existing = RelationMutationFootprint::full();
                }
            })
            .or_insert(footprint);
        self.live_ref_recompile_relations.insert(relation);
        Ok(())
    }

    /// Stages one exact relation delta into Carrier-owned physical roots without
    /// validating the endpoint against the source lifecycle. This is the full-
    /// revision construction seam for object transitions whose inserted rows may
    /// reference entities created by the same transition. The caller must finish
    /// by rebuilding a full Revision, which validates the staged rows against the
    /// target lifecycle and type extents.
    #[allow(
        clippy::too_many_lines,
        reason = "Keep exact witness advancement, Carrier publication, and migration cut-over atomic."
    )]
    pub fn stage_relation_delta_carriers_with_witness(
        &mut self,
        relation: kernel_types::SemanticId,
        target_revision: RevisionId,
        delta: &kernel_query::RelationDelta,
        witness: &kernel_query::RelationBaseWitness,
        registry: &SemanticRegistry,
    ) -> Result<kernel_query::RelationBaseWitness, RevisionError> {
        self.stage_relation_delta_carriers_with_receipt(
            relation,
            target_revision,
            delta,
            witness,
            registry,
        )
        .map(kernel_query::RelationBaseDeltaAdvance::into_successor)
    }

    pub fn stage_relation_delta_carriers_with_receipt(
        &mut self,
        relation: kernel_types::SemanticId,
        target_revision: RevisionId,
        delta: &kernel_query::RelationDelta,
        witness: &kernel_query::RelationBaseWitness,
        registry: &SemanticRegistry,
    ) -> Result<kernel_query::RelationBaseDeltaAdvance, RevisionError> {
        if witness.revision() != self.source.id
            || witness.relation() != relation
            || witness.semantic_context() != self.source.schema_binding.as_ref()
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let advance = witness
            .advance_with_source_positions(target_revision, delta, registry)
            .map_err(|_| RevisionError::InvalidRelationOnlyTransition)?;
        let source_rows = self
            .state
            .model
            .relations
            .get_shared(&relation)
            .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
        if witness.occurrence_count() != source_rows.len() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }

        let inserted = delta
            .inserted
            .iter()
            .zip(advance.inserted_handles())
            .map(|(row, handle)| {
                Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row.clone()),
                    target_revision,
                    *handle,
                    Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
                ))
            })
            .collect::<Vec<_>>();

        let carrier_mutations = if source_rows.is_carrier_owned() {
            let mut mutations = Vec::with_capacity(
                advance
                    .removed_positions()
                    .len()
                    .saturating_add(inserted.len()),
            );
            for &position in advance.removed_positions() {
                let carrier = source_rows
                    .carrier_at(position)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                mutations.push(CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        self.source.id,
                        kernel_model::CarrierOwner::Relation(relation),
                        carrier.occurrence(),
                    ),
                    old: Arc::clone(carrier),
                });
            }
            mutations.extend(
                inserted
                    .iter()
                    .cloned()
                    .map(|new| CarrierMutation::Create { new }),
            );
            Some(mutations)
        } else {
            None
        };

        if source_rows.is_carrier_owned() {
            for &handle in advance.removed_handles() {
                let position = witness
                    .logical_position_of_handle(handle)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                let carrier = source_rows
                    .carrier_at(position)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                if carrier.owner() != kernel_model::CarrierOwner::Relation(relation)
                    || carrier.occurrence() != handle
                {
                    return Err(RevisionError::InvalidRelationOnlyTransition);
                }
            }
            self.patch_relation_carriers(relation, advance.removed_positions(), inserted)?;
        } else {
            let source_handles = witness.occurrence_handles_in_logical_order();
            let removed = advance
                .removed_positions()
                .iter()
                .copied()
                .collect::<BTreeSet<_>>();
            let mut carriers = Vec::with_capacity(
                source_rows
                    .len()
                    .saturating_sub(removed.len())
                    .saturating_add(inserted.len()),
            );
            for (position, (row, handle)) in
                source_rows.iter().zip(source_handles.iter()).enumerate()
            {
                if removed.contains(&position) {
                    continue;
                }
                carriers.push(Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row.clone()),
                    self.source.id,
                    *handle,
                    Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
                )));
            }
            carriers.extend(inserted);
            self.replace_relation_carriers(relation, carriers)?;
        }
        match (&mut self.carrier_mutations, carrier_mutations) {
            (Some(all), Some(mutations)) => all.extend(mutations),
            (_, None) => self.carrier_mutations = None,
            (None, Some(_)) => {}
        }
        Ok(advance)
    }

    /// Consumes a staged Carrier endpoint for a subsequent full Revision build.
    /// No partially validated `RelationUpdateCandidate` can escape this boundary.
    #[must_use]
    pub fn into_state_for_full_rebuild(self) -> Result<DatabaseState, RevisionError> {
        if !self.pending_rooted_relation_patches.is_empty() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        Ok(self.state.into_owned())
    }

    #[must_use]
    pub fn into_state_and_carrier_effect(
        self,
        target_revision: RevisionId,
    ) -> Result<(DatabaseState, Option<CarrierCommitEffect>), RevisionError> {
        if !self.pending_rooted_relation_patches.is_empty() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let effect = self
            .carrier_mutations
            .map(|mutations| CarrierCommitEffect::new(self.source.id, target_revision, mutations));
        Ok((self.state.into_owned(), effect))
    }

    /// Applies one exact semantic relation delta against the Γ-canonical
    /// support witness of this source revision. Removals resolve to persistent
    /// logical ordinals in O(delta log N); inserted rows alone pay structural
    /// type/rule validation.
    #[allow(
        clippy::too_many_lines,
        reason = "Keep witness advancement, Carrier publication, and validation bookkeeping atomic."
    )]
    pub fn patch_relation_delta_with_witness(
        &mut self,
        relation: kernel_types::SemanticId,
        target_revision: RevisionId,
        delta: &kernel_query::RelationDelta,
        witness: &kernel_query::RelationBaseWitness,
        footprint: RelationMutationFootprint,
        registry: &SemanticRegistry,
    ) -> Result<kernel_query::RelationBaseWitness, RevisionError> {
        self.patch_relation_delta_with_witness_advance(
            relation,
            target_revision,
            delta,
            witness,
            footprint,
            registry,
        )
        .map(kernel_query::RelationBaseDeltaAdvance::into_successor)
    }

    /// Applies one exact semantic relation delta and retains the already-resolved
    /// source occurrence positions/handles together with the successor witness.
    ///
    /// Runtime transition formation uses this stronger form so downstream physical
    /// and publication layers consume one certified transition artifact instead of
    /// resolving the same source-relative delta a second time.
    /// RND-STAGE: `logical support witness -> type/ref validity -> Carrier row patch
    /// -> metadata`. Measured breakdown is emitted by RND_REV_PATCH_STAGE when enabled.
    /// RND-PROFILE 20k instrumented: total 18.00 us, witness 16.15,
    /// validation 0.38, Carrier patch 1.25, metadata 0.18 (logging perturbs).
    /// CONT24 BLOCK-DECISION / revision mutation interface.
    /// MUST KEEP: typed relation validity, live-reference sensitivity,
    /// per-occurrence Carrier payload, stable identity, snapshot correctness.
    /// IMPLEMENTATION CHOICE: a single certified occurrence transition receipt
    /// may satisfy witness advance and Carrier intent together. Do not remove
    /// validation or equate semantic IDs with physical allocator IDs.
    /// CONT23 20k instrumented validation ~0.38 us, Carrier patch ~1.25 us;
    /// these are perturbed profile medians, not a projected optimization gain.
    pub fn patch_relation_delta_with_witness_advance(
        &mut self,
        relation: kernel_types::SemanticId,
        target_revision: RevisionId,
        delta: &kernel_query::RelationDelta,
        witness: &kernel_query::RelationBaseWitness,
        footprint: RelationMutationFootprint,
        registry: &SemanticRegistry,
    ) -> Result<kernel_query::RelationBaseDeltaAdvance, RevisionError> {
        self.patch_relation_delta_with_source_impl(
            relation,
            target_revision,
            delta,
            witness,
            footprint,
            registry,
            None,
        )
    }

    /// Production relation mutation: the source root issues values for every
    /// removed stable handle. The old semantic state cannot authorize a
    /// mutation when it disagrees with the pinned physical authority.
    pub fn patch_relation_delta_from_source(
        &mut self,
        relation: kernel_types::SemanticId,
        target_revision: RevisionId,
        delta: &kernel_query::RelationDelta,
        witness: &kernel_query::RelationBaseWitness,
        footprint: RelationMutationFootprint,
        registry: &SemanticRegistry,
        source: &impl RelationMutationSource,
    ) -> Result<kernel_query::RelationBaseDeltaAdvance, RevisionError> {
        if source.source_revision() != self.source.id {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        self.patch_relation_delta_with_source_impl(
            relation,
            target_revision,
            delta,
            witness,
            footprint,
            registry,
            Some(source),
        )
    }

    fn patch_relation_delta_with_source_impl(
        &mut self,
        relation: kernel_types::SemanticId,
        target_revision: RevisionId,
        delta: &kernel_query::RelationDelta,
        witness: &kernel_query::RelationBaseWitness,
        footprint: RelationMutationFootprint,
        registry: &SemanticRegistry,
        physical_source: Option<&dyn RelationMutationSource>,
    ) -> Result<kernel_query::RelationBaseDeltaAdvance, RevisionError> {
        let rnd_enabled = std::env::var_os("CFMD_PASS653_PROFILE").is_some();
        let rnd_started = rnd_enabled.then(std::time::Instant::now);
        if witness.relation() != relation
            || witness.semantic_context() != self.source.schema_binding.as_ref()
            || (physical_source.is_some() && self.touched_relations.contains(&relation))
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let advance = witness
            .advance_batched_source_native(target_revision, delta, registry)
            .map_err(|_| RevisionError::InvalidRelationOnlyTransition)?;
        let rnd_witness_us = rnd_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
        let rnd_validate_started = rnd_enabled.then(std::time::Instant::now);
        validate_relation_delta_insertions_rowless_with_extents(
            &self.source.schema_binding,
            registry,
            &self.source.dense_basis.type_extents,
            relation,
            &delta.inserted,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        let next_live_ref_sensitivity = self
            .live_ref_sensitivity
            .with_relation_delta(
                relation,
                advance.removed_positions(),
                &delta.inserted,
                &self.source.dense_basis.entities,
            )
            .ok_or(RevisionError::InvalidRelationOnlyTransition)?;

        let source_rows = self
            .state
            .model
            .relations
            .get_shared(&relation)
            .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
        if witness.occurrence_count() != source_rows.len() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        // Compare the old exact payload with its root-issued physical source
        // at each removed stable occurrence. This is O(delta) random lookups;
        // an unchanged source leaf is admitted by the current root, not by its
        // older creation epoch. No untrusted semantic-row fallback is allowed.
        if let Some(physical) = physical_source {
            let removed_positions = advance
                .removed_positions()
                .iter()
                .copied()
                .collect::<BTreeSet<_>>();
            if removed_positions.len() != advance.removed_handles().len() {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            for &handle in advance.removed_handles() {
                let position = witness
                    .logical_position_of_handle(handle)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                if !removed_positions.contains(&position) {
                    return Err(RevisionError::InvalidRelationOnlyTransition);
                }
                let actual = physical
                    .row_at_handle(relation, handle)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                let semantic = source_rows
                    .get(position)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                if actual != *semantic {
                    return Err(RevisionError::InvalidRelationOnlyTransition);
                }
            }
        }

        let rnd_validate_us = rnd_validate_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
        let rnd_patch_started = rnd_enabled.then(std::time::Instant::now);
        let inserted = delta
            .inserted
            .iter()
            .zip(advance.inserted_handles())
            .map(|(row, handle)| {
                Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row.clone()),
                    target_revision,
                    *handle,
                    Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
                ))
            })
            .collect::<Vec<_>>();

        let carrier_mutations = if source_rows.is_carrier_owned() {
            let mut mutations = Vec::with_capacity(
                advance
                    .removed_positions()
                    .len()
                    .saturating_add(inserted.len()),
            );
            for &position in advance.removed_positions() {
                let carrier = source_rows
                    .carrier_at(position)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                mutations.push(CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        self.source.id,
                        kernel_model::CarrierOwner::Relation(relation),
                        carrier.occurrence(),
                    ),
                    old: Arc::clone(carrier),
                });
            }
            mutations.extend(
                inserted
                    .iter()
                    .cloned()
                    .map(|new| CarrierMutation::Create { new }),
            );
            Some(mutations)
        } else {
            None
        };

        if source_rows.is_carrier_owned() {
            for &handle in advance.removed_handles() {
                let position = witness
                    .logical_position_of_handle(handle)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                let carrier = source_rows
                    .carrier_at(position)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                if carrier.owner() != kernel_model::CarrierOwner::Relation(relation)
                    || carrier.occurrence() != handle
                {
                    return Err(RevisionError::InvalidRelationOnlyTransition);
                }
            }
            if physical_source.is_some() {
                self.pending_rooted_relation_patches.insert(
                    relation,
                    PendingRootedRelationPatch::Carrier {
                        target_revision,
                        source_count: source_rows.len(),
                        removed_positions: advance.removed_positions().to_vec(),
                        inserted,
                    },
                );
            } else {
                self.patch_relation_carriers(relation, advance.removed_positions(), inserted)?;
            }
        } else {
            let source_handles = witness.occurrence_handles_in_logical_order();
            if physical_source.is_some() {
                // An O(N) array of logical identities is enough; do not clone
                // any surviving row or manufacture a second Carrier world.
                self.pending_rooted_relation_patches.insert(
                    relation,
                    PendingRootedRelationPatch::LegacyToCarrier {
                        target_revision,
                        source_count: source_rows.len(),
                        removed_positions: advance.removed_positions().to_vec(),
                        source_rows: source_rows.clone(),
                        source_handles,
                        inserted,
                    },
                );
            } else {
                let removed = advance
                    .removed_positions()
                    .iter()
                    .copied()
                    .collect::<BTreeSet<_>>();
                let mut carriers = Vec::with_capacity(
                    source_rows
                        .len()
                        .saturating_sub(removed.len())
                        .saturating_add(inserted.len()),
                );
                for (position, (row, handle)) in
                    source_rows.iter().zip(source_handles.iter()).enumerate()
                {
                    if !removed.contains(&position) {
                        carriers.push(Arc::new(kernel_model::Carrier::new_relation_occurrence(
                            relation,
                            Arc::new(row.clone()),
                            self.source.id,
                            *handle,
                            Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
                        )));
                    }
                }
                carriers.extend(inserted);
                self.replace_relation_carriers(relation, carriers)?;
            }
        }
        if physical_source.is_some() {
            self.touched_relations.insert(relation);
            // Since the candidate state is unchanged during staging, the
            // witness must be rebuilt from the committed successor at build.
            self.model_rule_witnesses = None;
        }
        let rnd_patch_us = rnd_patch_started.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1e6);
        let rnd_metadata_started = rnd_enabled.then(std::time::Instant::now);
        match (&mut self.carrier_mutations, carrier_mutations) {
            (Some(all), Some(mutations)) => all.extend(mutations),
            (_, None) => self.carrier_mutations = None,
            (None, Some(_)) => {}
        }

        self.live_ref_sensitivity = next_live_ref_sensitivity;
        self.live_ref_recompile_relations.remove(&relation);
        self.delta_structurally_certified.insert(relation);
        self.validation_footprints
            .entry(relation)
            .and_modify(|existing| {
                if *existing != footprint {
                    *existing = RelationMutationFootprint::full();
                }
            })
            .or_insert(footprint);
        if rnd_enabled {
            eprintln!(
                "RND_REV_PATCH_STAGE|witness_us={rnd_witness_us:.3}|validate_us={rnd_validate_us:.3}|carrier_patch_us={rnd_patch_us:.3}|metadata_us={:.3}|total_us={:.3}",
                rnd_metadata_started
                    .expect("profile timer")
                    .elapsed()
                    .as_secs_f64()
                    * 1e6,
                rnd_started.expect("profile timer").elapsed().as_secs_f64() * 1e6
            );
        }
        Ok(advance)
    }

    /// Certify compiled Γ/M rules from the source-issued *successor* row
    /// stream before constructing any compatibility FiniteModel image. The
    /// producer must independently pin the physical source epoch and layout.
    /// This is a transaction-local certificate, not an alternate row owner.
    pub fn certify_pending_rooted_rules_from_source(
        &mut self,
        target_revision: RevisionId,
        registry: &SemanticRegistry,
        source: &(impl RelationMutationSource + RelationRuleSource),
    ) -> Result<(), RevisionError> {
        if source.source_revision() != self.source.id
            || self.pending_rooted_relation_patches.is_empty()
            || self.pending_rooted_relation_patches.len() != self.touched_relations.len()
            || !self
                .pending_rooted_relation_patches
                .iter()
                .all(|(relation, patch)| {
                    self.touched_relations.contains(relation)
                        && match patch {
                            PendingRootedRelationPatch::Carrier {
                                target_revision: id,
                                ..
                            }
                            | PendingRootedRelationPatch::LegacyToCarrier {
                                target_revision: id,
                                ..
                            } => *id == target_revision,
                        }
                })
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let schema = self.source.project_schema(registry)?;
        let view = RootedSuccessorRuleCursor {
            source,
            patches: &self.pending_rooted_relation_patches,
        };
        // Registered rules may be empty or may not read this relation at all.
        // Source parity for a legacy conversion is unconditional: otherwise a
        // stale survivor could escape when no model rule visits its rows.
        for (&relation, patch) in &self.pending_rooted_relation_patches {
            if matches!(patch, PendingRootedRelationPatch::LegacyToCarrier { .. }) {
                view.visit_rule_rows(relation, &mut |_| Ok(()))
                    .map_err(|_| RevisionError::InvalidRelationOnlyTransition)?;
            }
        }
        let witnesses = ModelRuleWitnessState::build_from_source(schema.context(), registry, &view)
            .map_err(|_| RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation))?;
        validate_model_rule_witnesses_for_relation_mutations(
            schema.context(),
            &witnesses,
            &self.validation_footprints,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        self.model_rule_witnesses = Some(witnesses);
        Ok(())
    }

    pub fn build(
        self,
        id: RevisionId,
        registry: &SemanticRegistry,
    ) -> Result<Revision, RevisionError> {
        self.build_with_carrier_effect(id, registry)
            .map(|(revision, _)| revision)
    }

    /// Builds the certified successor Revision while preserving the exact
    /// Carrier transition already formed during relation patching.
    /// RND-PROFILE 20k singleton: final build ~1.13 us median (external derive span).
    /// Includes rule witness/context validation and constructing certified Revision.
    pub fn build_with_carrier_effect(
        self,
        id: RevisionId,
        registry: &SemanticRegistry,
    ) -> Result<(Revision, Option<CarrierCommitEffect>), RevisionError> {
        self.build_with_carrier_effect_impl(id, registry, None)
    }

    /// Publication compatibility adapter: rebuild legacy Carrier rows only
    /// from the source-issued physical cursor after the rooted transaction's
    /// Γ/M successor has been certified. Source payloads are not retained by
    /// the transaction's staging owner.
    pub fn build_with_carrier_effect_from_source(
        self,
        id: RevisionId,
        registry: &SemanticRegistry,
        source: &(impl RelationRuleSource + RelationMutationSource),
    ) -> Result<(Revision, Option<CarrierCommitEffect>), RevisionError> {
        // A reader with identical rows but a foreign source epoch cannot
        // authorize final publication of a staged source-relative transition.
        if source.source_revision() != self.source.id {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        self.build_with_carrier_effect_impl(id, registry, Some(source))
    }

    /// Completes a source-issued relation-only transition without ever building
    /// the terminal compatibility relation catalog. The returned candidate is
    /// not publishable until the physical root and durable head are admitted.
    pub fn build_rowless_with_carrier_effect_from_source(
        mut self,
        id: RevisionId,
        registry: &SemanticRegistry,
        source: &(impl RelationRuleSource + RelationMutationSource),
    ) -> Result<(RowlessRevisionCandidate, Option<CarrierCommitEffect>), RevisionError> {
        if source.source_revision() != self.source.id
            || id == self.source.id
            || self.pending_rooted_relation_patches.is_empty()
            || self.pending_rooted_relation_patches.len() != self.touched_relations.len()
            || self.delta_structurally_certified != self.touched_relations
            || !self.live_ref_recompile_relations.is_empty()
            || !matches!(&self.state, Cow::Borrowed(_))
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        for &relation in self.pending_rooted_relation_patches.keys() {
            let semantic_rows = self
                .source
                .state
                .model
                .relations
                .get_shared(&relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            let mut count = 0usize;
            source
                .visit_rule_rows(relation, &mut |row| {
                    let expected = semantic_rows
                        .get(count)
                        .ok_or(RuleEvaluationError::TypeMismatch)?;
                    if expected.as_slice() != row {
                        return Err(RuleEvaluationError::TypeMismatch);
                    }
                    count = count
                        .checked_add(1)
                        .ok_or(RuleEvaluationError::TypeMismatch)?;
                    Ok(())
                })
                .map_err(|_| RevisionError::InvalidRelationOnlyTransition)?;
            if count != semantic_rows.len() {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
        }
        self.certify_pending_rooted_rules_from_source(id, registry, source)?;
        let model_rule_witnesses = self
            .model_rule_witnesses
            .take()
            .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
        let schema_binding = SchemaBinding::certify_source_or_new(
            Some(&self.source.schema_binding),
            self.source.schema_binding.context(),
            registry,
        )
        .map_err(RevisionError::from_schema_authority_error)?;
        let carrier_effect = self
            .carrier_mutations
            .take()
            .map(|mutations| CarrierCommitEffect::new(self.source.id, id, mutations));
        let rowless = RowlessRevisionCandidate {
            id,
            schema_binding,
            non_relation_state: self.state.into_owned().into_non_relation_state(),
            dense_basis: Arc::clone(&self.source.dense_basis),
            live_ref_sensitivity: self.live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance: RelationOnlyProvenance::derived(
                &self.source.relation_only_provenance,
                self.touched_relations,
            ),
            exact_object_delete_provenance: None,
        };
        Ok((rowless, carrier_effect))
    }

    fn build_with_carrier_effect_impl(
        mut self,
        id: RevisionId,
        registry: &SemanticRegistry,
        rooted_source: Option<&dyn RelationRuleSource>,
    ) -> Result<(Revision, Option<CarrierCommitEffect>), RevisionError> {
        let carrier_mutations = self.carrier_mutations.take();
        // The only compatibility materialization point for a root-issued
        // transaction. No intermediate candidate row-world was mutated.
        for (relation, patch) in std::mem::take(&mut self.pending_rooted_relation_patches) {
            let applied = match patch {
                PendingRootedRelationPatch::Carrier {
                    target_revision,
                    source_count: _,
                    removed_positions,
                    inserted,
                } => {
                    if target_revision != id {
                        return Err(RevisionError::InvalidRelationOnlyTransition);
                    }
                    self.state
                        .to_mut()
                        .model
                        .relations
                        .patch_carriers_persistent(relation, &removed_positions, inserted)
                }
                PendingRootedRelationPatch::LegacyToCarrier {
                    target_revision,
                    source_count,
                    removed_positions,
                    source_rows,
                    source_handles,
                    inserted,
                } => {
                    if target_revision != id
                        || source_handles.len() != source_count
                        || source_rows.len() != source_count
                    {
                        return Err(RevisionError::InvalidRelationOnlyTransition);
                    }
                    let source =
                        rooted_source.ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                    let removed = removed_positions.iter().copied().collect::<BTreeSet<_>>();
                    if removed.len() != removed_positions.len()
                        || removed
                            .iter()
                            .next_back()
                            .is_some_and(|last| *last >= source_count)
                    {
                        return Err(RevisionError::InvalidRelationOnlyTransition);
                    }
                    let mut carriers = Vec::with_capacity(
                        source_count
                            .saturating_sub(removed.len())
                            .saturating_add(inserted.len()),
                    );
                    let mut position = 0usize;
                    source
                        .visit_rule_rows(relation, &mut |row| {
                            let ordinal = position;
                            position = position
                                .checked_add(1)
                                .ok_or(RuleEvaluationError::TypeMismatch)?;
                            let handle = source_handles
                                .get(ordinal)
                                .ok_or(RuleEvaluationError::TypeMismatch)?;
                            if source_rows.get(ordinal).map(Vec::as_slice) != Some(row) {
                                return Err(RuleEvaluationError::TypeMismatch);
                            }
                            if !removed.contains(&ordinal) {
                                carriers.push(Arc::new(
                                    kernel_model::Carrier::new_relation_occurrence(
                                        relation,
                                        Arc::new(row.to_vec()),
                                        self.source.id,
                                        *handle,
                                        Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
                                    ),
                                ));
                            }
                            Ok(())
                        })
                        .map_err(|_| RevisionError::InvalidRelationOnlyTransition)?;
                    if position != source_count {
                        return Err(RevisionError::InvalidRelationOnlyTransition);
                    }
                    carriers.extend(inserted);
                    self.state
                        .to_mut()
                        .model
                        .relations
                        .insert_carriers(relation, carriers)
                }
            };
            if !applied {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
        }
        let source_revision = self.source.id;
        let schema_projection = self.source.project_schema(registry)?;
        let context = schema_projection.context();
        let live = &self.source.state.lifecycle.entities;
        for relation in self
            .touched_relations
            .difference(&self.delta_structurally_certified)
        {
            let has_dangling =
                self.state
                    .model
                    .relations
                    .get_shared(relation)
                    .is_some_and(|rows| {
                        rows.iter().any(|row| {
                            row.iter()
                                .any(|value| value.first_dangling_live_ref(live).is_some())
                        })
                    });
            if has_dangling {
                let filtered = self
                    .state
                    .model
                    .relations
                    .get_shared(relation)
                    .expect("relation checked above")
                    .iter()
                    .filter(|row| {
                        row.iter()
                            .all(|value| value.first_dangling_live_ref(live).is_none())
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                self.state
                    .to_mut()
                    .model
                    .relations
                    .insert(*relation, filtered);
            }
        }
        let full_structural_relations = self
            .touched_relations
            .difference(&self.delta_structurally_certified)
            .copied()
            .collect::<BTreeSet<_>>();
        if !full_structural_relations.is_empty() {
            validate_relations_structural_with_extents_selective(
                context,
                registry,
                &self.state,
                &self.source.dense_basis.type_extents,
                &full_structural_relations,
            )
            .map_err(RevisionError::InvalidTypedModel)?;
        }
        let model_rule_witnesses = match self.model_rule_witnesses {
            Some(witnesses) => witnesses,
            None => ModelRuleWitnessState::build_projected(&schema_projection, &self.state)
                .map_err(|_| {
                    RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
                })?,
        };
        validate_model_rule_witnesses_for_relation_mutations(
            context,
            &model_rule_witnesses,
            &self.validation_footprints,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        let live_ref_sensitivity = if self.live_ref_recompile_relations.is_empty() {
            self.live_ref_sensitivity
        } else {
            self.live_ref_sensitivity.with_relations_recompiled(
                &self.state.model,
                &self.source.dense_basis.entities,
                &self.live_ref_recompile_relations,
            )
        };
        let revision = Revision {
            id,
            schema_binding: SchemaBinding::certify_source_or_new(
                Some(&self.source.schema_binding),
                self.source.schema_binding.context(),
                registry,
            )
            .map_err(RevisionError::from_schema_authority_error)?,
            state: self.state.into_owned(),
            dense_basis: Arc::clone(&self.source.dense_basis),
            live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance: RelationOnlyProvenance::derived(
                &self.source.relation_only_provenance,
                self.touched_relations,
            ),
            exact_object_delete_provenance: None,
        };
        let carrier_effect = carrier_mutations
            .map(|mutations| CarrierCommitEffect::new(source_revision, id, mutations));
        Ok((revision, carrier_effect))
    }
}

impl RevisionError {
    fn from_schema_authority_error(error: SchemaAuthorityError) -> Self {
        match error {
            SchemaAuthorityError::InvalidContext(error) => {
                Self::InvalidModel(ModelError::InvalidSemanticContext(error))
            }
            SchemaAuthorityError::InvalidRegistry(error) => Self::InvalidSemantics(error),
        }
    }
}

impl Revision {
    #[must_use]
    pub fn schema_binding(&self) -> &SchemaBinding {
        &self.schema_binding
    }

    pub fn project_schema<'a>(
        &'a self,
        registry: &'a SemanticRegistry,
    ) -> Result<SchemaProjection<'a>, RevisionError> {
        self.schema_binding
            .project(registry)
            .map_err(RevisionError::InvalidSemantics)
    }

    fn validate_source_epoch(&self, registry: &SemanticRegistry) -> Result<(), RevisionError> {
        self.project_schema(registry).map(|_| ())
    }

    /// Binds one already-validated logical relation to the Carrier occurrence
    /// identity owned by its exact base witness without creating a new semantic
    /// revision. This is a runtime-admission representation cut: row values,
    /// schema, lifecycle, validation witnesses, and revision identity remain
    /// unchanged while the retained relation root becomes Carrier-owned.
    pub fn bind_relation_carrier_authority(
        &mut self,
        witness: &kernel_query::RelationBaseWitness,
    ) -> Result<(), RevisionError> {
        let relation = witness.relation();
        if witness.revision() != self.id
            || witness.semantic_context() != self.schema_binding.as_ref()
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let rows = self
            .state
            .model
            .relations
            .get_shared(&relation)
            .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
        if rows.len() != witness.occurrence_count() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let handles = witness.occurrence_handles_in_logical_order();
        if rows.is_carrier_owned() {
            let actual_handles = (0..rows.len())
                .map(|position| {
                    rows.carrier_at(position)
                        .filter(|carrier| {
                            carrier.owner() == kernel_model::CarrierOwner::Relation(relation)
                        })
                        .map(|carrier| carrier.occurrence())
                        .ok_or(RevisionError::InvalidRelationOnlyTransition)
                })
                .collect::<Result<Vec<_>, _>>()?;
            return (actual_handles == handles)
                .then_some(())
                .ok_or(RevisionError::InvalidRelationOnlyTransition);
        }

        let carriers = rows
            .iter()
            .zip(handles)
            .map(|(row, occurrence)| {
                Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row.clone()),
                    self.id,
                    occurrence,
                    Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
                ))
            })
            .collect::<Vec<_>>();
        if !self
            .state
            .model
            .relations
            .insert_carriers(relation, carriers)
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        Ok(())
    }

    /// Preserve the source-issued Carrier identity for logically untouched
    /// relations when a validated full target was built from materialized rows.
    /// This is a representation-only transfer: no row payload or witness is
    /// rebuilt, and a differing target relation is never admitted.
    pub fn inherit_unchanged_relation_carriers_from_source(
        &mut self,
        source: &Self,
        touched: &BTreeSet<kernel_types::SemanticId>,
    ) -> Result<(), RevisionError> {
        if self.id <= source.id || self.semantic_context() != source.semantic_context() {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        for definition in source.semantic_context().schema.relations() {
            let relation = definition.id;
            if touched.contains(&relation) {
                continue;
            }
            let Some(previous) = source.state.model.relations.get_shared(&relation) else {
                continue;
            };
            if !previous.is_carrier_owned() {
                continue;
            }
            let current = self
                .state
                .model
                .relations
                .get_shared(&relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            if previous.len() != current.len() {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            if previous.shares_storage_with(current) {
                continue;
            }
            if previous.iter().zip(current.iter()).any(|(a, b)| a != b) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            if current.is_carrier_owned()
                && (0..current.len())
                    .any(|rank| previous.carrier_at(rank) != current.carrier_at(rank))
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            if (0..previous.len()).any(|rank| {
                previous.carrier_at(rank).is_none_or(|carrier| {
                    carrier.owner() != kernel_model::CarrierOwner::Relation(relation)
                        || carrier.source_revision() > source.id
                })
            }) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            self.state
                .model
                .relations
                .insert_shared(relation, previous.clone());
        }
        Ok(())
    }

    /// Reuses source-issued immutable Carrier payloads for modified relations.
    /// The B1 removal ranks and Carrier effect must come from the same pinned
    /// source/target physical transition. A materialized target is admitted
    /// only after exact ordered row parity against the patched Carrier root.
    pub fn inherit_touched_relation_carriers_from_source(
        &mut self,
        source: &Self,
        removed_logical: &BTreeMap<kernel_types::SemanticId, Vec<usize>>,
        effect: &CarrierCommitEffect,
    ) -> Result<(), RevisionError> {
        if self.id <= source.id
            || self.semantic_context() != source.semantic_context()
            || effect.source_revision() != source.id
            || effect.target_revision() != self.id
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }

        let mut pending = Vec::new();
        for (&relation, removed_positions) in removed_logical {
            let previous = source
                .state
                .model
                .relations
                .get_shared(&relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            if !previous.is_carrier_owned() {
                continue;
            }
            let current = self
                .state
                .model
                .relations
                .get_shared(&relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            let mut removed_handles = Vec::new();
            let mut inserted = Vec::new();
            for mutation in effect.mutations() {
                if mutation.owner() != kernel_model::CarrierOwner::Relation(relation) {
                    continue;
                }
                if let Some(source_handle) = mutation.source() {
                    if source_handle.revision != source.id
                        || source_handle.owner != kernel_model::CarrierOwner::Relation(relation)
                    {
                        return Err(RevisionError::InvalidRelationOnlyTransition);
                    }
                    let rank = previous
                        .carrier_rank_in_order(source_handle.occurrence)
                        .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                    let actual = previous
                        .carrier_at(rank)
                        .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
                    if mutation.previous() != Some(actual) || actual.source_revision() > source.id {
                        return Err(RevisionError::InvalidRelationOnlyTransition);
                    }
                    removed_handles.push(rank);
                }
                if let Some(new) = mutation.replacement() {
                    if new.owner() != kernel_model::CarrierOwner::Relation(relation)
                        || new.source_revision() != self.id
                        || new.relation_row().is_none()
                    {
                        return Err(RevisionError::InvalidRelationOnlyTransition);
                    }
                    inserted.push(Arc::clone(new));
                }
            }
            removed_handles.sort_unstable();
            if removed_handles != *removed_positions
                || inserted
                    .windows(2)
                    .any(|pair| pair[0].occurrence() >= pair[1].occurrence())
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            let patched = if removed_positions.is_empty() && inserted.is_empty() {
                previous.clone()
            } else {
                previous
                    .patch_carriers_persistent(relation, removed_positions, inserted)
                    .ok_or(RevisionError::InvalidRelationOnlyTransition)?
            };
            if patched.len() != current.len()
                || patched
                    .iter()
                    .zip(current.iter())
                    .any(|(left, right)| left != right)
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            if current.is_carrier_owned()
                && (0..current.len())
                    .any(|rank| patched.carrier_at(rank) != current.carrier_at(rank))
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            pending.push((relation, patched));
        }
        for (relation, rows) in pending {
            self.state.model.relations.insert_shared(relation, rows);
        }
        Ok(())
    }

    /// Builds the exact endpoint of an append-only Bag transition without
    /// materializing the source relation.
    ///
    /// This path is deliberately narrow.  It is valid only when the source
    /// relation has no live-reference sensitivity and the appended rows add no
    /// live references.  Bag semantics has no uniqueness witness, so a valid
    /// source plus individually validated appended rows preserves relation-local
    /// validity without rescanning the old support.
    pub fn build_append_only_bag_relations(
        id: RevisionId,
        source: &Self,
        registry: &SemanticRegistry,
        appends: &[(kernel_types::SemanticId, Vec<Vec<kernel_model::Value>>)],
    ) -> Result<Self, RevisionError> {
        source.validate_source_epoch(registry)?;
        let mut validation_state = source.state.clone();
        let mut touched = BTreeSet::new();
        for (relation, inserted) in appends {
            if !touched.insert(*relation) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            let definition = source
                .schema_binding
                .schema
                .relation(*relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            if !matches!(definition.semantics, RelationSemantics::Bag { .. })
                || source
                    .live_ref_sensitivity
                    .relation_has_live_refs(*relation)
                || inserted
                    .iter()
                    .flatten()
                    .any(kernel_model::Value::contains_live_ref)
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            validation_state
                .model
                .relations
                .insert(*relation, inserted.clone());
        }
        let structural_footprints = touched
            .iter()
            .copied()
            .map(|relation| (relation, RelationMutationFootprint::fields([])))
            .collect();
        validate_relations_with_extents_selective(
            &source.schema_binding,
            registry,
            &validation_state,
            &source.dense_basis.type_extents,
            &touched,
            &structural_footprints,
        )
        .map_err(RevisionError::InvalidTypedModel)?;

        let mut state = source.state.clone();
        let mut live_ref_sensitivity = source.live_ref_sensitivity.clone();
        let mut model_rule_witnesses = source.model_rule_witnesses.clone();
        let mut model_rule_footprints = BTreeMap::new();
        for (relation, inserted) in appends {
            state
                .model
                .relations
                .append_persistent(*relation, inserted.clone());
            // Even a non-reference append changes future logical row coordinates. The
            // compact live-ref index therefore advances its tail coordinate authority
            // for every exact append while still storing reverse targets only for
            // ref-bearing rows. Skipping this made a later live-ref append resolve to
            // the pre-append ordinal.
            live_ref_sensitivity = live_ref_sensitivity
                .with_relation_delta(*relation, &[], inserted, &source.dense_basis.entities)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            let footprint = RelationMutationFootprint::full();
            model_rule_witnesses = model_rule_witnesses
                .apply_relation_delta_semantic(
                    &source.schema_binding,
                    registry,
                    *relation,
                    &footprint,
                    &[],
                    inserted,
                )
                .map_err(|_| {
                    RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
                })?;
            model_rule_footprints.insert(*relation, footprint);
        }
        validate_model_rule_witnesses_for_relation_mutations(
            &source.schema_binding,
            &model_rule_witnesses,
            &model_rule_footprints,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        Ok(Self {
            id,
            schema_binding: SchemaBinding::certify_source_or_new(
                Some(&source.schema_binding),
                source.schema_binding.context(),
                registry,
            )
            .map_err(RevisionError::from_schema_authority_error)?,
            state,
            dense_basis: Arc::clone(&source.dense_basis),
            live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance: RelationOnlyProvenance::derived(
                &source.relation_only_provenance,
                touched,
            ),
            exact_object_delete_provenance: None,
        })
    }

    /// Certifies and publishes an already source-bound Carrier-owned Bag append.
    /// The Carrier root is consumed directly; no duplicate materialized endpoint
    /// is installed and no unrelated rows are revalidated.
    pub fn build_append_only_bag_carrier_successor(
        id: RevisionId,
        source: &Self,
        registry: &SemanticRegistry,
        state: DatabaseState,
        appends: &[(kernel_types::SemanticId, &[Vec<kernel_model::Value>])],
    ) -> Result<Self, RevisionError> {
        source.validate_source_epoch(registry)?;
        if appends.is_empty()
            || !state.lifecycle.shares_storage_with(&source.state.lifecycle)
            || !state
                .model
                .carriers
                .shares_storage_with(&source.state.model.carriers)
            || !state
                .model
                .fields
                .shares_storage_with(&source.state.model.fields)
            || state.model.relations.len() != source.state.model.relations.len()
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let mut touched = BTreeSet::new();
        let mut lengths = Vec::with_capacity(appends.len());
        let mut validation_state = source.state.clone();
        for (relation, inserted) in appends {
            if inserted.is_empty() || !touched.insert(*relation) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            let definition = source
                .schema_binding
                .schema
                .relation(*relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            if !matches!(definition.semantics, RelationSemantics::Bag { .. })
                || source
                    .live_ref_sensitivity
                    .relation_has_live_refs(*relation)
                || inserted
                    .iter()
                    .flatten()
                    .any(kernel_model::Value::contains_live_ref)
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            let before = source
                .state
                .model
                .relations
                .get_shared(relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            let after = state
                .model
                .relations
                .get_shared(relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            if !after.is_carrier_owned() || !after.certifies_appended_rows_from(before, inserted) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            lengths.push((*relation, after.len()));
            validation_state
                .model
                .relations
                .insert(*relation, inserted.to_vec());
        }
        for (&relation, old) in &source.state.model.relations {
            if !touched.contains(&relation)
                && !state
                    .model
                    .relations
                    .get_shared(&relation)
                    .is_some_and(|next| next.shares_storage_with(old))
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
        }
        let structural_footprints = touched
            .iter()
            .copied()
            .map(|relation| (relation, RelationMutationFootprint::fields([])))
            .collect();
        validate_relations_with_extents_selective(
            &source.schema_binding,
            registry,
            &validation_state,
            &source.dense_basis.type_extents,
            &touched,
            &structural_footprints,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        let mut model_rule_witnesses = source.model_rule_witnesses.clone();
        let mut model_rule_footprints = BTreeMap::new();
        for (relation, inserted) in appends {
            let footprint = RelationMutationFootprint::full();
            model_rule_witnesses = model_rule_witnesses
                .apply_relation_delta_semantic(
                    &source.schema_binding,
                    registry,
                    *relation,
                    &footprint,
                    &[],
                    inserted,
                )
                .map_err(|_| {
                    RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
                })?;
            model_rule_footprints.insert(*relation, footprint);
        }
        validate_model_rule_witnesses_for_relation_mutations(
            &source.schema_binding,
            &model_rule_witnesses,
            &model_rule_footprints,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        let live_ref_sensitivity = source
            .live_ref_sensitivity
            .with_nonreferencing_relations_rebased(&lengths)
            .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
        Ok(Self {
            id,
            schema_binding: SchemaBinding::certify_source_or_new(
                Some(&source.schema_binding),
                source.schema_binding.context(),
                registry,
            )
            .map_err(RevisionError::from_schema_authority_error)?,
            state,
            dense_basis: Arc::clone(&source.dense_basis),
            live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance: RelationOnlyProvenance::derived(
                &source.relation_only_provenance,
                touched,
            ),
            exact_object_delete_provenance: None,
        })
    }

    pub fn detach_relation_materialized_projections(&mut self) {
        self.state.detach_relation_materialized_projections();
    }

    #[must_use]
    pub fn relation_update_candidate(&self) -> RelationUpdateCandidate<'_> {
        RelationUpdateCandidate {
            source: self,
            state: Cow::Borrowed(&self.state),
            touched_relations: BTreeSet::new(),
            validation_footprints: BTreeMap::new(),
            model_rule_witnesses: Some(self.model_rule_witnesses.clone()),
            delta_structurally_certified: BTreeSet::new(),
            live_ref_sensitivity: self.live_ref_sensitivity.clone(),
            live_ref_recompile_relations: BTreeSet::new(),
            carrier_mutations: Some(Vec::new()),
            pending_rooted_relation_patches: BTreeMap::new(),
        }
    }

    pub fn build(
        id: RevisionId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        state: DatabaseState,
    ) -> Result<Self, RevisionError> {
        Self::build_with_source_frame(id, context, registry, state, None, None)
    }

    /// Source-relative object deletion successor. The dense ordinal frame is
    /// retained from the validated source revision; removed entities become
    /// tombstones in exact type/lifecycle projections rather than forcing a
    /// whole-universe recompilation. This seam intentionally accepts deletion-
    /// only object transitions while PASS652 migrates insertion/resurrection
    /// onto the same exact derivative.
    #[allow(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "The exact object-delete constructor is the single atomic boundary for source frame, relation effects, lifecycle derivatives, and Carrier proof publication."
    )]
    pub fn build_exact_object_delete_successor(
        id: RevisionId,
        source: &Self,
        registry: &SemanticRegistry,
        state: DatabaseState,
        removed_memberships: &[(kernel_types::SemanticId, kernel_types::EntityId)],
        relation_deltas: &BTreeMap<kernel_types::SemanticId, kernel_query::RelationDelta>,
        relation_removed_positions: &BTreeMap<kernel_types::SemanticId, Vec<usize>>,
        carrier_effect: CarrierCommitEffect,
    ) -> Result<(Self, CertifiedMixedTransitionProof), RevisionError> {
        source.validate_source_epoch(registry)?;
        if relation_deltas
            .values()
            .any(|delta| !delta.inserted.is_empty())
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }

        let mut type_extents = source.dense_basis.type_extents.clone();
        let mut dense_lifecycle = source.dense_basis.lifecycle.clone();
        for &(entity_type, entity) in removed_memberships {
            if !type_extents.remove_entity_membership(
                entity_type,
                entity,
                &source.schema_binding.schema,
            ) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
            if !dense_lifecycle.remove_root(entity) {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
        }

        let mut live_ref_sensitivity = source.live_ref_sensitivity.clone();
        let mut model_rule_witnesses = source.model_rule_witnesses.clone();
        let mut touched_relations = BTreeSet::new();
        for (&relation, delta) in relation_deltas {
            if delta.is_empty() {
                continue;
            }
            let removed_positions = relation_removed_positions
                .get(&relation)
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            live_ref_sensitivity = live_ref_sensitivity
                .with_relation_delta(
                    relation,
                    removed_positions,
                    &[],
                    source.dense_basis.entities.as_ref(),
                )
                .ok_or(RevisionError::InvalidRelationOnlyTransition)?;
            model_rule_witnesses = model_rule_witnesses
                .apply_relation_delta_semantic(
                    &source.schema_binding,
                    registry,
                    relation,
                    &RelationMutationFootprint::full(),
                    &delta.removed,
                    &[],
                )
                .map_err(|_| {
                    RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
                })?;
            touched_relations.insert(relation);
        }
        for rule_index in 0..model_rule_witnesses.len() {
            if !model_rule_witnesses
                .is_satisfied(&source.schema_binding, rule_index)
                .map_err(|_| {
                    RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
                })?
            {
                return Err(RevisionError::InvalidTypedModel(
                    ValidationError::ModelRuleViolation { rule_index },
                ));
            }
        }

        for &(_, entity) in removed_memberships {
            let Some(local) = source.dense_basis.entities.local(entity) else {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            };
            if let Some(consumers) = live_ref_sensitivity.consumers(local)
                && (consumers
                    .fields()
                    .iter()
                    .any(|field| state.model.fields.contains_key(field))
                    || consumers
                        .relation_rows()
                        .values()
                        .any(|rows| !rows.is_empty()))
            {
                return Err(RevisionError::InvalidRelationOnlyTransition);
            }
        }

        let revision = Self {
            id,
            schema_binding: SchemaBinding::certify_source_or_new(
                Some(&source.schema_binding),
                source.schema_binding.context(),
                registry,
            )
            .map_err(RevisionError::from_schema_authority_error)?,
            state,
            dense_basis: Arc::new(RevisionDenseBasis {
                entities: Arc::clone(&source.dense_basis.entities),
                lifecycle: dense_lifecycle,
                type_extents,
            }),
            live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance: RelationOnlyProvenance::root(),
            exact_object_delete_provenance: Some(ExactObjectDeleteProvenance::derived(
                &source.relation_only_provenance,
                touched_relations,
            )),
        };
        let proof = CertifiedMixedTransitionProof {
            carrier_effect,
            source_advances: BTreeMap::new(),
        };
        if !proof.certifies_relation_deltas(source.id, id, relation_deltas) {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        Ok((revision, proof))
    }

    /// Rebuilds the canonical empty reverse-reference frame for relations whose
    /// source-certified witness contains no live reference edges.
    /// This preserves the exact representation of a full revision rebuild
    /// without re-reading the unchanged relation payloads.
    #[must_use]
    pub fn canonicalize_nonreferencing_recovery_frames(mut self) -> Self {
        let lengths = self
            .state
            .model
            .relations
            .iter()
            .filter(|(relation, _)| !self.live_ref_sensitivity.relation_has_live_refs(**relation))
            .map(|(relation, rows)| (*relation, rows.len()))
            .collect::<Vec<_>>();
        if let Some(rebased) = self
            .live_ref_sensitivity
            .with_nonreferencing_relations_rebased(&lengths)
        {
            self.live_ref_sensitivity = rebased;
        }
        self
    }

    /// Reuses only those immutable relation roots that have a validated source
    /// witness and whose carrier/type membership cannot have been narrowed.
    pub fn build_monotone_object_successor(
        id: RevisionId,
        source: &Self,
        registry: &SemanticRegistry,
        state: DatabaseState,
    ) -> Result<Self, RevisionError> {
        Self::build_with_source_frame(
            id,
            &source.schema_binding,
            registry,
            state,
            Some(source),
            None,
        )
    }

    /// Uses the *existing* immutable runtime relation witnesses for exact
    /// historical-identity nonmembership. The supplied witnesses must originate
    /// from the same trusted source RuntimeRevisionSnapshot as `source`;
    /// identifiers, relation and semantics are checked before the indexed path.
    /// Missing/inapplicable witnesses fall back to the full source row check.
    /// No persistent index or duplicate relation owner is created.
    pub fn build_monotone_object_successor_with_source_witnesses(
        id: RevisionId,
        source: &Self,
        registry: &SemanticRegistry,
        state: DatabaseState,
        source_witnesses: &BTreeMap<kernel_types::SemanticId, &kernel_query::RelationBaseWitness>,
    ) -> Result<Self, RevisionError> {
        Self::build_with_source_frame(
            id,
            &source.schema_binding,
            registry,
            state,
            Some(source),
            Some(source_witnesses),
        )
    }

    /// Constructs an existing-object scalar UPDATE from the exact source B1
    /// receipts supplied by the live object Carrier producer. No relation or
    /// lifecycle root is reconstructed from its unmodified rows.
    pub fn build_certified_scalar_mixed_successor(
        id: RevisionId,
        source: &Self,
        registry: &SemanticRegistry,
        state: &DatabaseState,
        deltas: &BTreeMap<kernel_types::SemanticId, kernel_query::RelationDelta>,
        witnesses: &BTreeMap<kernel_types::SemanticId, &kernel_query::RelationBaseWitness>,
        advances: &BTreeMap<kernel_types::SemanticId, kernel_query::RelationBaseDeltaAdvance>,
    ) -> Result<Option<Self>, RevisionError> {
        if deltas.is_empty()
            || deltas.len() != advances.len()
            || !state.lifecycle.shares_storage_with(&source.state.lifecycle)
            || !state
                .model
                .carriers
                .shares_storage_with(&source.state.model.carriers)
            || state.model.relations.len() != source.state.model.relations.len()
        {
            return Ok(None);
        }
        let projection = source.project_schema(registry)?;
        let context = projection.context();
        if context.schema.capabilities().next().is_some() {
            return Ok(None);
        }
        let mut recompile_reference_relations = BTreeSet::new();
        for (&relation, target) in &state.model.relations {
            let Some(previous) = source.state.model.relations.get_shared(&relation) else {
                return Ok(None);
            };
            if let Some(delta) = deltas.get(&relation) {
                let Some(witness) = witnesses.get(&relation).copied() else {
                    return Ok(None);
                };
                let Some(advance) = advances.get(&relation) else {
                    return Ok(None);
                };
                if !advance.certifies_transition(witness, id, delta) {
                    return Ok(None);
                }
                // A newly dangling relation reference triggers the canonical
                // normalizer (which may remove the row), never an unchecked
                // insertion into the certified successor.
                if delta.inserted.iter().flatten().any(|value| {
                    value
                        .first_dangling_live_ref(&state.lifecycle.entities)
                        .is_some()
                }) {
                    return Ok(None);
                }
                if source.live_ref_sensitivity.relation_has_live_refs(relation)
                    || delta
                        .inserted
                        .iter()
                        .flatten()
                        .any(kernel_model::Value::contains_live_ref)
                    || delta
                        .removed
                        .iter()
                        .flatten()
                        .any(kernel_model::Value::contains_live_ref)
                {
                    recompile_reference_relations.insert(relation);
                }
                if !target.is_carrier_owned() || !previous.is_carrier_owned() {
                    return Ok(None);
                }
                validate_relation_delta_insertions_with_extents(
                    context,
                    registry,
                    state,
                    &source.dense_basis.type_extents,
                    relation,
                    &delta.inserted,
                )
                .map_err(RevisionError::InvalidTypedModel)?;
                registry
                    .validate_values(context, delta.inserted.iter().flat_map(|row| row.iter()))
                    .map_err(|error| {
                        RevisionError::InvalidTypedModel(ValidationError::Semantic(error))
                    })?;
            } else if !target.shares_storage_with(previous) {
                return Ok(None);
            }
        }
        if !validate_certified_source_bound_fields_with_relation_rules(
            &projection,
            &source.state,
            state,
            &source.dense_basis.type_extents,
        )
        .map_err(RevisionError::InvalidTypedModel)?
        {
            return Ok(None);
        }
        let lengths = deltas
            .keys()
            .filter(|relation| !recompile_reference_relations.contains(relation))
            .filter_map(|relation| {
                state
                    .model
                    .relations
                    .get_shared(relation)
                    .map(|rows| (*relation, rows.len()))
            })
            .collect::<Vec<_>>();
        let field_refs = source.live_ref_sensitivity.with_field_delta(
            &source.state.model.fields,
            &state.model.fields,
            &source.dense_basis.entities,
        );
        if field_refs.has_unresolved_targets() {
            return Ok(None);
        }
        let Some(nonreferencing_refs) = field_refs.with_nonreferencing_relations_rebased(&lengths)
        else {
            return Ok(None);
        };
        // B1 has already certified the exact delta. For reference-bearing
        // relations only, compile the canonical target coordinate frame;
        // untouched relations and field reverse edges retain source storage.
        let live_ref_sensitivity = nonreferencing_refs.with_relations_recompiled(
            &state.model,
            &source.dense_basis.entities,
            &recompile_reference_relations,
        );
        if live_ref_sensitivity.has_unresolved_targets() {
            return Ok(None);
        }
        let mut model_rule_witnesses = source.model_rule_witnesses.clone();
        let mut footprints = BTreeMap::new();
        for (&relation, delta) in deltas {
            let footprint = RelationMutationFootprint::full();
            model_rule_witnesses = model_rule_witnesses
                .apply_relation_delta_semantic(
                    context,
                    registry,
                    relation,
                    &footprint,
                    &delta.removed,
                    &delta.inserted,
                )
                .map_err(|_| {
                    RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
                })?;
            footprints.insert(relation, footprint);
        }
        validate_model_rule_witnesses_for_relation_mutations(
            context,
            &model_rule_witnesses,
            &footprints,
        )
        .map_err(RevisionError::InvalidTypedModel)?;
        Ok(Some(Self {
            id,
            schema_binding: SchemaBinding::certify_source_or_new(
                Some(&source.schema_binding),
                source.schema_binding.context(),
                registry,
            )
            .map_err(RevisionError::from_schema_authority_error)?,
            state: state.clone(),
            dense_basis: Arc::clone(&source.dense_basis),
            live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance: RelationOnlyProvenance::root(),
            exact_object_delete_provenance: None,
        }))
    }

    fn set_append_fresh_identity_certified(
        source: &DatabaseState,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        relation: kernel_types::SemanticId,
        appended: &[Vec<kernel_model::Value>],
        source_revision: RevisionId,
        source_witness: Option<&kernel_query::RelationBaseWitness>,
    ) -> bool {
        let Some(definition) = context.schema.relation(relation) else {
            return false;
        };
        let RelationSemantics::Set {
            column_equivalences,
        } = &definition.semantics
        else {
            return false;
        };
        let Some(&equivalence) = column_equivalences.first() else {
            return false;
        };
        let Ok(compiled) = registry.compile_equivalence(context, equivalence) else {
            return false;
        };
        let Some((_, kernel_semantics::CompiledEquivalenceNodeRef::Primitive(primitive))) =
            compiled.node(compiled.root_node())
        else {
            return false;
        };
        let Some(first_column) = definition.columns.first() else {
            return false;
        };
        let mut new_identifiers = BTreeSet::new();
        match first_column {
            kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::LiveEntityRef(kind))
                if compiled.domain()
                    == &kernel_semantics::EquivalenceDomain::LiveEntityRef(*kind)
                    && primitive.contract()
                        == kernel_semantics::EquivalenceModule::LiveEntityIdExact(*kind) =>
            {
                appended.iter().all(|row| {
                    let Some(kernel_model::Value::LiveEntityRef { entity_type, id }) = row.first()
                    else {
                        return false;
                    };
                    entity_type == kind
                        && !source.lifecycle.entities.contains(id)
                        && new_identifiers.insert(*id)
                })
            }
            kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::HistoricalEntityId(
                kind,
            )) if compiled.domain()
                == &kernel_semantics::EquivalenceDomain::HistoricalEntityId(*kind)
                && primitive.contract()
                    == kernel_semantics::EquivalenceModule::HistoricalEntityIdExact(*kind) =>
            {
                for row in appended {
                    let Some(kernel_model::Value::HistoricalEntityId { entity_type, id }) =
                        row.first()
                    else {
                        return false;
                    };
                    if entity_type != kind || !new_identifiers.insert(*id) {
                        return false;
                    }
                }
                let Some(previous_rows) = source.model.relations.get_shared(&relation) else {
                    return true;
                };
                // B1 maintains (column, entity) -> occurrence multiplicity
                // as a derivative of this *same* source relation root. Avoid
                // revisiting N unchanged rows for a singleton Set insertion.
                if let Some(witness) = source_witness.filter(|witness| {
                    witness.revision() == source_revision
                        && witness.relation() == relation
                        && witness.semantic_context() == context
                        && witness.occurrence_count() == previous_rows.len()
                }) {
                    return new_identifiers
                        .iter()
                        .all(|id| witness.historical_entity_occurrence_count(0, *id) == 0);
                }
                !previous_rows.iter().any(|row| {
                    matches!(row.first(), Some(kernel_model::Value::HistoricalEntityId { entity_type, id })
                        if entity_type == kind && new_identifiers.contains(id))
                })
            }
            _ => false,
        }
    }

    fn build_with_source_frame(
        id: RevisionId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        state: DatabaseState,
        source: Option<&Self>,
        source_witnesses: Option<
            &BTreeMap<kernel_types::SemanticId, &kernel_query::RelationBaseWitness>,
        >,
    ) -> Result<Self, RevisionError> {
        let schema_binding = SchemaBinding::certify_source_or_new(
            source.map(|source| &source.schema_binding),
            context,
            registry,
        )
        .map_err(RevisionError::from_schema_authority_error)?;
        let schema_projection = schema_binding
            .project(registry)
            .map_err(RevisionError::InvalidSemantics)?;
        let context = schema_projection.context();
        let field_only_source = source.filter(|previous| {
            if previous.schema_binding.as_ref() != context
                || !state
                    .lifecycle
                    .shares_storage_with(&previous.state.lifecycle)
                || !state
                    .model
                    .carriers
                    .shares_storage_with(&previous.state.model.carriers)
                || !state
                    .model
                    .relations
                    .shares_storage_with(&previous.state.model.relations)
            {
                return false;
            }
            let mut safe = true;
            state.model.fields.visit_exact_changes(
                &previous.state.model.fields,
                |&(_, owner), next, _| {
                    if !state.lifecycle.entities.contains(&owner)
                        || next.is_some_and(|value| {
                            value
                                .first_dangling_live_ref(&state.lifecycle.entities)
                                .is_some()
                        })
                    {
                        safe = false;
                    }
                },
            );
            safe
        });
        let incoming_roots = source.map(|_| {
            (
                state.model.fields.clone(),
                state.model.relations.clone(),
                state.lifecycle.clone(),
            )
        });
        let normalized = if let Some(previous) = field_only_source {
            let live_ref_sensitivity = previous.live_ref_sensitivity.with_field_delta(
                &previous.state.model.fields,
                &state.model.fields,
                &previous.dense_basis.entities,
            );
            kernel_model::NormalizedDatabaseState {
                state,
                dense_entities: Arc::clone(&previous.dense_basis.entities),
                live_ref_sensitivity,
                source_monotone_certified: false,
            }
        } else {
            state.normalize_certified_from_source(source.map(|previous| {
                (
                    &previous.state,
                    previous.dense_basis.entities.as_ref(),
                    &previous.live_ref_sensitivity,
                )
            }))?
        };
        let state = normalized.state;
        let dense_entities = normalized.dense_entities;
        let normalization_preserved_roots =
            incoming_roots
                .as_ref()
                .is_some_and(|(fields, relations, lifecycle)| {
                    state.model.fields.shares_storage_with(fields)
                        && state.model.relations.shares_storage_with(relations)
                        && state.lifecycle.shares_storage_with(lifecycle)
                });
        let unchanged_entity_basis = source.filter(|previous| {
            normalization_preserved_roots
                && previous.schema_binding.as_ref() == context
                && state
                    .lifecycle
                    .shares_storage_with(&previous.state.lifecycle)
                && state
                    .model
                    .carriers
                    .shares_storage_with(&previous.state.model.carriers)
        });
        let dense_type_extents: Cow<'_, DenseTypeExtents> = if let Some(previous) =
            unchanged_entity_basis
        {
            Cow::Borrowed(&previous.dense_basis.type_extents)
        } else {
            let monotone_extents = source
                .filter(|previous| {
                    normalized.source_monotone_certified
                        && (std::ptr::eq(previous.schema_binding.as_ref(), context)
                            || previous.schema_binding.as_ref() == context)
                })
                .and_then(|previous| {
                    previous.dense_basis.type_extents.extend_monotone(
                        &previous.state.model,
                        &state.model,
                        &context.schema,
                        Arc::clone(&dense_entities),
                    )
                });
            Cow::Owned(monotone_extents.unwrap_or_else(|| {
                DenseTypeExtents::compile_with_ids(&state.model, &context.schema, &dense_entities)
            }))
        };
        let mut unchanged_validated_relations = BTreeSet::new();
        if let Some(source) = source {
            let carrier_extension_only = normalized.source_monotone_certified
                || source.state.model.carriers.iter().all(|(kind, old)| {
                    state
                        .model
                        .carriers
                        .get(kind)
                        .is_some_and(|new| old.is_subset(new))
                });
            if (std::ptr::eq(source.schema_binding.as_ref(), context)
                || source.schema_binding.as_ref() == context)
                && (normalized.source_monotone_certified
                    || source
                        .state
                        .lifecycle
                        .entities
                        .is_subset(&state.lifecycle.entities))
                && carrier_extension_only
            {
                for (relation, rows) in &state.model.relations {
                    if source
                        .state
                        .model
                        .relations
                        .get_shared(relation)
                        .is_some_and(|old| old.shares_storage_with(rows))
                    {
                        unchanged_validated_relations.insert(*relation);
                    }
                }
            }
        }
        let mut append_validated = false;
        if normalized.source_monotone_certified
            && source.is_some_and(|previous| {
                std::ptr::eq(previous.schema_binding.as_ref(), context)
                    || previous.schema_binding.as_ref() == context
            })
            && context.schema.model_rules().is_empty()
        {
            let rules = kernel_validation::CompiledRulePlan::compile(context);
            if rules.entity_rule_owners().next().is_none() {
                append_validated = source.is_some_and(|previous| {
                    validate_appended_object_fields_with_extents(
                        context,
                        registry,
                        &previous.state,
                        &state,
                        &dense_type_extents,
                    )
                    .unwrap_or(false)
                });
                if append_validated && let Some(previous) = source {
                    for (&relation, rows) in &state.model.relations {
                        let old = previous.state.model.relations.get_shared(&relation);
                        if old.is_some_and(|old| old.shares_storage_with(rows)) {
                            continue;
                        }
                        let appended = old.and_then(|old| rows.certified_appended_suffix_from(old));
                        if !matches!(
                            context.schema.relation(relation).map(|r| &r.semantics),
                            Some(RelationSemantics::Bag { .. })
                        ) && !source.is_some_and(|previous| {
                            Self::set_append_fresh_identity_certified(
                                &previous.state,
                                context,
                                registry,
                                relation,
                                appended.as_deref().unwrap_or(&[]),
                                previous.id,
                                source_witnesses
                                    .and_then(|witnesses| witnesses.get(&relation).copied()),
                            )
                        }) {
                            append_validated = false;
                            break;
                        }
                        let Some(appended) = appended else {
                            append_validated = false;
                            break;
                        };
                        validate_relation_delta_insertions_with_extents(
                            context,
                            registry,
                            &state,
                            &dense_type_extents,
                            relation,
                            &appended,
                        )
                        .map_err(RevisionError::InvalidTypedModel)?;
                        registry
                            .validate_values(context, appended.iter().flat_map(|row| row.iter()))
                            .map_err(|err| {
                                RevisionError::InvalidTypedModel(ValidationError::Semantic(err))
                            })?;
                    }
                }
            }
        }
        let changed_fields_validated = if let Some(previous) = unchanged_entity_basis {
            validate_certified_source_bound_field_transition(
                &schema_projection,
                &previous.state,
                &state,
                &dense_type_extents,
            )
            .map_err(RevisionError::InvalidTypedModel)?
        } else {
            false
        };
        if !append_validated && (field_only_source.is_none() || !changed_fields_validated) {
            if changed_fields_validated {
                validate_state_with_extents_projected_mixed_fields(
                    &schema_projection,
                    &state,
                    &dense_type_extents,
                    &unchanged_validated_relations,
                )
                .map_err(RevisionError::InvalidTypedModel)?;
            } else {
                validate_state_with_extents_projected(
                    &schema_projection,
                    &state,
                    &dense_type_extents,
                    &unchanged_validated_relations,
                )
                .map_err(RevisionError::InvalidTypedModel)?;
            }
        }
        let model_rule_witnesses =
            ModelRuleWitnessState::build_projected(&schema_projection, &state).map_err(|_| {
                RevisionError::InvalidTypedModel(ValidationError::ModelRuleEvaluation)
            })?;
        let dense_basis = if let Some(previous) = unchanged_entity_basis {
            Arc::clone(&previous.dense_basis)
        } else {
            let dense_lifecycle = source
                .filter(|previous| {
                    normalized.source_monotone_certified
                        && (std::ptr::eq(previous.schema_binding.as_ref(), context)
                            || previous.schema_binding.as_ref() == context)
                })
                .and_then(|previous| {
                    previous.dense_basis.lifecycle.extend_monotone(
                        &previous.state.lifecycle,
                        &state.lifecycle,
                        Arc::clone(&dense_entities),
                    )
                })
                .unwrap_or_else(|| {
                    DenseLifecycleProjection::compile_with_shared_ids(
                        &state.lifecycle,
                        Arc::clone(&dense_entities),
                    )
                });
            Arc::new(RevisionDenseBasis {
                entities: dense_entities,
                lifecycle: dense_lifecycle,
                type_extents: dense_type_extents.into_owned(),
            })
        };
        let live_ref_sensitivity = normalized.live_ref_sensitivity;
        Ok(Self {
            id,
            schema_binding,
            state,
            dense_basis,
            live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance: RelationOnlyProvenance::root(),
            exact_object_delete_provenance: None,
        })
    }

    pub fn build_relation_update(
        id: RevisionId,
        source: &Self,
        registry: &SemanticRegistry,
        state: DatabaseState,
        touched_relations: &BTreeSet<kernel_types::SemanticId>,
    ) -> Result<Self, RevisionError> {
        let footprints = touched_relations
            .iter()
            .copied()
            .map(|relation| (relation, RelationMutationFootprint::full()))
            .collect();
        Self::build_relation_update_selective(id, source, registry, state, &footprints)
    }

    pub fn build_relation_update_selective(
        id: RevisionId,
        source: &Self,
        registry: &SemanticRegistry,
        state: DatabaseState,
        footprints: &BTreeMap<kernel_types::SemanticId, RelationMutationFootprint>,
    ) -> Result<Self, RevisionError> {
        source.validate_source_epoch(registry)?;
        if state.lifecycle != source.state.lifecycle
            || state.model.carriers != source.state.model.carriers
            || state.model.fields != source.state.model.fields
        {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        let touched_relations = footprints.keys().copied().collect::<BTreeSet<_>>();
        let source_untouched = source
            .state
            .model
            .relations
            .iter()
            .filter(|(relation, _)| !touched_relations.contains(relation));
        let target_untouched = state
            .model
            .relations
            .iter()
            .filter(|(relation, _)| !touched_relations.contains(relation));
        if !source_untouched.eq(target_untouched) {
            return Err(RevisionError::InvalidRelationOnlyTransition);
        }
        RelationUpdateCandidate {
            source,
            state: Cow::Owned(state),
            touched_relations: touched_relations.clone(),
            validation_footprints: footprints.clone(),
            model_rule_witnesses: None,
            delta_structurally_certified: BTreeSet::new(),
            live_ref_sensitivity: source.live_ref_sensitivity.clone(),
            live_ref_recompile_relations: touched_relations,
            carrier_mutations: None,
            pending_rooted_relation_patches: BTreeMap::new(),
        }
        .build(id, registry)
    }

    #[must_use]
    pub const fn id(&self) -> RevisionId {
        self.id
    }

    #[must_use]
    pub fn semantic_revision(&self) -> SemanticRevision {
        self.schema_binding.semantic_revision()
    }

    #[must_use]
    pub fn semantic_context(&self) -> &SemanticContext {
        self.schema_binding.context()
    }

    #[must_use]
    pub fn pinned_semantic_epoch(&self) -> Arc<SemanticContext> {
        self.schema_binding.pinned_context()
    }

    #[must_use]
    pub fn semantic_head(&self) -> RevisionSemanticHead {
        RevisionSemanticHead {
            id: self.id,
            schema_binding: self.schema_binding.clone(),
        }
    }

    #[must_use]
    pub const fn model_rule_witnesses(&self) -> &ModelRuleWitnessState {
        &self.model_rule_witnesses
    }

    /// Borrows only the semantic carriers, fields and lifecycle authorities.
    /// Relation observations require an independently pinned physical source.
    #[must_use]
    pub fn non_relation_view(&self) -> kernel_model::ModelNonRelationView<'_> {
        self.state.non_relation_view()
    }

    /// Checkpoint-only borrowed semantic projection: avoids cloning the full
    /// `DatabaseState` (and its relation catalog) solely to discard those rows.
    /// The separately admitted physical checkpoint remains the sole row owner.
    #[must_use]
    pub fn clone_rowless_candidate_without_rows(&self) -> RowlessRevisionCandidate {
        RowlessRevisionCandidate {
            id: self.id,
            schema_binding: self.schema_binding.clone(),
            non_relation_state: self.state.clone_non_relation_state(),
            dense_basis: Arc::clone(&self.dense_basis),
            live_ref_sensitivity: self.live_ref_sensitivity.clone(),
            model_rule_witnesses: self.model_rule_witnesses.clone(),
            relation_only_provenance: self.relation_only_provenance.clone(),
            exact_object_delete_provenance: self.exact_object_delete_provenance.clone(),
        }
    }

    /// Transfers the already validated semantic and Γ/M contract without
    /// copying or retaining any base relation rows.
    #[must_use]
    pub fn into_rowless_candidate(self) -> RowlessRevisionCandidate {
        let Self {
            id,
            schema_binding,
            state,
            dense_basis,
            live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance,
            exact_object_delete_provenance,
        } = self;
        RowlessRevisionCandidate {
            id,
            schema_binding,
            non_relation_state: state.into_non_relation_state(),
            dense_basis,
            live_ref_sensitivity,
            model_rule_witnesses,
            relation_only_provenance,
            exact_object_delete_provenance,
        }
    }

    #[must_use]
    pub const fn state(&self) -> &DatabaseState {
        &self.state
    }

    /// Exact physical and ordered occurrence frame for an unchanged relation.
    /// A shared immutable root proves byte-for-byte row identity across revisions;
    /// the caller keeps the original Γ context/registry and typechecking authority.
    #[must_use]
    pub fn certifies_unchanged_relation_rows_from(
        &self,
        source: &Self,
        relation: kernel_types::SemanticId,
    ) -> bool {
        match (
            self.state.model.relations.get_shared(&relation),
            source.state.model.relations.get_shared(&relation),
        ) {
            (Some(next), Some(previous)) => next.shares_storage_with(previous),
            _ => false,
        }
    }

    /// Returns whether this revision was constructed by the certified
    /// relation-only builder from this exact source revision lineage, touching
    /// exactly the named relations. This proves that lifecycle/carriers/fields
    /// and every untouched relation were inherited from `source`; callers must
    /// still validate any claimed relation delta against the touched endpoint.
    #[must_use]
    pub fn certifies_relation_only_from(
        &self,
        source: &Self,
        touched_relations: &BTreeSet<kernel_types::SemanticId>,
    ) -> bool {
        self.relation_only_provenance
            .certifies_from(&source.relation_only_provenance, touched_relations)
    }

    #[must_use]
    pub fn certifies_exact_object_delete_from(
        &self,
        source: &Self,
        touched_relations: &BTreeSet<kernel_types::SemanticId>,
    ) -> bool {
        self.exact_object_delete_provenance
            .as_ref()
            .is_some_and(|provenance| {
                provenance.certifies_from(&source.relation_only_provenance, touched_relations)
            })
    }

    #[must_use]
    pub fn dense_entity_ids(&self) -> Arc<DenseEntityIds> {
        Arc::clone(&self.dense_basis.entities)
    }

    #[must_use]
    pub fn dense_lifecycle(&self) -> &DenseLifecycleProjection {
        &self.dense_basis.lifecycle
    }

    #[must_use]
    pub fn dense_type_extents(&self) -> &DenseTypeExtents {
        &self.dense_basis.type_extents
    }

    #[must_use]
    pub const fn live_ref_sensitivity(&self) -> &LiveRefSensitivityIndex {
        &self.live_ref_sensitivity
    }
}

#[cfg(test)]
mod tests {
    use kernel_model::{Carrier, CarrierSemanticCoordinate, DatabaseState, FiniteModel, Value};
    use kernel_schema::{
        FieldDef, RelationSemantics, ScalarType, Schema, SemanticEnvironment,
        StructuralEquivalenceDef, TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{EntityId, SchemaRevisionId, SemanticEnvId, SemanticId, StableRowHandle};

    use super::*;

    fn empty_context() -> SemanticContext {
        SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(1)),
            environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
        }
    }

    #[test]
    fn cont1071_flat_checkpoint_fixed_point_matches_normalization() {
        let context = empty_context();
        let registry = SemanticRegistry::default();
        for entities in 0..16 {
            for roots in 0..16 {
                let mut state = DatabaseState::default();
                state.lifecycle.entities.extend(
                    (0..4)
                        .filter(|i| entities & (1 << i) != 0)
                        .map(|i| EntityId::new(i as u128 + 1)),
                );
                state.lifecycle.roots.extend(
                    (0..4)
                        .filter(|i| roots & (1 << i) != 0)
                        .map(|i| EntityId::new(i as u128 + 1)),
                );
                let expected = *state.lifecycle == state.lifecycle.normalize();
                let actual = RowlessRevisionCandidate::validate_checkpoint_nonrelation_basis1055(
                    &context,
                    &registry,
                    state.non_relation_view(),
                )
                .is_ok();
                assert_eq!(actual, expected, "entities={entities}, roots={roots}");
            }
        }
    }

    #[test]
    fn cont1068_shared_membership_basis_matches_complete_endpoint_oracle() {
        let (kind, parent) = (SemanticId::new(106803), SemanticId::new(106804));
        let mut context = empty_context();
        let registry = SemanticRegistry::default();
        context.schema.include(kind, parent).unwrap();
        let state = |mask: usize, shared: bool| {
            let mut s = DatabaseState::default();
            let ids = (0..4)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| EntityId::new(i as u128 + 1));
            s.lifecycle.entities.extend(ids);
            if shared {
                s.lifecycle.roots = s.lifecycle.entities.clone();
                s.model.carriers.insert(kind, s.lifecycle.entities.clone());
            } else {
                let snapshot = s.lifecycle.entities.clone();
                s.lifecycle.roots.extend(snapshot.iter().copied());
                s.model
                    .carriers
                    .insert(kind, s.lifecycle.entities.iter().copied().collect());
            }
            s
        };
        for before in 0..16 {
            for source_shared in [true, false] {
                let original = state(before, source_shared);
                let source = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                    RevisionId::new(1),
                    &context,
                    &registry,
                    original.clone_non_relation_state(),
                    &original,
                )
                .unwrap();
                for after in 0..16 {
                    for target_shared in [true, false] {
                        let target = state(after, target_shared);
                        let basis = source
                            .derive_flat_membership_basis1057(
                                target.non_relation_view(),
                                cfmd_allocator::HistoryScratchAllocation,
                            )
                            .unwrap()
                            .unwrap();
                        let full =
                            RowlessRevisionCandidate::validate_checkpoint_nonrelation_basis1055(
                                &context,
                                &registry,
                                target.non_relation_view(),
                            )
                            .unwrap();
                        assert!(basis.extents.equivalent_memberships1052(&full.1));
                        let changes: Vec<_> = (0..4)
                            .filter(|i| (before ^ after) & (1 << i) != 0)
                            .map(|i| (EntityId::new(i as u128 + 1), after & (1 << i) != 0))
                            .collect();
                        assert_eq!(basis.entity_changes.as_slice(), changes);
                        assert_eq!(basis.memberships_changed(), before != after);
                        let mut invalid = target.clone();
                        invalid.lifecycle.roots.insert(EntityId::new(99));
                        assert!(
                            source
                                .derive_flat_membership_basis1057(
                                    invalid.non_relation_view(),
                                    cfmd_allocator::HistoryScratchAllocation
                                )
                                .is_err()
                        );
                        let mut invalid = target.clone();
                        invalid
                            .model
                            .carriers
                            .get_mut(&kind)
                            .unwrap()
                            .insert(EntityId::new(99));
                        assert!(
                            source
                                .derive_flat_membership_basis1057(
                                    invalid.non_relation_view(),
                                    cfmd_allocator::HistoryScratchAllocation
                                )
                                .is_err()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn cont1052_flat_mixed_retirement_resurrection_and_overlapping_subtypes() {
        let (left, right, parent, relation, eq) = (
            SemanticId::new(105201),
            SemanticId::new(105202),
            SemanticId::new(105203),
            SemanticId::new(105204),
            SemanticId::new(105205),
        );
        let (a, b, c) = (EntityId::new(30), EntityId::new(40), EntityId::new(10));
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        context.schema.include(left, parent).unwrap();
        context.schema.include(right, parent).unwrap();
        context.environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(parent)),
        );
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(parent))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let row = |id| {
            vec![Value::LiveEntityRef {
                entity_type: parent,
                id,
            }]
        };
        let mut original = DatabaseState::default();
        original.lifecycle.entities.extend([a, b]);
        original.lifecycle.roots.extend([a, b]);
        original
            .model
            .carriers
            .insert(left, [a, b].into_iter().collect());
        original
            .model
            .carriers
            .insert(right, [a].into_iter().collect());
        original
            .model
            .relations
            .insert(relation, vec![row(a), row(b), row(a)]);
        let source = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            RevisionId::new(1),
            &context,
            &registry,
            original.clone_non_relation_state(),
            &original,
        )
        .unwrap();
        let old_a = source.dense_entity_ids().local(a).unwrap();
        let old_b = source.dense_entity_ids().local(b).unwrap();
        let mut target = original.clone();
        target.lifecycle.entities.remove(&a);
        target.lifecycle.roots.remove(&a);
        target.model.carriers.get_mut(&left).unwrap().remove(&a);
        target.model.carriers.get_mut(&right).unwrap().remove(&a);
        assert!(
            source
                .derive_flat_mixed_successor1052(
                    RevisionId::new(2),
                    &registry,
                    &target.clone_non_relation_state(),
                    &[],
                    &target
                )
                .is_err()
        );
        target.model.relations.insert(relation, vec![row(b)]);
        let next = source
            .derive_flat_mixed_successor1052(
                RevisionId::new(2),
                &registry,
                &target.clone_non_relation_state(),
                &[RowlessRelationChange1052 {
                    relation,
                    removed_positions: &[0, 2],
                    inserted: &[],
                    inserted_handles: &[],
                    replacements: &[],
                    footprint: RelationMutationFootprint::full(),
                }],
                &target,
            )
            .unwrap()
            .unwrap();
        assert_eq!(next.dense_entity_ids().local(a), Some(old_a));
        assert_eq!(next.dense_entity_ids().local(b), Some(old_b));
        for kind in [left, right, parent] {
            assert!(!next.dense_type_extents().contains(a, kind));
        }
        assert!(next.dense_type_extents().contains(b, parent));
        assert!(source.dense_type_extents().contains(a, parent));
        assert!(next.live_ref_sensitivity().consumers(old_a).is_none());
        let mut invalid = target.clone();
        invalid.model.carriers.get_mut(&left).unwrap().insert(a);
        assert!(
            next.derive_flat_mixed_successor1052(
                RevisionId::new(3),
                &registry,
                &invalid.clone_non_relation_state(),
                &[],
                &invalid
            )
            .is_err()
        );
        target.lifecycle.entities.extend([a, c]);
        target.lifecycle.roots.extend([a, c]);
        target.model.carriers.get_mut(&left).unwrap().extend([a, c]);
        target.model.carriers.get_mut(&right).unwrap().insert(a);
        let inserted = vec![row(a), row(c), row(a)];
        target
            .model
            .relations
            .insert(relation, vec![row(b), row(a), row(c), row(a)]);
        let restored = next
            .derive_flat_mixed_successor1052(
                RevisionId::new(3),
                &registry,
                &target.clone_non_relation_state(),
                &[RowlessRelationChange1052 {
                    relation,
                    removed_positions: &[],
                    inserted: &inserted,
                    inserted_handles: &[],
                    replacements: &[],
                    footprint: RelationMutationFootprint::full(),
                }],
                &target,
            )
            .unwrap()
            .unwrap();
        assert_eq!(restored.dense_entity_ids().local(a), Some(old_a));
        assert_eq!(restored.dense_entity_ids().local(b), Some(old_b));
        assert_eq!(restored.dense_entity_ids().local(c).unwrap().index(), 2);
        assert_eq!(
            restored
                .live_ref_sensitivity()
                .consumers(old_a)
                .unwrap()
                .relation_rows()[&relation],
            BTreeSet::from([1, 3])
        );
        let full = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            RevisionId::new(3),
            &context,
            &registry,
            target.clone_non_relation_state(),
            &target,
        )
        .unwrap();
        assert!(
            restored
                .dense_type_extents()
                .equivalent_memberships1052(full.dense_type_extents())
        );
        assert_eq!(
            restored.dense_basis.lifecycle.live_entities(),
            full.dense_basis.lifecycle.live_entities()
        );
        // Update the first surviving Bag occurrence without moving it to the tail.
        let mut replacement_target = target.clone();
        replacement_target.lifecycle.entities.remove(&b);
        replacement_target.lifecycle.roots.remove(&b);
        replacement_target
            .model
            .carriers
            .get_mut(&left)
            .unwrap()
            .remove(&b);
        replacement_target
            .model
            .relations
            .insert(relation, vec![row(c), row(a), row(c), row(a)]);
        let updates = vec![row(c)];
        let replaced = restored
            .derive_flat_mixed_successor1052(
                RevisionId::new(4),
                &registry,
                &replacement_target.clone_non_relation_state(),
                &[RowlessRelationChange1052 {
                    relation,
                    removed_positions: &[0],
                    inserted: &updates,
                    inserted_handles: &[],
                    replacements: &[(0, 0)],
                    footprint: RelationMutationFootprint::full(),
                }],
                &replacement_target,
            )
            .unwrap()
            .unwrap();
        let local_c = replaced.dense_entity_ids().local(c).unwrap();
        assert_eq!(
            replaced
                .live_ref_sensitivity()
                .consumers(local_c)
                .unwrap()
                .relation_rows()[&relation],
            BTreeSet::from([0, 2])
        );
        assert!(replaced.live_ref_sensitivity().consumers(old_b).is_none());
        replacement_target.lifecycle.entities.remove(&c);
        replacement_target.lifecycle.roots.remove(&c);
        replacement_target
            .model
            .carriers
            .get_mut(&left)
            .unwrap()
            .remove(&c);
        replacement_target
            .model
            .relations
            .insert(relation, vec![row(a), row(a)]);
        let removed = replaced
            .derive_flat_mixed_successor1052(
                RevisionId::new(5),
                &registry,
                &replacement_target.clone_non_relation_state(),
                &[RowlessRelationChange1052 {
                    relation,
                    removed_positions: &[0, 2],
                    inserted: &[],
                    inserted_handles: &[],
                    replacements: &[],
                    footprint: RelationMutationFootprint::full(),
                }],
                &replacement_target,
            )
            .unwrap()
            .unwrap();
        assert!(removed.live_ref_sensitivity().consumers(local_c).is_none());
        assert_eq!(
            removed
                .live_ref_sensitivity()
                .consumers(old_a)
                .unwrap()
                .relation_rows()[&relation],
            BTreeSet::from([0, 1])
        );
        let mut graph = target.clone();
        graph.lifecycle.insert_keeps_alive(a, b);
        assert!(
            restored
                .derive_flat_mixed_successor1052(
                    RevisionId::new(4),
                    &registry,
                    &graph.clone_non_relation_state(),
                    &[],
                    &graph
                )
                .unwrap()
                .is_none()
        );
        let mut malformed = target.clone();
        malformed.lifecycle.roots.remove(&a);
        assert!(
            restored
                .derive_flat_mixed_successor1052(
                    RevisionId::new(4),
                    &registry,
                    &malformed.clone_non_relation_state(),
                    &[],
                    &malformed
                )
                .is_err()
        );
    }

    #[test]
    fn cont1061_flat_fields_preserve_actual_tags_and_reverse_consumers() {
        let (parent, child, field, scalar) = (
            SemanticId::new(106101),
            SemanticId::new(106102),
            SemanticId::new(106103),
            SemanticId::new(106104),
        );
        let (a, b, c) = (EntityId::new(11), EntityId::new(22), EntityId::new(7));
        let mut context = empty_context();
        let registry = SemanticRegistry::default();
        context.schema.include(child, parent).unwrap();
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner: parent,
                value: TypeExpr::Scalar(ScalarType::LiveEntityRef(parent)),
            })
            .unwrap();
        context
            .schema
            .define_field(FieldDef {
                id: scalar,
                owner: parent,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
        let mut source_state = DatabaseState::default();
        source_state.lifecycle.entities.extend([a, b]);
        source_state.lifecycle.roots.extend([a, b]);
        source_state
            .model
            .carriers
            .insert(parent, [a, b].into_iter().collect());
        source_state
            .model
            .carriers
            .insert(child, [b].into_iter().collect());
        source_state.model.fields.insert(
            (field, a),
            Value::LiveEntityRef {
                entity_type: child,
                id: b,
            },
        );
        source_state.model.fields.insert((scalar, a), Value::I64(1));
        let source = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            RevisionId::new(1),
            &context,
            &registry,
            source_state.clone_non_relation_state(),
            &source_state,
        )
        .unwrap();
        let mut target = source_state.clone();
        target.model.carriers.get_mut(&child).unwrap().remove(&b);
        // b remains a parent, but its actual child tag has been lost.
        assert!(
            source
                .derive_flat_mixed_successor1052(
                    RevisionId::new(2),
                    &registry,
                    &target.clone_non_relation_state(),
                    &[],
                    &target
                )
                .is_err()
        );
        target.lifecycle.entities.insert(c);
        target.lifecycle.roots.insert(c);
        target.model.carriers.get_mut(&parent).unwrap().insert(c);
        target.model.fields.insert(
            (field, a),
            Value::LiveEntityRef {
                entity_type: parent,
                id: c,
            },
        );
        target.model.fields.insert((scalar, a), Value::I64(2));
        target.model.fields.insert(
            (field, c),
            Value::LiveEntityRef {
                entity_type: parent,
                id: a,
            },
        );
        let next = source
            .derive_flat_mixed_successor1052(
                RevisionId::new(2),
                &registry,
                &target.clone_non_relation_state(),
                &[],
                &target,
            )
            .unwrap()
            .unwrap();
        let rebuilt = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            RevisionId::new(2),
            &context,
            &registry,
            target.clone_non_relation_state(),
            &target,
        )
        .unwrap();
        assert!(
            next.dense_type_extents()
                .equivalent_memberships1052(rebuilt.dense_type_extents())
        );
        for entity in [a, b, c] {
            assert_eq!(
                next.live_ref_sensitivity()
                    .consumers(next.dense_entity_ids().local(entity).unwrap()),
                rebuilt
                    .live_ref_sensitivity()
                    .consumers(rebuilt.dense_entity_ids().local(entity).unwrap())
            );
        }
        assert!(
            source
                .live_ref_sensitivity()
                .consumers(source.dense_entity_ids().local(b).unwrap())
                .is_some()
        );
        target.lifecycle.entities.remove(&c);
        target.lifecycle.roots.remove(&c);
        target.model.carriers.get_mut(&parent).unwrap().remove(&c);
        assert!(
            next.derive_flat_mixed_successor1052(
                RevisionId::new(3),
                &registry,
                &target.clone_non_relation_state(),
                &[],
                &target
            )
            .is_err()
        );
        target.model.fields.remove(&(field, a));
        target.model.fields.remove(&(field, c));
        assert!(
            next.derive_flat_mixed_successor1052(
                RevisionId::new(3),
                &registry,
                &target.clone_non_relation_state(),
                &[],
                &target
            )
            .unwrap()
            .is_some()
        );
    }

    #[test]
    fn cont1062_sparse_fields_exact_acceptance_against_full_vmf() {
        let (parent, child, reference, scalar, unknown) = (
            SemanticId::new(106201),
            SemanticId::new(106202),
            SemanticId::new(106203),
            SemanticId::new(106204),
            SemanticId::new(106205),
        );
        let (a, b) = (EntityId::new(11), EntityId::new(22));
        let mut context = empty_context();
        let registry = SemanticRegistry::default();
        context.schema.include(child, parent).unwrap();
        context
            .schema
            .define_field(FieldDef {
                id: reference,
                owner: parent,
                value: TypeExpr::Option(Box::new(TypeExpr::Scalar(ScalarType::LiveEntityRef(
                    parent,
                )))),
            })
            .unwrap();
        context
            .schema
            .define_field(FieldDef {
                id: scalar,
                owner: child,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
        context
            .schema
            .add_field_rule(
                scalar,
                kernel_schema::FieldRule::I64Range {
                    min: Some(0),
                    max: Some(9),
                },
            )
            .unwrap();
        let reference_value = |tag, id| {
            Value::Option(Some(kernel_model::PayloadBox::new(Value::LiveEntityRef {
                entity_type: tag,
                id,
            })))
        };
        let mut base = DatabaseState::default();
        base.lifecycle.entities.extend([a, b]);
        base.lifecycle.roots.extend([a, b]);
        base.model
            .carriers
            .insert(parent, [a, b].into_iter().collect());
        base.model.carriers.insert(child, [b].into_iter().collect());
        base.model
            .fields
            .insert((reference, a), reference_value(child, b));
        base.model.fields.insert((scalar, b), Value::I64(1));
        let source = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            RevisionId::new(1),
            &context,
            &registry,
            base.clone_non_relation_state(),
            &base,
        )
        .unwrap();
        let zero = |s: &DatabaseState, candidate: &RowlessRevisionCandidate| {
            kernel_validation::dynamic_violation_measure(
                &context,
                &registry,
                s,
                candidate.dense_type_extents(),
            )
            .is_ok_and(|measure| measure.is_zero())
        };
        assert!(zero(&base, &source));
        let mut cases = 0;
        let mut valid_count = 0;
        for child_present in [false, true] {
            for target_present in [false, true] {
                for ref_mode in 0..6 {
                    for scalar_mode in 0..5 {
                        for unknown_present in [false, true] {
                            for rebuild_base in [false, true] {
                                let mut target = base.clone();
                                if !child_present || !target_present {
                                    target.model.carriers.get_mut(&child).unwrap().remove(&b);
                                }
                                if !target_present {
                                    target.model.carriers.get_mut(&parent).unwrap().remove(&b);
                                    target.lifecycle.entities.remove(&b);
                                    target.lifecycle.roots.remove(&b);
                                }
                                match ref_mode {
                                    0 => {}
                                    1 => {
                                        target.model.fields.remove(&(reference, a));
                                    }
                                    2 => {
                                        target
                                            .model
                                            .fields
                                            .insert((reference, a), Value::Option(None));
                                    }
                                    3 => {
                                        target
                                            .model
                                            .fields
                                            .insert((reference, a), reference_value(parent, b));
                                    }
                                    4 => {
                                        target
                                            .model
                                            .fields
                                            .insert((reference, a), reference_value(parent, a));
                                    }
                                    _ => {
                                        target.model.fields.insert((reference, a), Value::I64(1));
                                    }
                                }
                                match scalar_mode {
                                    0 => {}
                                    1 => {
                                        target.model.fields.remove(&(scalar, b));
                                    }
                                    2 => {
                                        target.model.fields.insert((scalar, b), Value::I64(7));
                                    }
                                    3 => {
                                        target.model.fields.insert((scalar, b), Value::I64(10));
                                    }
                                    _ => {
                                        target.model.fields.insert((scalar, b), Value::Bool(true));
                                    }
                                }
                                if unknown_present {
                                    target.model.fields.insert((unknown, a), Value::Unit);
                                }
                                if rebuild_base {
                                    target.model.fields = target
                                        .model
                                        .fields
                                        .iter()
                                        .map(|(k, v)| (*k, v.clone()))
                                        .collect::<BTreeMap<_, _>>()
                                        .into();
                                }
                                let full =
                                    RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                                        RevisionId::new(2),
                                        &context,
                                        &registry,
                                        target.clone_non_relation_state(),
                                        &target,
                                    );
                                let valid = full
                                    .as_ref()
                                    .is_ok_and(|candidate| zero(&target, candidate));
                                let sparse = source.derive_flat_mixed_successor1052(
                                    RevisionId::new(2),
                                    &registry,
                                    &target.clone_non_relation_state(),
                                    &[],
                                    &target,
                                );
                                assert_eq!(
                                    sparse.as_ref().is_ok_and(|r| r.is_some()),
                                    valid,
                                    "child={child_present} target={target_present} ref={ref_mode} scalar={scalar_mode} unknown={unknown_present} rebuilt={rebuild_base}"
                                );
                                if valid {
                                    valid_count += 1;
                                    let derived = sparse.unwrap().unwrap();
                                    let rebuilt = full.unwrap();
                                    assert!(
                                        derived.dense_type_extents().equivalent_memberships1052(
                                            rebuilt.dense_type_extents()
                                        )
                                    );
                                    for entity in [a, b] {
                                        let consumers = |candidate: &RowlessRevisionCandidate| {
                                            candidate.dense_entity_ids().local(entity).and_then(
                                                |local| {
                                                    candidate
                                                        .live_ref_sensitivity()
                                                        .consumers(local)
                                                },
                                            )
                                        };
                                        assert_eq!(consumers(&derived), consumers(&rebuilt));
                                    }
                                }
                                cases += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(cases, 480);
        assert!(valid_count > 0 && valid_count < cases);
        assert_eq!(source.non_relation_view().fields, &base.model.fields);
    }

    #[test]
    fn cont1057_flat_subtype_union_and_surviving_reference_oracle() {
        let (left, right, parent, child, relation, eq) = (
            SemanticId::new(105701),
            SemanticId::new(105702),
            SemanticId::new(105703),
            SemanticId::new(105704),
            SemanticId::new(105705),
            SemanticId::new(105706),
        );
        let (a, b) = (EntityId::new(31), EntityId::new(32));
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        context.schema.include(left, parent).unwrap();
        context.schema.include(right, parent).unwrap();
        context.schema.include(child, left).unwrap();
        context.environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(parent)),
        );
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(parent))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let kinds = [left, right, parent, child];
        let row = |kind, id| {
            vec![Value::LiveEntityRef {
                entity_type: kind,
                id,
            }]
        };
        let state = |mask: usize, tag| {
            let mut s = DatabaseState::default();
            s.lifecycle.entities.extend([a, b]);
            s.lifecycle.roots.extend([a, b]);
            for (i, kind) in kinds.into_iter().enumerate() {
                let mut members = vec![b];
                if mask & (1 << i) != 0 {
                    members.push(a);
                }
                s.model.carriers.insert(kind, members.into_iter().collect());
            }
            s.model
                .relations
                .insert(relation, vec![row(parent, b), row(tag, a)]);
            s
        };
        let vmf_zero = |s: &DatabaseState, extents: &DenseTypeExtents| {
            kernel_validation::dynamic_violation_measure(&context, &registry, s, extents)
                .unwrap()
                .is_zero()
        };
        let mut cases = 0;
        for tag in kinds {
            for before in 0..16 {
                let original = state(before, tag);
                let Ok(source) = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                    RevisionId::new(1),
                    &context,
                    &registry,
                    original.clone_non_relation_state(),
                    &original,
                ) else {
                    continue;
                };
                if !vmf_zero(&original, source.dense_type_extents()) {
                    continue;
                }
                for after in 0..16 {
                    let target = state(after, tag);
                    let full_basis =
                        RowlessRevisionCandidate::validate_checkpoint_nonrelation_basis1055(
                            &context,
                            &registry,
                            target.non_relation_view(),
                        )
                        .unwrap();
                    let basis = source
                        .derive_flat_membership_basis1057(
                            target.non_relation_view(),
                            cfmd_allocator::HistoryScratchAllocation,
                        )
                        .unwrap()
                        .unwrap();
                    assert!(basis.extents.equivalent_memberships1052(&full_basis.1));
                    assert!(Arc::ptr_eq(&basis.ids, &source.dense_basis.entities));
                    let full = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                        RevisionId::new(2),
                        &context,
                        &registry,
                        target.clone_non_relation_state(),
                        &target,
                    );
                    let valid = full
                        .as_ref()
                        .is_ok_and(|full| vmf_zero(&target, full.dense_type_extents()));
                    let derived = source.derive_flat_mixed_successor1052(
                        RevisionId::new(2),
                        &registry,
                        &target.clone_non_relation_state(),
                        &[],
                        &target,
                    );
                    assert_eq!(
                        derived.is_ok(),
                        valid,
                        "tag={tag:?}, before={before}, after={after}"
                    );
                    if valid {
                        let next = derived.unwrap().unwrap();
                        assert!(
                            next.dense_type_extents()
                                .equivalent_memberships1052(full.unwrap().dense_type_extents())
                        );
                    }
                    cases += 1;
                }
            }
        }
        assert!(cases >= 400, "tested {cases}");
        // Reference ranks must be from the target after removals, not HEAD.
        let original = state(3, left);
        let source = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            RevisionId::new(1),
            &context,
            &registry,
            original.clone_non_relation_state(),
            &original,
        )
        .unwrap();
        let mut target = state(2, left);
        target.model.relations.insert(relation, vec![row(left, a)]);
        let change = RowlessRelationChange1052 {
            relation,
            removed_positions: &[0],
            inserted: &[],
            inserted_handles: &[],
            replacements: &[],
            footprint: RelationMutationFootprint::full(),
        };
        assert!(
            source
                .derive_flat_mixed_successor1052(
                    RevisionId::new(2),
                    &registry,
                    &target.clone_non_relation_state(),
                    &[change],
                    &target
                )
                .is_err()
        );
        target
            .model
            .relations
            .insert(relation, vec![row(parent, b)]);
        let change = RowlessRelationChange1052 {
            relation,
            removed_positions: &[1],
            inserted: &[],
            inserted_handles: &[],
            replacements: &[],
            footprint: RelationMutationFootprint::full(),
        };
        assert!(
            source
                .derive_flat_mixed_successor1052(
                    RevisionId::new(2),
                    &registry,
                    &target.clone_non_relation_state(),
                    &[change],
                    &target
                )
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn formation_and_validation_projection_pin_full_schema_across_epochs() {
        let registry = SemanticRegistry::default();
        let original = empty_context();
        let source = Revision::build(
            RevisionId::new(1),
            &original,
            &registry,
            DatabaseState::default(),
        )
        .unwrap();
        let source_context = source.pinned_semantic_epoch();
        let projection = source.project_schema(&registry).unwrap();
        assert!(std::ptr::eq(projection.context(), source_context.as_ref()));
        assert!(std::ptr::eq(projection.registry(), &registry));

        let successor = Revision::build_monotone_object_successor(
            RevisionId::new(2),
            &source,
            &registry,
            source.state().clone(),
        )
        .unwrap();
        assert!(
            source
                .schema_binding()
                .same_authority(successor.schema_binding())
        );
        assert!(Arc::ptr_eq(
            &source_context,
            &successor.pinned_semantic_epoch()
        ));

        let mut next = original.clone();
        next.schema
            .define_type(SemanticId::new(867), TypeExpr::Scalar(ScalarType::I64))
            .unwrap();
        assert_eq!(original.revision(), next.revision());
        let migrated = Revision::build_with_source_frame(
            RevisionId::new(3),
            &next,
            &registry,
            successor.state().clone(),
            Some(&successor),
            None,
        )
        .unwrap();
        assert!(
            !successor
                .schema_binding()
                .same_authority(migrated.schema_binding())
        );
        assert_eq!(
            source.project_schema(&registry).unwrap().context(),
            &original
        );
        assert_eq!(migrated.project_schema(&registry).unwrap().context(), &next);
    }

    #[test]
    fn schema_binding_pins_data_successors_and_retained_migration_epochs() {
        let registry = SemanticRegistry::default();
        let context = empty_context();
        let source = Revision::build(
            RevisionId::new(1),
            &context,
            &registry,
            DatabaseState::default(),
        )
        .unwrap();
        let pinned = source.pinned_semantic_epoch();
        let head = source.semantic_head();
        assert!(
            source
                .schema_binding()
                .same_authority(head.schema_binding())
        );
        let successor = Revision::build_with_source_frame(
            RevisionId::new(2),
            &context,
            &registry,
            source.state().clone(),
            Some(&source),
            None,
        )
        .unwrap();
        assert!(
            source
                .schema_binding()
                .same_authority(successor.schema_binding())
        );
        assert!(Arc::ptr_eq(&pinned, &successor.pinned_semantic_epoch()));

        let mut altered = context.clone();
        altered
            .schema
            .define_type(SemanticId::new(123), TypeExpr::Scalar(ScalarType::I64))
            .unwrap();
        assert_eq!(context.revision(), altered.revision());
        let migrated = Revision::build_with_source_frame(
            RevisionId::new(3),
            &altered,
            &registry,
            successor.state().clone(),
            Some(&successor),
            None,
        )
        .unwrap();
        assert!(
            !successor
                .schema_binding()
                .same_authority(migrated.schema_binding())
        );
        assert_eq!(source.semantic_context(), &context);
        assert_eq!(migrated.semantic_context(), &altered);
        assert_eq!(head.semantic_context(), &context);
        let independent = kernel_semantics::SchemaAuthority::certify(&context, &registry).unwrap();
        let mut candidate = source.into_rowless_candidate();
        assert!(!candidate.schema_binding().same_authority(&independent));
        candidate
            .bind_equal_schema1076(&independent, &registry)
            .unwrap();
        assert!(candidate.schema_binding().same_authority(&independent));
        let forged = kernel_semantics::SchemaAuthority::certify(&altered, &registry).unwrap();
        assert!(candidate.bind_equal_schema1076(&forged, &registry).is_err());
        assert!(candidate.schema_binding().same_authority(&independent));
    }

    #[test]
    fn append_only_object_proof_requires_retained_exact_carrier_identity() {
        let relation = SemanticId::new(192);
        let equivalence = SemanticId::new(193);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let mut state = DatabaseState::default();
        state.model.relations.insert(relation, Vec::new());
        let root = Revision::build(RevisionId::new(10), &context, &registry, state).unwrap();
        let create = |revision, slot, value| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(vec![Value::I64(value)]),
                revision,
                StableRowHandle {
                    slot,
                    generation: 0,
                },
                Arc::<[CarrierSemanticCoordinate]>::from([]),
            ))
        };
        let first = create(root.id(), 0, 10);
        let mut seed = root.relation_update_candidate();
        seed.replace_relation_carriers(relation, vec![first])
            .unwrap();
        let source = seed.build(RevisionId::new(11), &registry).unwrap();
        let added = create(RevisionId::new(12), 1, 20);
        let mut update = source.relation_update_candidate();
        update
            .patch_relation_carriers(relation, &[], vec![Arc::clone(&added)])
            .unwrap();
        let target = update.build(RevisionId::new(12), &registry).unwrap();
        let deltas = BTreeMap::from([(
            relation,
            kernel_query::RelationDelta {
                inserted: vec![vec![Value::I64(20)]],
                removed: vec![],
                result_type: kernel_query::RelType {
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![equivalence],
                    },
                },
            },
        )]);
        let effect = |carrier| {
            CarrierCommitEffect::new(
                source.id(),
                target.id(),
                vec![CarrierMutation::Create { new: carrier }],
            )
        };
        assert!(
            CertifiedMixedTransitionProof::from_validated_append_only_object_successor(
                &source,
                &target,
                &deltas,
                effect(Arc::clone(&added)),
            )
            .is_some()
        );
        assert!(
            CertifiedMixedTransitionProof::from_validated_append_only_object_successor(
                &source,
                &target,
                &deltas,
                effect(create(target.id(), 99, 20)),
            )
            .is_none(),
            "same value but wrong occurrence must be rejected"
        );
        let mut forged = deltas.clone();
        forged.get_mut(&relation).unwrap().inserted[0][0] = Value::I64(99);
        assert!(
            CertifiedMixedTransitionProof::from_validated_append_only_object_successor(
                &source,
                &target,
                &forged,
                effect(added),
            )
            .is_none()
        );
    }

    #[test]
    fn certified_mixed_transition_proof_binds_exact_delta_payload() {
        let source = RevisionId::new(41);
        let target = RevisionId::new(42);
        let relation = SemanticId::new(9);
        let result_type = kernel_query::RelType {
            columns: Vec::new(),
            semantics: RelationSemantics::Bag {
                column_equivalences: Vec::new(),
            },
        };
        let delta = kernel_query::RelationDelta {
            inserted: Vec::new(),
            removed: vec![Vec::new()],
            result_type: result_type.clone(),
        };
        let exact = BTreeMap::from([(relation, delta.clone())]);
        let old = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(Vec::new()),
            source,
            StableRowHandle {
                slot: 3,
                generation: 0,
            },
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        ));
        let proof = CertifiedMixedTransitionProof {
            source_advances: BTreeMap::new(),
            carrier_effect: CarrierCommitEffect::new(
                source,
                target,
                vec![CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        source,
                        kernel_model::CarrierOwner::Relation(relation),
                        old.occurrence(),
                    ),
                    old,
                }],
            ),
        };

        assert!(proof.certifies_relation_deltas(source, target, &exact));
        let changed = BTreeMap::from([(
            relation,
            kernel_query::RelationDelta {
                inserted: vec![Vec::new()],
                removed: delta.removed,
                result_type,
            },
        )]);
        assert!(!proof.certifies_relation_deltas(source, target, &changed));
        assert!(!proof.certifies_relation_deltas(RevisionId::new(40), target, &exact));
        assert!(!proof.certifies_relation_deltas(source, RevisionId::new(43), &exact));
    }

    #[test]
    fn construction_always_runs_registry_and_typed_validation() {
        let entity_type = SemanticId::new(1);
        let field = SemanticId::new(2);
        let entity = EntityId::new(10);
        let mut context = empty_context();
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner: entity_type,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
        let mut state = DatabaseState {
            model: FiniteModel::default(),
            ..DatabaseState::default()
        };
        state.lifecycle.entities.insert(entity);
        state.lifecycle.roots.insert(entity);
        state
            .model
            .carriers
            .insert(entity_type, [entity].into_iter().collect());
        state
            .model
            .fields
            .insert((field, entity), Value::Text("wrong".into()));

        let error = Revision::build(
            RevisionId::new(1),
            &context,
            &SemanticRegistry::default(),
            state,
        )
        .unwrap_err();
        assert!(matches!(error, RevisionError::InvalidTypedModel(_)));
    }

    #[test]
    fn cont385_borrowed_rowless_checkpoint_projection_matches_consuming_semantics() {
        let context = empty_context();
        let registry = SemanticRegistry::default();
        let revision = Revision::build(
            RevisionId::new(385),
            &context,
            &registry,
            DatabaseState::default(),
        )
        .unwrap();
        let borrowed = revision.clone_rowless_candidate_without_rows();
        let consumed = revision.into_rowless_candidate();
        assert_eq!(borrowed.id(), consumed.id());
        assert_eq!(borrowed.semantic_context(), consumed.semantic_context());
        assert_eq!(
            borrowed.model_rule_witnesses(),
            consumed.model_rule_witnesses()
        );
        assert_eq!(
            borrowed.non_relation_view().carriers,
            consumed.non_relation_view().carriers
        );
        assert_eq!(
            borrowed.non_relation_view().fields,
            consumed.non_relation_view().fields
        );
        assert_eq!(
            borrowed.non_relation_view().lifecycle,
            consumed.non_relation_view().lifecycle
        );
        assert!(Arc::ptr_eq(
            &borrowed.dense_entity_ids(),
            &consumed.dense_entity_ids()
        ));
    }

    #[test]
    fn cont364_consuming_rowless_revision_preserves_exact_semantic_witnesses() {
        let context = empty_context();
        let registry = SemanticRegistry::default();
        let revision = Revision::build(
            RevisionId::new(364),
            &context,
            &registry,
            DatabaseState::default(),
        )
        .unwrap();
        let head = revision.semantic_head();
        let witnesses = revision.model_rule_witnesses().clone();
        let basis = revision.dense_entity_ids();
        let rowless = revision.into_rowless_candidate();
        assert_eq!(rowless.id(), head.id());
        assert_eq!(rowless.semantic_context(), &context);
        assert_eq!(rowless.schema_binding(), head.schema_binding());
        assert_eq!(rowless.model_rule_witnesses(), &witnesses);
        assert!(Arc::ptr_eq(&rowless.dense_entity_ids(), &basis));
        assert_eq!(rowless.non_relation_view().fields.len(), 0);
        assert_eq!(RevisionSemanticAuthority::id(&rowless), head.id());
    }

    #[test]
    fn revision_pins_full_context_not_only_numeric_ids() {
        let context = empty_context();
        let revision = Revision::build(
            RevisionId::new(1),
            &context,
            &SemanticRegistry::default(),
            DatabaseState::default(),
        )
        .unwrap();
        assert_eq!(revision.semantic_context(), &context);
        assert_eq!(revision.semantic_revision(), context.revision());
    }

    #[test]
    fn revision_owns_one_shared_dense_identity_projection_for_physical_derivatives() {
        let context = empty_context();
        let first = EntityId::new(10);
        let second = EntityId::new(20);
        let mut state = DatabaseState::default();
        state.lifecycle.entities.extend([first, second]);
        state.lifecycle.roots.insert(first);
        state.lifecycle.insert_keeps_alive(first, second);
        let revision = Revision::build(
            RevisionId::new(1),
            &context,
            &SemanticRegistry::default(),
            state,
        )
        .unwrap();

        let left = revision.dense_entity_ids();
        let right = revision.dense_entity_ids();
        assert!(Arc::ptr_eq(&left, &right));
        assert_eq!(left.local(first).unwrap().index(), 0);
        assert_eq!(left.local(second).unwrap().index(), 1);
        assert_eq!(revision.dense_lifecycle().live_count(), 2);
    }

    #[test]
    fn historical_set_index_certifies_fresh_and_rejects_existing_and_mismatched_source() {
        let relation = kernel_types::SemanticId::new(9821);
        let equivalence = kernel_types::SemanticId::new(9822);
        let kind = kernel_types::SemanticId::new(9823);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(
            kernel_semantics::EquivalenceModule::HistoricalEntityIdExact(kind),
        );
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![kernel_schema::TypeExpr::Scalar(
                    kernel_schema::ScalarType::HistoricalEntityId(kind),
                )],
                semantics: kernel_schema::RelationSemantics::Set {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let old_id = kernel_types::EntityId::new(17);
        let new_id = kernel_types::EntityId::new(23);
        let row = |id| {
            vec![kernel_model::Value::HistoricalEntityId {
                entity_type: kind,
                id,
            }]
        };
        let mut source = DatabaseState::default();
        source.model.relations.insert(relation, vec![row(old_id)]);
        let result_type = kernel_query::RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let source_id = RevisionId::new(7);
        let witness = kernel_query::RelationBaseWitness::build(
            source_id,
            relation,
            &[row(old_id)],
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        assert_eq!(witness.historical_entity_occurrence_count(0, old_id), 1);
        assert_eq!(witness.historical_entity_occurrence_count(0, new_id), 0);
        assert!(Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[row(new_id)],
            source_id,
            Some(&witness),
        ));
        assert!(!Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[row(old_id)],
            source_id,
            Some(&witness),
        ));
        assert!(!Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[row(new_id), row(new_id)],
            source_id,
            Some(&witness),
        ));
        // Wrong source revision must take the ordinary source-row oracle.
        assert!(!Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[row(old_id)],
            RevisionId::new(8),
            Some(&witness),
        ));
        assert!(Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[row(new_id)],
            RevisionId::new(8),
            Some(&witness),
        ));
    }

    #[test]
    fn cont210_nonreferencing_field_update_reuses_dense_basis_and_matches_full_oracle() {
        let entity_type = SemanticId::new(21001);
        let field = SemanticId::new(21002);
        let context = {
            let mut context = empty_context();
            context
                .schema
                .define_field(FieldDef {
                    id: field,
                    owner: entity_type,
                    value: TypeExpr::Scalar(ScalarType::I64),
                })
                .unwrap();
            context
        };
        let registry = SemanticRegistry::default();
        let mut base = DatabaseState::default();
        let mut members = Vec::new();
        for n in 1..=2048_u128 {
            let id = EntityId::new(n);
            members.push(id);
            base.lifecycle.entities.insert(id);
            base.lifecycle.roots.insert(id);
            base.model.fields.insert((field, id), Value::I64(n as i64));
        }
        base.model
            .carriers
            .insert(entity_type, members.into_iter().collect());
        let source = Revision::build(RevisionId::new(1), &context, &registry, base).unwrap();
        let mut next = source.state().clone();
        next.model
            .fields
            .insert((field, EntityId::new(1024)), Value::I64(-17));
        let actual = Revision::build_monotone_object_successor(
            RevisionId::new(2),
            &source,
            &registry,
            next.clone(),
        )
        .unwrap();
        let oracle = Revision::build(RevisionId::new(2), &context, &registry, next).unwrap();
        assert_eq!(actual, oracle);
        assert!(Arc::ptr_eq(&actual.dense_basis, &source.dense_basis));

        let mut invalid = source.state().clone();
        invalid
            .model
            .fields
            .insert((field, EntityId::new(1024)), Value::Text("bad".into()));
        assert_eq!(
            Revision::build_monotone_object_successor(
                RevisionId::new(3),
                &source,
                &registry,
                invalid.clone()
            )
            .unwrap_err(),
            Revision::build(RevisionId::new(3), &context, &registry, invalid).unwrap_err()
        );

        let mut dangling_owner = source.state().clone();
        dangling_owner
            .model
            .fields
            .insert((field, EntityId::new(99999)), Value::I64(23));
        let candidate = Revision::build_monotone_object_successor(
            RevisionId::new(4),
            &source,
            &registry,
            dangling_owner.clone(),
        )
        .unwrap();
        let oracle =
            Revision::build(RevisionId::new(4), &context, &registry, dangling_owner).unwrap();
        assert_eq!(candidate, oracle);
        assert!(!Arc::ptr_eq(&candidate.dense_basis, &source.dense_basis));
    }

    #[test]
    #[ignore = "CONT210 source-relative field benchmark"]
    fn cont210_nonreferencing_field_build_benchmark() {
        use std::hint::black_box;
        use std::time::Instant;
        let entity_type = SemanticId::new(21001);
        let field = SemanticId::new(21002);
        let mut context = empty_context();
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner: entity_type,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
        let registry = SemanticRegistry::default();
        for n in [1024_usize, 4096, 16384] {
            let mut state = DatabaseState::default();
            let mut members = Vec::new();
            for i in 1..=n {
                let entity = EntityId::new(i as u128);
                members.push(entity);
                state.lifecycle.entities.insert(entity);
                state.lifecycle.roots.insert(entity);
                state
                    .model
                    .fields
                    .insert((field, entity), Value::I64(i as i64));
            }
            state
                .model
                .carriers
                .insert(entity_type, members.into_iter().collect());
            let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
            let mut target = source.state().clone();
            target
                .model
                .fields
                .insert((field, EntityId::new(1)), Value::I64(-9));
            let mut fast = Vec::new();
            let mut full = Vec::new();
            for iteration in 0..12 {
                for optimized in if iteration % 2 == 0 {
                    [false, true]
                } else {
                    [true, false]
                } {
                    let state = black_box(target.clone());
                    let start = Instant::now();
                    let result = if optimized {
                        Revision::build_monotone_object_successor(
                            RevisionId::new(2),
                            &source,
                            &registry,
                            state,
                        )
                        .unwrap()
                    } else {
                        Revision::build(RevisionId::new(2), &context, &registry, state).unwrap()
                    };
                    let elapsed = start.elapsed().as_micros();
                    black_box(result);
                    if optimized {
                        fast.push(elapsed)
                    } else {
                        full.push(elapsed)
                    }
                }
            }
            fast.sort_unstable();
            full.sort_unstable();
            println!(
                "CONT210_FIELD|n={n}|full_us={}|source_us={}",
                full[6], fast[6]
            );
        }
    }

    #[test]
    fn cont211_mixed_field_and_relation_delta_matches_full_oracle() {
        let field = SemanticId::new(21101);
        let entity_type = SemanticId::new(21102);
        let relation = SemanticId::new(21103);
        let equivalence = SemanticId::new(21104);
        let mut context = empty_context();
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner: entity_type,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let mut base = DatabaseState::default();
        for n in 1..=256_u128 {
            let entity = EntityId::new(n);
            base.lifecycle.entities.insert(entity);
            base.lifecycle.roots.insert(entity);
            base.model
                .fields
                .insert((field, entity), Value::I64(n as i64));
        }
        base.model
            .carriers
            .insert(entity_type, (1..=256_u128).map(EntityId::new).collect());
        base.model
            .relations
            .insert(relation, vec![vec![Value::I64(4)], vec![Value::I64(7)]]);
        let source = Revision::build(RevisionId::new(1), &context, &registry, base).unwrap();

        let mut changed = source.state().clone();
        changed
            .model
            .fields
            .insert((field, EntityId::new(7)), Value::I64(999));
        changed
            .model
            .relations
            .insert(relation, vec![vec![Value::I64(4)], vec![Value::I64(12)]]);
        let fast = Revision::build_monotone_object_successor(
            RevisionId::new(2),
            &source,
            &registry,
            changed.clone(),
        )
        .unwrap();
        let oracle =
            Revision::build(RevisionId::new(2), &context, &registry, changed.clone()).unwrap();
        assert_eq!(fast, oracle);
        assert!(Arc::ptr_eq(&fast.dense_basis, &source.dense_basis));
        assert_eq!(
            source.state().model.fields.get(&(field, EntityId::new(7))),
            Some(&Value::I64(7))
        );

        changed
            .model
            .relations
            .insert(relation, vec![vec![Value::Text("invalid".into())]]);
        assert_eq!(
            Revision::build_monotone_object_successor(
                RevisionId::new(3),
                &source,
                &registry,
                changed.clone()
            )
            .unwrap_err(),
            Revision::build(RevisionId::new(3), &context, &registry, changed).unwrap_err(),
        );
        let mut invalid_field = source.state().clone();
        invalid_field
            .model
            .fields
            .insert((field, EntityId::new(7)), Value::Text("invalid".into()));
        invalid_field
            .model
            .relations
            .insert(relation, vec![vec![Value::I64(15)]]);
        assert_eq!(
            Revision::build_monotone_object_successor(
                RevisionId::new(4),
                &source,
                &registry,
                invalid_field.clone()
            )
            .unwrap_err(),
            Revision::build(RevisionId::new(4), &context, &registry, invalid_field).unwrap_err(),
        );
    }

    #[test]
    #[ignore = "CONT211 matched mixed relation and field benchmark"]
    fn cont211_mixed_field_relation_build_benchmark() {
        use std::{hint::black_box, time::Instant};
        let field = SemanticId::new(21111);
        let entity_type = SemanticId::new(21112);
        let relation = SemanticId::new(21113);
        let equivalence = SemanticId::new(21114);
        let mut context = empty_context();
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner: entity_type,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        for n in [1024_usize, 4096, 16384] {
            let mut state = DatabaseState::default();
            let mut members = Vec::with_capacity(n);
            for i in 1..=n {
                let entity = EntityId::new(i as u128);
                members.push(entity);
                state.lifecycle.entities.insert(entity);
                state.lifecycle.roots.insert(entity);
                state
                    .model
                    .fields
                    .insert((field, entity), Value::I64(i as i64));
            }
            state
                .model
                .carriers
                .insert(entity_type, members.into_iter().collect());
            state
                .model
                .relations
                .insert(relation, vec![vec![Value::I64(12)]]);
            let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
            let mut target = source.state().clone();
            target
                .model
                .fields
                .insert((field, EntityId::new(1)), Value::I64(-12));
            target
                .model
                .relations
                .insert(relation, vec![vec![Value::I64(13)]]);
            let mut optimized = Vec::new();
            let mut full = Vec::new();
            for iteration in 0..12 {
                for faster in if iteration % 2 == 0 {
                    [false, true]
                } else {
                    [true, false]
                } {
                    let candidate = black_box(target.clone());
                    let start = Instant::now();
                    let result = if faster {
                        Revision::build_monotone_object_successor(
                            RevisionId::new(2),
                            &source,
                            &registry,
                            candidate,
                        )
                        .unwrap()
                    } else {
                        Revision::build(RevisionId::new(2), &context, &registry, candidate).unwrap()
                    };
                    let elapsed = start.elapsed().as_nanos();
                    black_box(result);
                    if faster {
                        optimized.push(elapsed);
                    } else {
                        full.push(elapsed);
                    }
                }
            }
            optimized.sort_unstable();
            full.sort_unstable();
            println!(
                "CONT211_MIXED|n={n}|oracle_ns={}|source_ns={}",
                full[6], optimized[6]
            );
        }
    }

    #[test]
    fn monotone_object_frame_matches_full_canonical_build_and_rechecks_changed_rows() {
        let relation = SemanticId::new(2391);
        let equivalence = SemanticId::new(2392);
        let owner_type = SemanticId::new(2393);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let old_id = EntityId::new(200);
        let new_id = EntityId::new(300);
        let mut base = DatabaseState::default();
        base.model
            .carriers
            .insert(owner_type, [old_id].into_iter().collect());
        base.lifecycle.entities.insert(old_id);
        base.lifecycle.roots.insert(old_id);
        base.model
            .relations
            .insert(relation, vec![vec![Value::I64(42)]]);
        let source = Revision::build(RevisionId::new(1), &context, &registry, base).unwrap();

        let mut extended = source.state().clone();
        extended
            .model
            .carriers
            .get_mut(&owner_type)
            .unwrap()
            .insert(new_id);
        extended.lifecycle.entities.insert(new_id);
        extended.lifecycle.roots.insert(new_id);
        let fast = Revision::build_monotone_object_successor(
            RevisionId::new(2),
            &source,
            &registry,
            extended.clone(),
        )
        .unwrap();
        let oracle =
            Revision::build(RevisionId::new(2), &context, &registry, extended.clone()).unwrap();
        assert_eq!(fast, oracle);
        assert!(fast.certifies_unchanged_relation_rows_from(&source, relation));

        extended
            .model
            .relations
            .insert(relation, vec![vec![Value::Text("bad".into())]]);
        let fast_error = Revision::build_monotone_object_successor(
            RevisionId::new(3),
            &source,
            &registry,
            extended.clone(),
        )
        .unwrap_err();
        let oracle_error =
            Revision::build(RevisionId::new(3), &context, &registry, extended).unwrap_err();
        assert_eq!(fast_error, oracle_error);

        let mut narrowed = source.state().clone();
        narrowed
            .model
            .carriers
            .get_mut(&owner_type)
            .unwrap()
            .remove(&old_id);
        narrowed.lifecycle.roots.remove(&old_id);
        narrowed.lifecycle.entities.remove(&old_id);
        let fast = Revision::build_monotone_object_successor(
            RevisionId::new(4),
            &source,
            &registry,
            narrowed.clone(),
        );
        let oracle = Revision::build(RevisionId::new(4), &context, &registry, narrowed);
        assert_eq!(fast, oracle);
    }

    #[test]
    fn set_append_certificate_requires_fresh_exact_entity_identity() {
        let relation = SemanticId::new(8001);
        let eq = SemanticId::new(8002);
        let kind = SemanticId::new(8003);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(kind));
        context.environment.pin_module(eq, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(kind))],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let existing = EntityId::new(100);
        let new = EntityId::new(50);
        let mut source = DatabaseState::default();
        source.lifecycle.entities.insert(existing);
        source.lifecycle.roots.insert(existing);
        source
            .model
            .carriers
            .insert(kind, [existing].into_iter().collect());
        let row = |id| {
            vec![Value::LiveEntityRef {
                entity_type: kind,
                id,
            }]
        };
        assert!(Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[row(new)],
            RevisionId::new(1),
            None,
        ));
        assert!(!Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[row(existing)],
            RevisionId::new(1),
            None,
        ));
        assert!(!Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[row(new), row(new)],
            RevisionId::new(1),
            None,
        ));
        assert!(!Revision::set_append_fresh_identity_certified(
            &source,
            &context,
            &registry,
            relation,
            &[vec![Value::I64(50)]],
            RevisionId::new(1),
            None,
        ));
    }

    #[test]
    fn relation_frame_reused_live_refs_preserves_dense_remapping_and_cleanup() {
        let relation = SemanticId::new(2401);
        let eq = SemanticId::new(2402);
        let kind = SemanticId::new(2403);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(kind));
        context.environment.pin_module(eq, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(kind))],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let existing = EntityId::new(200);
        let mut base = DatabaseState::default();
        base.model
            .carriers
            .insert(kind, [existing].into_iter().collect());
        base.lifecycle.entities.insert(existing);
        base.lifecycle.roots.insert(existing);
        base.model.relations.insert(
            relation,
            vec![vec![Value::LiveEntityRef {
                entity_type: kind,
                id: existing,
            }]],
        );
        let source = Revision::build(RevisionId::new(1), &context, &registry, base).unwrap();
        for new_id in [EntityId::new(100), EntityId::new(300)] {
            let mut next = source.state().clone();
            next.lifecycle.entities.insert(new_id);
            next.lifecycle.roots.insert(new_id);
            next.model.carriers.get_mut(&kind).unwrap().insert(new_id);
            let fast = Revision::build_monotone_object_successor(
                RevisionId::new(2),
                &source,
                &registry,
                next.clone(),
            )
            .unwrap();
            let oracle = Revision::build(RevisionId::new(2), &context, &registry, next).unwrap();
            assert_eq!(fast.state(), oracle.state());
            assert_eq!(fast.schema_binding(), oracle.schema_binding());
            for entity in [existing, new_id] {
                assert_eq!(
                    fast.dense_lifecycle().live_entities().contains(&entity),
                    oracle.dense_lifecycle().live_entities().contains(&entity)
                );
                assert_eq!(
                    fast.dense_type_extents().contains(entity, kind),
                    oracle.dense_type_extents().contains(entity, kind)
                );
            }
        }
        let mut orphan = source.state().clone();
        orphan.lifecycle.roots.remove(&existing);
        orphan.lifecycle.entities.remove(&existing);
        orphan
            .model
            .carriers
            .get_mut(&kind)
            .unwrap()
            .remove(&existing);
        let fast = Revision::build_monotone_object_successor(
            RevisionId::new(3),
            &source,
            &registry,
            orphan.clone(),
        );
        let oracle = Revision::build(RevisionId::new(3), &context, &registry, orphan);
        assert_eq!(fast, oracle);
    }

    #[test]
    fn relation_update_reuses_revision_local_derivatives_and_rejects_static_changes() {
        let relation = SemanticId::new(90);
        let equivalence = SemanticId::new(91);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let mut state = DatabaseState::default();
        state
            .model
            .relations
            .insert(relation, vec![vec![Value::I64(1)]]);
        let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        assert!(source.certifies_unchanged_relation_rows_from(&source, relation));
        let source_ids = source.dense_entity_ids();

        let mut target_state = source.state().clone();
        target_state
            .model
            .relations
            .insert(relation, vec![vec![Value::I64(2)]]);
        let target = Revision::build_relation_update(
            RevisionId::new(2),
            &source,
            &registry,
            target_state,
            &BTreeSet::from([relation]),
        )
        .unwrap();
        assert!(!target.certifies_unchanged_relation_rows_from(&source, relation));
        assert!(Arc::ptr_eq(&source_ids, &target.dense_entity_ids()));
        assert!(Arc::ptr_eq(&source.dense_basis, &target.dense_basis));
        assert!(target.certifies_relation_only_from(&source, &BTreeSet::from([relation])));
        assert!(!target.certifies_relation_only_from(&source, &BTreeSet::new()));
        assert_eq!(
            source.dense_type_extents().entity_count(),
            target.dense_type_extents().entity_count(),
        );

        let append_target = Revision::build_append_only_bag_relations(
            RevisionId::new(4),
            &target,
            &registry,
            &[(relation, vec![vec![Value::I64(3)]])],
        )
        .unwrap();
        assert!(!append_target.certifies_unchanged_relation_rows_from(&target, relation));
        assert!(Arc::ptr_eq(&target.dense_basis, &append_target.dense_basis));
        assert!(append_target.certifies_relation_only_from(&target, &BTreeSet::from([relation])));
        assert!(!append_target.certifies_relation_only_from(&source, &BTreeSet::from([relation])));

        let independently_rebuilt = Revision::build(
            RevisionId::new(2),
            &context,
            &registry,
            target.state().clone(),
        )
        .unwrap();
        assert!(independently_rebuilt.certifies_unchanged_relation_rows_from(&target, relation));
        assert!(
            !independently_rebuilt
                .certifies_relation_only_from(&source, &BTreeSet::from([relation]))
        );

        let mut invalid = target.state().clone();
        invalid.lifecycle.entities.insert(EntityId::new(999));
        assert_eq!(
            Revision::build_relation_update(
                RevisionId::new(3),
                &target,
                &registry,
                invalid,
                &BTreeSet::from([relation]),
            ),
            Err(RevisionError::InvalidRelationOnlyTransition),
        );
    }

    #[test]
    fn append_only_bag_fast_path_still_enforces_model_rules_on_full_target() {
        let relation = SemanticId::new(180);
        let equivalence = SemanticId::new(181);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        context
            .schema
            .add_model_rule(kernel_schema::ModelRuleExpr::RelationExactMeasure {
                constraint: kernel_schema::ExactMeasureConstraint::Range {
                    measure: kernel_schema::ExactAggregateMeasureExpr::Count {
                        relation,
                        predicate: kernel_schema::SemanticRuleExpr::True,
                    },
                    range: kernel_schema::ExactAggregateRange::Count {
                        min: 0,
                        max: Some(1),
                    },
                },
            })
            .unwrap();
        let mut state = DatabaseState::default();
        state
            .model
            .relations
            .insert(relation, vec![vec![Value::I64(1)]]);
        let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        assert!(matches!(
            Revision::build_append_only_bag_relations(
                RevisionId::new(2),
                &source,
                &registry,
                &[(relation, vec![vec![Value::I64(2)]])],
            ),
            Err(RevisionError::InvalidTypedModel(
                ValidationError::ModelRuleViolation { rule_index: 0 }
            ))
        ));
    }

    #[test]
    fn append_only_bag_fast_path_advances_future_live_ref_row_coordinates() {
        let person = SemanticId::new(182);
        let relation = SemanticId::new(183);
        let inner_equivalence = SemanticId::new(184);
        let option_equivalence = SemanticId::new(185);
        let target = EntityId::new(10);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(person));
        context.environment.pin_module(inner_equivalence, digest);
        context
            .schema
            .define_structural_equivalence(
                option_equivalence,
                StructuralEquivalenceDef::Option {
                    inner: inner_equivalence,
                },
            )
            .unwrap();
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Option(Box::new(TypeExpr::Scalar(
                    ScalarType::LiveEntityRef(person),
                )))],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![option_equivalence],
                },
            })
            .unwrap();

        let mut state = DatabaseState::default();
        state.lifecycle.entities.insert(target);
        state.lifecycle.roots.insert(target);
        state
            .model
            .carriers
            .insert(person, [target].into_iter().collect());
        state
            .model
            .relations
            .insert(relation, vec![vec![Value::Option(None)]]);
        let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        let appended = Revision::build_append_only_bag_relations(
            RevisionId::new(2),
            &source,
            &registry,
            &[(relation, vec![vec![Value::Option(None)]])],
        )
        .unwrap();

        let inserted = vec![vec![Value::Option(Some(kernel_model::PayloadBox::new(
            Value::LiveEntityRef {
                entity_type: person,
                id: target,
            },
        )))]];
        let advanced = appended
            .live_ref_sensitivity
            .with_relation_delta(relation, &[], &inserted, &appended.dense_basis.entities)
            .unwrap();
        let target_local = appended.dense_basis.entities.local(target).unwrap();
        assert_eq!(
            advanced
                .consumers(target_local)
                .unwrap()
                .relation_rows()
                .get(&relation),
            Some(&BTreeSet::from([2]))
        );
    }

    #[test]
    fn relation_candidate_maintains_model_rule_witnesses_from_exact_delta() {
        let relation = SemanticId::new(185);
        let equivalence = SemanticId::new(186);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let column = context.schema.relation_column_id(relation, 0).unwrap();
        context
            .schema
            .add_model_rule(kernel_schema::ModelRuleExpr::RelationExactMeasure {
                constraint: kernel_schema::ExactMeasureConstraint::Range {
                    measure: kernel_schema::ExactAggregateMeasureExpr::Count {
                        relation,
                        predicate: (kernel_schema::SemanticRuleExpr::I64Range {
                            value: kernel_schema::RuleValueExpr::Field(column),
                            min: Some(0),
                            max: Some(10),
                        })
                        .negate(),
                    },
                    range: kernel_schema::ExactAggregateRange::Count {
                        min: 0,
                        max: Some(0),
                    },
                },
            })
            .unwrap();
        let mut state = DatabaseState::default();
        state
            .model
            .relations
            .insert(relation, vec![vec![Value::I64(1)], vec![Value::I64(2)]]);
        let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();

        let mut candidate = source.relation_update_candidate();
        candidate
            .patch_relation_rows_with_footprint(
                relation,
                &[1],
                vec![vec![Value::I64(3)]],
                RelationMutationFootprint::fields([column]),
            )
            .unwrap();
        let target = candidate.build(RevisionId::new(2), &registry).unwrap();
        let rebuilt =
            kernel_validation::ModelRuleWitnessState::build(&context, &registry, target.state())
                .unwrap();
        assert_eq!(target.model_rule_witnesses(), &rebuilt);

        let mut invalid = target.relation_update_candidate();
        invalid
            .patch_relation_rows_with_footprint(
                relation,
                &[1],
                vec![vec![Value::I64(99)]],
                RelationMutationFootprint::fields([column]),
            )
            .unwrap();
        assert!(matches!(
            invalid.build(RevisionId::new(3), &registry),
            Err(RevisionError::InvalidTypedModel(
                ValidationError::ModelRuleViolation { rule_index: 0 }
            ))
        ));
    }

    #[test]
    fn cont214_source_bound_mixed_update_maintains_relation_model_rules() {
        use kernel_query::{RelType, RelationBaseWitness, RelationDelta};
        use kernel_schema::{
            ExactAggregateMeasureExpr, ExactAggregateRange, ExactMeasureConstraint,
        };
        use kernel_schema::{ModelRuleExpr, RuleValueExpr, SemanticRuleExpr};

        let relation = SemanticId::new(21401);
        let eq = SemanticId::new(21402);
        let kind = SemanticId::new(21403);
        let field = SemanticId::new(21404);
        let entity = EntityId::new(101);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(eq, digest);
        let relation_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        };
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: relation_type.columns.clone(),
                semantics: relation_type.semantics.clone(),
            })
            .unwrap();
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner: kind,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
        let column = context.schema.relation_column_id(relation, 0).unwrap();
        context
            .schema
            .add_model_rule(ModelRuleExpr::RelationExactMeasure {
                constraint: ExactMeasureConstraint::Range {
                    measure: ExactAggregateMeasureExpr::Count {
                        relation,
                        predicate: (SemanticRuleExpr::I64Range {
                            value: RuleValueExpr::Field(column),
                            min: Some(0),
                            max: Some(10),
                        })
                        .negate(),
                    },
                    range: ExactAggregateRange::Count {
                        min: 0,
                        max: Some(0),
                    },
                },
            })
            .unwrap();
        let original_rows = vec![vec![Value::I64(2)], vec![Value::I64(3)]];
        let mut base = DatabaseState::default();
        base.lifecycle.entities.insert(entity);
        base.lifecycle.roots.insert(entity);
        base.model
            .carriers
            .insert(kind, [entity].into_iter().collect());
        base.model.fields.insert((field, entity), Value::I64(11));
        base.model.relations.insert(relation, original_rows.clone());
        let mut source = Revision::build(RevisionId::new(1), &context, &registry, base).unwrap();
        let witness = RelationBaseWitness::build(
            source.id(),
            relation,
            &original_rows,
            relation_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        source.bind_relation_carrier_authority(&witness).unwrap();
        let mut witnesses = BTreeMap::new();
        witnesses.insert(relation, &witness);

        for (new_value, expected_violation) in [(4, false), (99, true)] {
            let delta = RelationDelta {
                removed: vec![vec![Value::I64(3)]],
                inserted: vec![vec![Value::I64(new_value)]],
                result_type: relation_type.clone(),
            };
            let advance = witness
                .advance_with_source_positions(RevisionId::new(2), &delta, &registry)
                .unwrap();
            let new_carrier = Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(delta.inserted[0].clone()),
                RevisionId::new(2),
                advance.inserted_handles()[0],
                Arc::<[CarrierSemanticCoordinate]>::from([]),
            ));
            let mut target_state = source.state().clone();
            assert!(target_state.model.relations.patch_carriers_persistent(
                relation,
                advance.removed_positions(),
                vec![new_carrier]
            ));
            target_state
                .model
                .fields
                .insert((field, entity), Value::I64(12));
            let advances = BTreeMap::from([(relation, advance)]);
            let deltas = BTreeMap::from([(relation, delta)]);
            let result = Revision::build_certified_scalar_mixed_successor(
                RevisionId::new(2),
                &source,
                &registry,
                &target_state,
                &deltas,
                &witnesses,
                &advances,
            );
            let full = Revision::build(RevisionId::new(2), &context, &registry, target_state);
            if expected_violation {
                assert!(matches!(
                    result,
                    Err(RevisionError::InvalidTypedModel(
                        ValidationError::ModelRuleViolation { rule_index: 0 }
                    ))
                ));
                assert!(full.is_err());
            } else {
                let fast = result.unwrap().expect("source-bound model rule candidate");
                assert_eq!(fast, full.unwrap());
                assert!(Arc::ptr_eq(&fast.dense_basis, &source.dense_basis));
            }
        }
    }

    #[test]
    fn cont217_live_reference_field_delta_matches_full_oracle() {
        let owner = SemanticId::new(21701);
        let field = SemanticId::new(21702);
        let source_entity = EntityId::new(901);
        let first_target = EntityId::new(902);
        let second_target = EntityId::new(903);
        let registry = SemanticRegistry::default();
        let mut context = empty_context();
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner,
                value: TypeExpr::Scalar(ScalarType::LiveEntityRef(owner)),
            })
            .unwrap();
        let mut state = DatabaseState::default();
        for id in [source_entity, first_target, second_target] {
            state.lifecycle.entities.insert(id);
            state.lifecycle.roots.insert(id);
            state.model.carriers.entry(owner).or_default().insert(id);
        }
        state.model.fields.insert(
            (field, source_entity),
            Value::LiveEntityRef {
                entity_type: owner,
                id: first_target,
            },
        );
        let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        assert_eq!(
            source
                .live_ref_sensitivity()
                .consumers(source.dense_entity_ids().local(first_target).unwrap())
                .unwrap()
                .fields()
                .len(),
            1
        );
        let mut updated = source.state().clone();
        updated.model.fields.insert(
            (field, source_entity),
            Value::LiveEntityRef {
                entity_type: owner,
                id: second_target,
            },
        );
        let fast = Revision::build_monotone_object_successor(
            RevisionId::new(2),
            &source,
            &registry,
            updated.clone(),
        )
        .unwrap();
        let oracle =
            Revision::build(RevisionId::new(2), &context, &registry, updated.clone()).unwrap();
        assert_eq!(fast, oracle);
        assert!(Arc::ptr_eq(&fast.dense_basis, &source.dense_basis));
        assert!(
            fast.live_ref_sensitivity()
                .consumers(fast.dense_entity_ids().local(first_target).unwrap())
                .is_none()
        );
        assert_eq!(
            fast.live_ref_sensitivity()
                .consumers(fast.dense_entity_ids().local(second_target).unwrap())
                .unwrap()
                .fields()
                .len(),
            1
        );
        assert_eq!(
            source
                .live_ref_sensitivity()
                .consumers(source.dense_entity_ids().local(first_target).unwrap())
                .unwrap()
                .fields()
                .len(),
            1
        );
        // A dangling target must preserve the full normalizer's error, not
        // admit an unchecked source-delta revision.
        updated.model.fields.insert(
            (field, source_entity),
            Value::LiveEntityRef {
                entity_type: owner,
                id: EntityId::new(99999),
            },
        );
        assert_eq!(
            Revision::build_monotone_object_successor(
                RevisionId::new(3),
                &source,
                &registry,
                updated.clone()
            )
            .unwrap_err(),
            Revision::build(RevisionId::new(3), &context, &registry, updated).unwrap_err()
        );
    }

    #[test]
    fn cont217_live_reference_mixed_scalar_admission_matches_full_oracle() {
        use kernel_query::{RelType, RelationBaseWitness, RelationDelta};
        let owner = SemanticId::new(21711);
        let field = SemanticId::new(21712);
        let relation = SemanticId::new(21713);
        let eq = SemanticId::new(21714);
        let first = EntityId::new(1001);
        let second = EntityId::new(1002);
        let registry_module = EquivalenceModule::I64Exact;
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(registry_module);
        let mut context = empty_context();
        context.environment.pin_module(eq, digest);
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner,
                value: TypeExpr::Scalar(ScalarType::LiveEntityRef(owner)),
            })
            .unwrap();
        let relation_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        };
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: relation_type.columns.clone(),
                semantics: relation_type.semantics.clone(),
            })
            .unwrap();
        let mut state = DatabaseState::default();
        for id in [first, second] {
            state.lifecycle.entities.insert(id);
            state.lifecycle.roots.insert(id);
            state.model.carriers.entry(owner).or_default().insert(id);
        }
        state.model.fields.insert(
            (field, first),
            Value::LiveEntityRef {
                entity_type: owner,
                id: first,
            },
        );
        let rows = vec![vec![Value::I64(7)], vec![Value::I64(8)]];
        state.model.relations.insert(relation, rows.clone());
        let mut source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        let witness = RelationBaseWitness::build(
            source.id(),
            relation,
            &rows,
            relation_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        source.bind_relation_carrier_authority(&witness).unwrap();
        let delta = RelationDelta {
            removed: vec![vec![Value::I64(8)]],
            inserted: vec![vec![Value::I64(9)]],
            result_type: relation_type,
        };
        let advance = witness
            .advance_with_source_positions(RevisionId::new(2), &delta, &registry)
            .unwrap();
        let carrier = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(delta.inserted[0].clone()),
            RevisionId::new(2),
            advance.inserted_handles()[0],
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        ));
        let mut target = source.state().clone();
        assert!(target.model.relations.patch_carriers_persistent(
            relation,
            advance.removed_positions(),
            vec![carrier]
        ));
        target.model.fields.insert(
            (field, first),
            Value::LiveEntityRef {
                entity_type: owner,
                id: second,
            },
        );
        let deltas = BTreeMap::from([(relation, delta)]);
        let advances = BTreeMap::from([(relation, advance)]);
        let witnesses = BTreeMap::from([(relation, &witness)]);
        let fast = Revision::build_certified_scalar_mixed_successor(
            RevisionId::new(2),
            &source,
            &registry,
            &target,
            &deltas,
            &witnesses,
            &advances,
        )
        .unwrap()
        .expect("exact source-bound live-reference field update");
        let oracle = Revision::build(RevisionId::new(2), &context, &registry, target).unwrap();
        assert_eq!(fast, oracle);
        assert!(Arc::ptr_eq(&fast.dense_basis, &source.dense_basis));
    }

    #[test]
    fn cont217_source_bound_relation_live_reference_delta_matches_full_oracle() {
        use kernel_query::{RelType, RelationBaseWitness, RelationDelta};
        let owner = SemanticId::new(21721);
        let field = SemanticId::new(21722);
        let relation = SemanticId::new(21723);
        let eq = SemanticId::new(21724);
        let ids = [
            EntityId::new(3101),
            EntityId::new(3102),
            EntityId::new(3103),
        ];
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(owner));
        let mut context = empty_context();
        context.environment.pin_module(eq, digest);
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner,
                value: TypeExpr::Scalar(ScalarType::I64),
            })
            .unwrap();
        let relation_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(owner))],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        };
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: relation_type.columns.clone(),
                semantics: relation_type.semantics.clone(),
            })
            .unwrap();
        let row = |id| {
            vec![Value::LiveEntityRef {
                entity_type: owner,
                id,
            }]
        };
        let mut state = DatabaseState::default();
        for id in ids {
            state.lifecycle.entities.insert(id);
            state.lifecycle.roots.insert(id);
            state.model.carriers.entry(owner).or_default().insert(id);
        }
        state.model.fields.insert((field, ids[0]), Value::I64(5));
        let rows = vec![row(ids[0]), row(ids[1])];
        state.model.relations.insert(relation, rows.clone());
        let mut source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        let witness = RelationBaseWitness::build(
            source.id(),
            relation,
            &rows,
            relation_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        source.bind_relation_carrier_authority(&witness).unwrap();
        let delta = RelationDelta {
            removed: vec![row(ids[1])],
            inserted: vec![row(ids[2])],
            result_type: relation_type.clone(),
        };
        let advance = witness
            .advance_with_source_positions(RevisionId::new(2), &delta, &registry)
            .unwrap();
        let carrier = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(delta.inserted[0].clone()),
            RevisionId::new(2),
            advance.inserted_handles()[0],
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        ));
        let mut target = source.state().clone();
        assert!(target.model.relations.patch_carriers_persistent(
            relation,
            advance.removed_positions(),
            vec![carrier]
        ));
        target.model.fields.insert((field, ids[0]), Value::I64(6));
        let deltas = BTreeMap::from([(relation, delta)]);
        let advances = BTreeMap::from([(relation, advance)]);
        let witnesses = BTreeMap::from([(relation, &witness)]);
        let result = Revision::build_certified_scalar_mixed_successor(
            RevisionId::new(2),
            &source,
            &registry,
            &target,
            &deltas,
            &witnesses,
            &advances,
        )
        .unwrap()
        .expect("source-certified mixed relation containing live references");
        let oracle = Revision::build(RevisionId::new(2), &context, &registry, target).unwrap();
        assert_eq!(result, oracle);
        assert!(Arc::ptr_eq(&result.dense_basis, &source.dense_basis));
        let old_local = result.dense_entity_ids().local(ids[1]).unwrap();
        let new_local = result.dense_entity_ids().local(ids[2]).unwrap();
        assert!(result.live_ref_sensitivity().consumers(old_local).is_none());
        assert_eq!(
            result
                .live_ref_sensitivity()
                .consumers(new_local)
                .unwrap()
                .relation_rows()
                .get(&relation),
            Some(&BTreeSet::from([1]))
        );
    }

    #[test]
    #[ignore = "explicit release microbenchmark, not a correctness gate"]
    fn cont217_live_reference_field_source_bound_benchmark() {
        use std::time::Instant;
        let owner = SemanticId::new(21781);
        let field = SemanticId::new(21782);
        let registry = SemanticRegistry::default();
        let mut context = empty_context();
        context
            .schema
            .define_field(FieldDef {
                id: field,
                owner,
                value: TypeExpr::Scalar(ScalarType::LiveEntityRef(owner)),
            })
            .unwrap();
        for n in [1024u64, 4096, 16384] {
            let mut state = DatabaseState::default();
            let mut owners = BTreeSet::new();
            for index in 0..n {
                let entity = EntityId::new((index + 1).into());
                state.lifecycle.entities.insert(entity);
                state.lifecycle.roots.insert(entity);
                owners.insert(entity);
                state.model.fields.insert(
                    (field, entity),
                    Value::LiveEntityRef {
                        entity_type: owner,
                        id: entity,
                    },
                );
            }
            state
                .model
                .carriers
                .insert(owner, owners.into_iter().collect());
            let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
            let mut target = source.state().clone();
            target.model.fields.insert(
                (field, EntityId::new(1)),
                Value::LiveEntityRef {
                    entity_type: owner,
                    id: EntityId::new(2),
                },
            );
            let mut fast_us = Vec::new();
            let mut full_us = Vec::new();
            for round in 0..13 {
                let (fast, full) = if round % 2 == 0 {
                    let begin = Instant::now();
                    let fast = Revision::build_monotone_object_successor(
                        RevisionId::new(2),
                        &source,
                        &registry,
                        target.clone(),
                    )
                    .unwrap();
                    fast_us.push(begin.elapsed().as_micros() as u64);
                    let begin = Instant::now();
                    let full =
                        Revision::build(RevisionId::new(2), &context, &registry, target.clone())
                            .unwrap();
                    full_us.push(begin.elapsed().as_micros() as u64);
                    (fast, full)
                } else {
                    let begin = Instant::now();
                    let full =
                        Revision::build(RevisionId::new(2), &context, &registry, target.clone())
                            .unwrap();
                    full_us.push(begin.elapsed().as_micros() as u64);
                    let begin = Instant::now();
                    let fast = Revision::build_monotone_object_successor(
                        RevisionId::new(2),
                        &source,
                        &registry,
                        target.clone(),
                    )
                    .unwrap();
                    fast_us.push(begin.elapsed().as_micros() as u64);
                    (fast, full)
                };
                assert_eq!(fast, full);
            }
            fast_us.sort_unstable();
            full_us.sort_unstable();
            eprintln!(
                "CONT217_REF_BENCH,n={n},full_p50_us={},source_p50_us={}",
                full_us[fast_us.len() / 2],
                fast_us[fast_us.len() / 2]
            );
        }
    }

    #[test]
    fn carrier_owned_relation_candidate_publishes_without_legacy_row_authority() {
        let relation = SemanticId::new(180);
        let equivalence = SemanticId::new(181);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let mut state = DatabaseState::default();
        state.model.relations.insert(relation, Vec::new());
        let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();

        let carrier = |revision: RevisionId, slot: usize, value: i64| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(vec![Value::I64(value)]),
                revision,
                StableRowHandle {
                    slot,
                    generation: 0,
                },
                Arc::<[CarrierSemanticCoordinate]>::from([]),
            ))
        };
        let first = carrier(source.id(), 0, 10);
        let second = carrier(source.id(), 1, 20);
        let mut candidate = source.relation_update_candidate();
        candidate
            .replace_relation_carriers(relation, vec![Arc::clone(&first), Arc::clone(&second)])
            .unwrap();
        let carrier_revision = candidate.build(RevisionId::new(2), &registry).unwrap();
        let root = &carrier_revision.state().model.relations[&relation];
        assert!(root.is_carrier_owned());
        assert!(Arc::ptr_eq(root.carrier_at(0).unwrap(), &first));
        assert_eq!(
            root.materialize_owned(),
            vec![vec![Value::I64(10)], vec![Value::I64(20)]]
        );

        let replacement = carrier(carrier_revision.id(), 2, 30);
        let mut next = carrier_revision.relation_update_candidate();
        next.patch_relation_carriers(relation, &[0], vec![Arc::clone(&replacement)])
            .unwrap();
        let target = next.build(RevisionId::new(3), &registry).unwrap();
        assert!(target.state().model.relations[&relation].is_carrier_owned());
        assert_eq!(
            target.state().model.relations[&relation].materialize_owned(),
            vec![vec![Value::I64(20)], vec![Value::I64(30)]]
        );
        assert!(Arc::ptr_eq(
            target.state().model.relations[&relation]
                .carrier_at(1)
                .unwrap(),
            &replacement
        ));

        assert_eq!(
            carrier_revision.state().model.relations[&relation].materialize_owned(),
            vec![vec![Value::I64(10)], vec![Value::I64(20)]]
        );
        assert!(carrier_revision.state().model.relations[&relation].is_carrier_owned());
    }

    #[test]
    fn cont358_rooted_successor_rules_visit_exact_physical_survivors_without_row_world() {
        use kernel_schema::{
            ExactAggregateMeasureExpr, ExactAggregateRange, ExactMeasureConstraint, ModelRuleExpr,
            SemanticRuleExpr,
        };
        struct Issued {
            relation: SemanticId,
            rows: Vec<Vec<Value>>,
            failed: bool,
        }
        impl RelationRuleSource for Issued {
            fn visit_rule_rows(
                &self,
                relation: SemanticId,
                visitor: &mut dyn FnMut(&[Value]) -> Result<(), RuleEvaluationError>,
            ) -> Result<(), RuleEvaluationError> {
                if self.failed || relation != self.relation {
                    return Err(RuleEvaluationError::Semantic);
                }
                for row in &self.rows {
                    visitor(row)?;
                }
                Ok(())
            }
        }
        let relation = SemanticId::new(35801);
        let equivalence = SemanticId::new(35802);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        context.environment.pin_module(
            equivalence,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let column = context.schema.relation_column_id(relation, 0).unwrap();
        context
            .schema
            .add_model_rule(ModelRuleExpr::RelationExactMeasure {
                constraint: ExactMeasureConstraint::Range {
                    measure: ExactAggregateMeasureExpr::Count {
                        relation,
                        predicate: SemanticRuleExpr::I64Range {
                            value: kernel_schema::RuleValueExpr::Field(column),
                            min: Some(1),
                            max: Some(1),
                        },
                    },
                    range: ExactAggregateRange::Count {
                        min: 0,
                        max: Some(1),
                    },
                },
            })
            .unwrap();
        let carrier = Arc::new(kernel_model::Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(3)]),
            RevisionId::new(2),
            StableRowHandle {
                slot: 2,
                generation: 0,
            },
            Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
        ));
        let patches = BTreeMap::from([(
            relation,
            PendingRootedRelationPatch::Carrier {
                target_revision: RevisionId::new(2),
                source_count: 2,
                removed_positions: vec![1],
                inserted: vec![carrier],
            },
        )]);
        let honest = Issued {
            relation,
            rows: vec![vec![Value::I64(1)], vec![Value::I64(2)]],
            failed: false,
        };
        let stale = Issued {
            relation,
            rows: vec![vec![Value::I64(9)], vec![Value::I64(2)]],
            failed: false,
        };
        let cursor = RootedSuccessorRuleCursor {
            source: &honest,
            patches: &patches,
        };
        let stale_cursor = RootedSuccessorRuleCursor {
            source: &stale,
            patches: &patches,
        };
        let mut actual = Vec::new();
        cursor
            .visit_rule_rows(relation, &mut |row| {
                actual.push(row.to_vec());
                Ok(())
            })
            .unwrap();
        assert_eq!(actual, vec![vec![Value::I64(1)], vec![Value::I64(3)]]);
        let expected =
            ModelRuleWitnessState::build_from_source(&context, &registry, &cursor).unwrap();
        let different =
            ModelRuleWitnessState::build_from_source(&context, &registry, &stale_cursor).unwrap();
        assert_ne!(
            expected, different,
            "rules must read the physical survivor, not an ambient FiniteModel"
        );
        let missing = Issued {
            relation,
            rows: vec![vec![Value::I64(1)]],
            failed: false,
        };
        let truncated = RootedSuccessorRuleCursor {
            source: &missing,
            patches: &patches,
        };
        assert!(ModelRuleWitnessState::build_from_source(&context, &registry, &truncated).is_err());
        let failure = Issued {
            relation,
            rows: honest.rows.clone(),
            failed: true,
        };
        let rejected = RootedSuccessorRuleCursor {
            source: &failure,
            patches: &patches,
        };
        assert!(ModelRuleWitnessState::build_from_source(&context, &registry, &rejected).is_err());

        // Legacy-to-Carrier source conversion may not replace a physical
        // survivor with the older semantic model's value.
        let survivor = Arc::new(kernel_model::Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(1)]),
            RevisionId::new(1),
            StableRowHandle {
                slot: 0,
                generation: 0,
            },
            Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
        ));
        let inserted = Arc::new(kernel_model::Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(3)]),
            RevisionId::new(2),
            StableRowHandle {
                slot: 2,
                generation: 0,
            },
            Arc::<[kernel_model::CarrierSemanticCoordinate]>::from([]),
        ));
        let legacy_patches = BTreeMap::from([(
            relation,
            PendingRootedRelationPatch::LegacyToCarrier {
                target_revision: RevisionId::new(2),
                source_count: 2,
                removed_positions: vec![1],
                source_rows: kernel_model::SharedRelationRows::from(vec![
                    vec![Value::I64(1)],
                    vec![Value::I64(2)],
                ]),
                source_handles: vec![
                    survivor.occurrence(),
                    StableRowHandle {
                        slot: 1,
                        generation: 0,
                    },
                ],
                inserted: vec![inserted],
            },
        )]);
        let legacy = RootedSuccessorRuleCursor {
            source: &honest,
            patches: &legacy_patches,
        };
        let legacy_witness =
            ModelRuleWitnessState::build_from_source(&context, &registry, &legacy).unwrap();
        assert_eq!(legacy_witness, expected);
        let foreign = RootedSuccessorRuleCursor {
            source: &stale,
            patches: &legacy_patches,
        };
        assert!(ModelRuleWitnessState::build_from_source(&context, &registry, &foreign).is_err());
        let legacy_truncated = RootedSuccessorRuleCursor {
            source: &missing,
            patches: &legacy_patches,
        };
        assert!(
            ModelRuleWitnessState::build_from_source(&context, &registry, &legacy_truncated)
                .is_err()
        );
    }

    #[test]
    fn cont359_legacy_rooted_staging_has_no_survivor_carrier_copy_and_fails_closed() {
        use kernel_query::{RelType, RelationBaseWitness, RelationDelta};
        struct Issued {
            revision: RevisionId,
            relation: SemanticId,
            handles: Vec<StableRowHandle>,
            rows: Vec<Vec<Value>>,
        }
        impl RelationMutationSource for Issued {
            fn source_revision(&self) -> RevisionId {
                self.revision
            }
            fn row_at_handle(
                &self,
                relation: SemanticId,
                handle: StableRowHandle,
            ) -> Option<Vec<Value>> {
                (relation == self.relation)
                    .then(|| self.handles.iter().position(|h| *h == handle))
                    .flatten()
                    .and_then(|i| self.rows.get(i).cloned())
            }
        }
        impl RelationRuleSource for Issued {
            fn visit_rule_rows(
                &self,
                relation: SemanticId,
                visitor: &mut dyn FnMut(&[Value]) -> Result<(), RuleEvaluationError>,
            ) -> Result<(), RuleEvaluationError> {
                if relation != self.relation {
                    return Err(RuleEvaluationError::TypeMismatch);
                }
                for row in &self.rows {
                    visitor(row)?;
                }
                Ok(())
            }
        }
        let relation = SemanticId::new(35901);
        let equivalence = SemanticId::new(35902);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        context.environment.pin_module(
            equivalence,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        let relation_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        };
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: relation_type.columns.clone(),
                semantics: relation_type.semantics.clone(),
            })
            .unwrap();
        let original = vec![vec![Value::I64(11)], vec![Value::I64(22)]];
        let mut state = DatabaseState::default();
        state.model.relations.insert(relation, original.clone());
        let source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        assert!(!source.state().model.relations[&relation].is_carrier_owned());
        let witness = RelationBaseWitness::build(
            source.id(),
            relation,
            &original,
            relation_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let honest = Issued {
            revision: source.id(),
            relation,
            handles: witness.occurrence_handles_in_logical_order(),
            rows: original.clone(),
        };
        let delta = RelationDelta {
            removed: vec![original[0].clone()],
            inserted: vec![vec![Value::I64(33)]],
            result_type: relation_type,
        };
        let mut candidate = source.relation_update_candidate();
        candidate
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &honest,
            )
            .unwrap();
        assert!(matches!(&candidate.state, Cow::Borrowed(_)));
        match candidate
            .pending_rooted_relation_patches
            .get(&relation)
            .unwrap()
        {
            PendingRootedRelationPatch::LegacyToCarrier {
                source_count,
                removed_positions,
                source_rows,
                source_handles,
                inserted,
                ..
            } => {
                assert_eq!(*source_count, 2);
                assert_eq!(removed_positions, &[0]);
                assert_eq!(source_handles, &honest.handles);
                assert_eq!(
                    inserted.len(),
                    1,
                    "only delta rows, no eager survivor Carrier"
                );
                assert_eq!(source_rows.materialize_owned(), original);
            }
            _ => panic!("expected legacy rooted staging"),
        }
        candidate
            .certify_pending_rooted_rules_from_source(RevisionId::new(2), &registry, &honest)
            .unwrap();
        let next = candidate
            .build_with_carrier_effect_from_source(RevisionId::new(2), &registry, &honest)
            .unwrap()
            .0;
        assert_eq!(
            next.state().model.relations[&relation].materialize_owned(),
            vec![vec![Value::I64(22)], vec![Value::I64(33)]]
        );
        assert!(next.state().model.relations[&relation].is_carrier_owned());
        let mut rowless_candidate = source.relation_update_candidate();
        rowless_candidate
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &honest,
            )
            .unwrap();
        let (rowless, _) = rowless_candidate
            .build_rowless_with_carrier_effect_from_source(RevisionId::new(2), &registry, &honest)
            .unwrap();
        assert_eq!(rowless.id(), next.id());
        assert_eq!(rowless.schema_binding(), next.schema_binding());
        assert_eq!(rowless.model_rule_witnesses(), next.model_rule_witnesses());
        assert_eq!(rowless.live_ref_sensitivity(), next.live_ref_sensitivity());
        assert_eq!(
            rowless.non_relation_view().fields,
            next.non_relation_view().fields
        );
        assert_eq!(
            rowless.non_relation_view().carriers,
            next.non_relation_view().carriers
        );
        assert_eq!(
            rowless.non_relation_view().lifecycle,
            next.non_relation_view().lifecycle
        );
        assert_eq!(rowless.dense_type_extents(), next.dense_type_extents());
        let mut rowless_foreign = source.relation_update_candidate();
        rowless_foreign
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &honest,
            )
            .unwrap();
        let foreign_issued = Issued {
            revision: RevisionId::new(999),
            relation,
            handles: honest.handles.clone(),
            rows: original.clone(),
        };
        assert!(
            rowless_foreign
                .build_rowless_with_carrier_effect_from_source(
                    RevisionId::new(2),
                    &registry,
                    &foreign_issued,
                )
                .is_err()
        );
        let mut rowless_stale = source.relation_update_candidate();
        rowless_stale
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &honest,
            )
            .unwrap();
        let forged_survivor = Issued {
            revision: source.id(),
            relation,
            handles: honest.handles.clone(),
            rows: vec![original[0].clone(), vec![Value::I64(999)]],
        };
        assert!(
            rowless_stale
                .build_rowless_with_carrier_effect_from_source(
                    RevisionId::new(2),
                    &registry,
                    &forged_survivor,
                )
                .is_err()
        );
        let mut mismatched = source.relation_update_candidate();
        mismatched
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &honest,
            )
            .unwrap();
        mismatched
            .certify_pending_rooted_rules_from_source(RevisionId::new(2), &registry, &honest)
            .unwrap();
        let foreign_epoch = Issued {
            revision: RevisionId::new(999),
            relation,
            handles: honest.handles.clone(),
            rows: original.clone(),
        };
        assert!(
            matches!(
                mismatched.build_with_carrier_effect_from_source(
                    RevisionId::new(2),
                    &registry,
                    &foreign_epoch
                ),
                Err(RevisionError::InvalidRelationOnlyTransition)
            ),
            "foreign source epoch must not publish a rooted successor"
        );
        let stale = Issued {
            rows: vec![vec![Value::I64(11)], vec![Value::I64(99)]],
            ..honest
        };
        let mut forged = source.relation_update_candidate();
        forged
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &stale,
            )
            .unwrap(); // Removed handle still agrees; unremoved survivor does not.
        assert!(
            forged
                .certify_pending_rooted_rules_from_source(RevisionId::new(2), &registry, &stale)
                .is_err(),
            "physical survivor must not be replaced with legacy FiniteModel bytes"
        );
    }

    #[test]
    fn cont356_source_issued_relation_mutation_refuses_foreign_rows_and_epoch() {
        use kernel_query::{RelType, RelationBaseWitness, RelationDelta};

        struct IssuedRows {
            revision: RevisionId,
            relation: SemanticId,
            rows: BTreeMap<StableRowHandle, Vec<Value>>,
        }
        impl RelationMutationSource for IssuedRows {
            fn source_revision(&self) -> RevisionId {
                self.revision
            }
            fn row_at_handle(
                &self,
                relation: SemanticId,
                handle: StableRowHandle,
            ) -> Option<Vec<Value>> {
                (relation == self.relation)
                    .then(|| self.rows.get(&handle).cloned())
                    .flatten()
            }
        }
        let relation = SemanticId::new(35601);
        let eq = SemanticId::new(35602);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        context.environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        let relation_type = RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        };
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: relation_type.columns.clone(),
                semantics: relation_type.semantics.clone(),
            })
            .unwrap();
        let original = vec![vec![Value::I64(10)], vec![Value::I64(20)]];
        let mut state = DatabaseState::default();
        state.model.relations.insert(relation, original.clone());
        let mut source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        let witness = RelationBaseWitness::build(
            source.id(),
            relation,
            &original,
            relation_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        source.bind_relation_carrier_authority(&witness).unwrap();
        let delta = RelationDelta {
            removed: vec![original[1].clone()],
            inserted: vec![vec![Value::I64(30)]],
            result_type: relation_type,
        };
        let handle = witness.occurrence_handles_in_logical_order()[1];
        let valid = IssuedRows {
            revision: source.id(),
            relation,
            rows: BTreeMap::from([(handle, original[1].clone())]),
        };
        let mut candidate = source.relation_update_candidate();
        let advance = candidate
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &valid,
            )
            .unwrap();
        assert_eq!(advance.removed_handles(), &[handle]);
        assert_eq!(
            candidate.state(),
            source.state(),
            "root-issued patch may not mutate a second relation world before commit"
        );
        assert_eq!(candidate.pending_rooted_relation_patches.len(), 1);
        assert!(matches!(&candidate.state, Cow::Borrowed(_)));
        assert!(
            matches!(
                candidate.into_state_and_carrier_effect(RevisionId::new(2)),
                Err(RevisionError::InvalidRelationOnlyTransition)
            ),
            "pending rooted effect cannot be silently discarded"
        );
        let mut candidate = source.relation_update_candidate();
        candidate
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &valid,
            )
            .unwrap();
        assert!(
            matches!(
                candidate.build(RevisionId::new(3), &registry),
                Err(RevisionError::InvalidRelationOnlyTransition)
            ),
            "pending effect must not publish under a foreign target revision"
        );
        let mut candidate = source.relation_update_candidate();
        candidate
            .patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &valid,
            )
            .unwrap();
        let target = candidate.build(RevisionId::new(2), &registry).unwrap();
        assert_eq!(
            target.state().model.relations[&relation].materialize_owned(),
            vec![original[0].clone(), vec![Value::I64(30)]]
        );

        let foreign_rows = IssuedRows {
            rows: BTreeMap::from([(handle, vec![Value::I64(999)])]),
            ..valid
        };
        let mut candidate = source.relation_update_candidate();
        assert!(matches!(
            candidate.patch_relation_delta_from_source(
                relation,
                RevisionId::new(2),
                &delta,
                &witness,
                RelationMutationFootprint::full(),
                &registry,
                &foreign_rows,
            ),
            Err(RevisionError::InvalidRelationOnlyTransition)
        ));
        assert_eq!(
            candidate.state(),
            source.state(),
            "rejection cannot mutate candidate"
        );

        let absent = IssuedRows {
            rows: BTreeMap::new(),
            ..foreign_rows
        };
        assert!(matches!(
            source
                .relation_update_candidate()
                .patch_relation_delta_from_source(
                    relation,
                    RevisionId::new(2),
                    &delta,
                    &witness,
                    RelationMutationFootprint::full(),
                    &registry,
                    &absent,
                ),
            Err(RevisionError::InvalidRelationOnlyTransition)
        ));
        let foreign_epoch = IssuedRows {
            revision: RevisionId::new(999),
            ..absent
        };
        assert!(matches!(
            source
                .relation_update_candidate()
                .patch_relation_delta_from_source(
                    relation,
                    RevisionId::new(2),
                    &delta,
                    &witness,
                    RelationMutationFootprint::full(),
                    &registry,
                    &foreign_epoch,
                ),
            Err(RevisionError::InvalidRelationOnlyTransition)
        ));
    }

    #[test]
    fn certified_relation_update_revalidates_the_pinned_semantic_registry() {
        let relation = SemanticId::new(190);
        let equivalence = SemanticId::new(191);
        let mut context = empty_context();
        let mut build_registry = SemanticRegistry::default();
        let digest = build_registry.install_equivalence(EquivalenceModule::I64Exact);
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let mut state = DatabaseState::default();
        state
            .model
            .relations
            .insert(relation, vec![vec![Value::I64(1)]]);
        let source =
            Revision::build(RevisionId::new(10), &context, &build_registry, state).unwrap();

        let mut candidate = source.relation_update_candidate();
        candidate.replace_relation_rows(relation, vec![vec![Value::I64(2)]]);
        let error = candidate
            .build(RevisionId::new(11), &SemanticRegistry::default())
            .unwrap_err();

        assert!(matches!(error, RevisionError::InvalidSemantics(_)));
    }

    #[test]
    fn certified_relation_update_matches_full_normalization_for_dangling_live_ref_rows() {
        let person = SemanticId::new(290);
        let relation = SemanticId::new(291);
        let equivalence = SemanticId::new(292);
        let live = EntityId::new(10);
        let dangling = EntityId::new(20);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(person));
        context.environment.pin_module(equivalence, digest);
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(person))],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let mut state = DatabaseState::default();
        state.lifecycle.entities.insert(live);
        state.lifecycle.roots.insert(live);
        state
            .model
            .carriers
            .insert(person, [live].into_iter().collect());
        state.model.relations.insert(relation, Vec::new());
        let source = Revision::build(RevisionId::new(20), &context, &registry, state).unwrap();
        let dangling_row = vec![Value::LiveEntityRef {
            entity_type: person,
            id: dangling,
        }];

        let mut full_state = source.state().clone();
        full_state
            .model
            .relations
            .insert(relation, vec![dangling_row.clone()]);
        let full = Revision::build(RevisionId::new(21), &context, &registry, full_state).unwrap();

        let mut candidate = source.relation_update_candidate();
        candidate.replace_relation_rows(relation, vec![dangling_row]);
        let incremental = candidate.build(RevisionId::new(21), &registry).unwrap();

        assert_eq!(incremental.state(), full.state());
        assert!(incremental.state().model.relations[&relation].is_empty());
    }

    #[test]
    fn cont539_exact_object_issuer_matches_independent_full_successor_and_rejects_duplicate() {
        use kernel_query::{RelExpr, RelationBaseWitness, RelationDelta};
        let relation = SemanticId::new(53901);
        let equivalence = SemanticId::new(53902);
        let mut context = empty_context();
        let mut registry = SemanticRegistry::default();
        context.environment.pin_module(
            equivalence,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        context
            .schema
            .define_relation(kernel_schema::RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let rows = vec![vec![Value::I64(3)], vec![Value::I64(3)]];
        let mut state = DatabaseState::default();
        state.model.relations.insert(relation, rows.clone());
        let mut source = Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
        let result_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            source.id(),
            relation,
            &rows,
            result_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        source.bind_relation_carrier_authority(&witness).unwrap();
        let delta = RelationDelta {
            removed: vec![vec![Value::I64(3)]],
            inserted: vec![vec![Value::I64(9)]],
            result_type: result_type.clone(),
        };
        let stale_witness = RelationBaseWitness::build(
            RevisionId::new(539),
            relation,
            &rows,
            result_type.clone(),
            &context,
            &registry,
        )
        .unwrap();
        assert!(matches!(
            source.stage_object_carriers539(
                RevisionId::new(2),
                &registry,
                &[ObjectCarrierDelta539 {
                    relation,
                    delta: &delta,
                    witness: &stale_witness
                }],
            ),
            Err(RevisionError::InvalidRelationOnlyTransition)
        ));
        let change = ObjectCarrierDelta539 {
            relation,
            delta: &delta,
            witness: &witness,
        };
        let (prepared_state, prepared) = source
            .stage_object_carriers539(RevisionId::new(2), &registry, &[change])
            .unwrap();
        let successor_witness = prepared.successor_witnesses().get(&relation).unwrap();
        assert_eq!(successor_witness.occurrence_count(), 2);
        let expected_state = prepared_state.clone();
        let (actual, proof) = prepared
            .into_successor(
                prepared_state,
                RevisionId::new(2),
                &source,
                &registry,
                &[],
                &BTreeMap::new(),
                &BTreeMap::from([(relation, &witness)]),
            )
            .unwrap();
        let oracle = Revision::build_monotone_object_successor_with_source_witnesses(
            RevisionId::new(2),
            &source,
            &registry,
            expected_state,
            &BTreeMap::from([(relation, &witness)]),
        )
        .unwrap();
        assert_eq!(actual.state(), oracle.state());
        assert_eq!(actual.state().model.relations[&relation].len(), 2);
        assert_eq!(
            actual.state().model.relations[&relation].get(0),
            Some(&vec![Value::I64(3)])
        );
        assert_eq!(
            actual.state().model.relations[&relation].get(1),
            Some(&vec![Value::I64(9)])
        );
        if let Some(proof) = proof {
            assert_eq!(proof.source_revision(), source.id());
            assert_eq!(proof.target_revision(), actual.id());
        }
        let foreign = Revision::build(
            RevisionId::new(1),
            &context,
            &registry,
            source.state().clone(),
        )
        .unwrap();
        let (foreign_state, foreign_prepared) = source
            .stage_object_carriers539(
                RevisionId::new(2),
                &registry,
                &[ObjectCarrierDelta539 {
                    relation,
                    delta: &delta,
                    witness: &witness,
                }],
            )
            .unwrap();
        assert!(matches!(
            foreign_prepared.into_successor(
                foreign_state,
                RevisionId::new(2),
                &foreign,
                &registry,
                &[],
                &BTreeMap::new(),
                &BTreeMap::from([(relation, &witness)]),
            ),
            Err(RevisionError::InvalidRelationOnlyTransition)
        ));
        let duplicate = [
            ObjectCarrierDelta539 {
                relation,
                delta: &delta,
                witness: &witness,
            },
            ObjectCarrierDelta539 {
                relation,
                delta: &delta,
                witness: &witness,
            },
        ];
        assert!(matches!(
            source.stage_object_carriers539(RevisionId::new(2), &registry, &duplicate),
            Err(RevisionError::InvalidRelationOnlyTransition)
        ));
    }
}
