//! One source-native, staged object plan over the immutable Physical/B1 epoch.
//!
//! A field rewrite and a non-owning edge effect retain their original typed
//! formation witnesses. Only the exact touched rows are coalesced; no full
//! Revision, second target-row catalogue, or fallback planner is created.
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    DetachedReadContext468, Error, ErrorKind, ExactRelationMutation, Id, Object, ObjectPatchField,
    ObjectValue, Query, RelationId, RelationResult, Result, SourceEffectPreview478,
    SourceManyEdgeAction474, SourceManyEdgePatch474, SourceObjectPatch472, SourceOwnedEdgePatch475,
    SourceReferencePatch474, SourceReferenceValue474, TransactionId,
};

#[derive(Debug, Clone)]
pub struct SourcePlan479 {
    reader: DetachedReadContext468,
    rewrites: BTreeMap<(RelationId, u128), SourceObjectPatch472>,
    reference_rewrite_relations528: BTreeSet<RelationId>,
    edges: Vec<SourceManyEdgePatch474>,
    owned_edges483: Vec<SourceOwnedEdgePatch475>,
    owned_targets483: BTreeSet<(crate::TypeId, u128)>,
    certified_owned_closure951: Option<crate::SourceOwnedClosure476>,
    // Exact typed births/deaths; one lifecycle coordinate per source identity.
    // All payload rows are written only to Physical. This is not a shadow row catalog.
    lifecycle481: kernel_persistent::PersistentOrdMap<
        (RelationId, u128),
        (bool, crate::TypeId, kernel_types::EntityId, crate::Row),
    >,
    // Per-relation geometry of this immutable logical lifecycle roster.
    // Owners are stored only in lifecycle481; counts and death coordinates
    // are not a second payload or alternate source authority.
    lifecycle_geometry1702: kernel_persistent::PersistentOrdMap<RelationId, (usize, usize)>,
    lifecycle_deaths1702: kernel_persistent::PersistentOrdSet<(RelationId, u128)>,
    lifecycle_ref_fields481:
        BTreeMap<(kernel_types::SemanticId, kernel_types::EntityId), Option<kernel_model::Value>>,
    graph_reserved942: BTreeMap<(RelationId, u128), (crate::TypeId, usize)>,
    // Nonrelation field coordinates are source-certified against the same
    // immutable Physical/B1 object occurrence. No full DatabaseState.
    model_fields480:
        BTreeMap<(kernel_types::SemanticId, kernel_types::EntityId), kernel_model::Value>,
}

/// Immutable candidate of the *same* coalesced exact effects later committed
/// by `SourceNativeDatabase466::commit_source_plan479`.
#[derive(Debug, Clone)]
pub struct SourcePlanCandidate479 {
    core: crate::source_candidate478::ExactCandidateCore478,
}

impl SourcePlanCandidate479 {
    #[must_use]
    pub fn preview(&self) -> SourceEffectPreview478 {
        self.core.preview()
    }
    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.core.execute(query)
    }
    pub(crate) fn causal_core489(&self) -> &crate::source_candidate478::ExactCandidateCore478 {
        &self.core
    }
    #[must_use]
    pub fn touched_relations(&self) -> Vec<RelationId> {
        self.core.touched_relations()
    }
}

impl SourcePlan479 {
    pub(crate) fn new(reader: DetachedReadContext468) -> Self {
        Self {
            reader,
            rewrites: BTreeMap::new(),
            reference_rewrite_relations528: BTreeSet::new(),
            edges: Vec::new(),
            owned_edges483: Vec::new(),
            owned_targets483: BTreeSet::new(),
            certified_owned_closure951: None,
            lifecycle481: kernel_persistent::PersistentOrdMap::default(),
            lifecycle_geometry1702: Default::default(),
            lifecycle_deaths1702: Default::default(),
            lifecycle_ref_fields481: BTreeMap::new(),
            graph_reserved942: BTreeMap::new(),
            model_fields480: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn source_revision(&self) -> crate::RevisionId {
        self.reader.revision()
    }

    pub(crate) fn source_formation495(&self) -> &DetachedReadContext468 {
        &self.reader
    }
    pub(crate) fn source_authority527(&self) -> &crate::security::RuntimeAuthority {
        &self.reader.authority
    }

    /// Permit independently certified source-to-HEAD publication only for
    /// exact scalar replacement plans. Lifecycle, ownership, reference and
    /// graph plans remain formation-strict until their complete histories
    /// have equivalent source-issued certificates.
    pub(crate) fn source_scalar_reissue_eligible536(&self) -> bool {
        !self.rewrites.is_empty()
            && self.reference_rewrite_relations528.is_empty()
            && self.edges.is_empty()
            && self.owned_edges483.is_empty()
            && self.owned_targets483.is_empty()
            && self.certified_owned_closure951.is_none()
            && self.lifecycle481.is_empty()
            && self.lifecycle_ref_fields481.is_empty()
            && self.model_fields480.is_empty()
    }

    /// Exact field-level authority for source-issued scalar-only row rewrites.
    /// A relation also touched by lifecycle/Many/OwnedMany never receives a
    /// field-only certificate; those effects require relation-level authority.
    pub(crate) fn scalar_only_field_authority528(
        &self,
    ) -> Result<(
        BTreeSet<RelationId>,
        BTreeSet<(RelationId, crate::RelationColumnId)>,
    )> {
        let mut non_scalar = BTreeSet::new();
        non_scalar.extend(self.reference_rewrite_relations528.iter().copied());
        non_scalar.extend(self.edges.iter().map(|edge| edge.patch.mutation.relation));
        non_scalar.extend(
            self.owned_edges483
                .iter()
                .map(|edge| edge.patch.mutation.relation),
        );
        non_scalar.extend(self.lifecycle481.keys().map(|(relation, _)| *relation));
        let schema = &self.reader.source.source_semantic_context460().schema;
        let mut scalar_only = BTreeSet::new();
        let mut fields = BTreeSet::new();
        for patch in self.rewrites.values() {
            let relation = patch.mutation.relation;
            if non_scalar.contains(&relation) {
                continue;
            }
            let [old] = patch.mutation.removed.as_slice() else {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "scalar issuer must remove exactly one source occurrence",
                ));
            };
            let [new] = patch.mutation.inserted.as_slice() else {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "scalar issuer must insert exactly one replacement occurrence",
                ));
            };
            if old.len() != new.len() || old == new {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "scalar issuer has an invalid source replacement",
                ));
            }
            scalar_only.insert(relation);
            for (ordinal, (before, after)) in old.iter().zip(new).enumerate() {
                if before == after {
                    continue;
                }
                let field = schema
                    .relation_column_id(relation.into(), ordinal)
                    .ok_or_else(|| {
                        Error::new(
                            ErrorKind::InvalidPlan,
                            "scalar issuer changed a field outside the pinned source schema",
                        )
                    })?;
                fields.insert((relation, crate::RelationColumnId::new(field.raw())));
            }
        }
        Ok((scalar_only, fields))
    }

    /// A staged plan with no effects is not an intent. Construction alone
    /// must never count as a mutation or produce an empty durable WAL.
    #[must_use]
    pub fn is_empty484(&self) -> bool {
        self.rewrites.is_empty()
            && self.edges.is_empty()
            && self.owned_edges483.is_empty()
            && self.lifecycle481.is_empty()
            && self.model_fields480.is_empty()
            && self.lifecycle_ref_fields481.is_empty()
            && self.graph_reserved942.is_empty()
            && self.certified_owned_closure951.is_none()
    }

    pub(crate) fn has_certified_owned_closure951(&self) -> bool {
        self.certified_owned_closure951.is_some()
    }

    /// Admit exactly one pre-existing B1-certified transitive ownership closure
    /// into this same scoped SourcePlan. Because the closure was issued from
    /// pinned Physical, any mixed staged effect must fail rather than rebase
    /// the graph from a different source world.
    pub fn delete_owned_orphan951<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        target: Id<T>,
    ) -> Result<&mut Self> {
        if !self.is_empty484() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "certified owned cascade requires an otherwise empty source plan",
            ));
        }
        let closure = self
            .objects::<E>()?
            .stage_owned_orphan_closure476::<T>(field, target, owner)?;
        closure.validate_journal_formation477(self.reader.database_identity, &self.reader)?;
        closure.verify_live_authority951()?;
        self.certified_owned_closure951 = Some(closure);
        Ok(self)
    }

    /// Source-issued graph deletion uses the same fixed-point certificate and
    /// single WAL publisher as orphan deletion, without a legacy Revision.
    pub fn delete_graph951<E: Object>(&mut self, id: Id<E>) -> Result<&mut Self> {
        if !self.is_empty484() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "certified graph deletion requires an otherwise empty source plan",
            ));
        }
        let closure = self.objects::<E>()?.stage_delete_object_graph484(id)?;
        closure.validate_journal_formation477(self.reader.database_identity, &self.reader)?;
        closure.verify_live_authority951()?;
        self.certified_owned_closure951 = Some(closure);
        Ok(self)
    }

    pub fn objects<E: Object>(&self) -> Result<crate::SourceObjectSet469<E>> {
        self.reader.source_objects469::<E>()
    }

    /// Stage a typed object scalar rewrite. If a reference rewrite already
    /// touches the same owner, compose disjoint changed columns against the
    /// *same* source row instead of removing that source occurrence twice.
    pub fn set_scalar<E, V, F, P>(&mut self, id: Id<E>, field: F, value: V) -> Result<&mut Self>
    where
        E: Object,
        V: ObjectValue,
        F: FnOnce(&E::Proxy) -> P,
        P: ObjectPatchField<E, V>,
    {
        let key = (E::relation_id(), id.raw());
        if let Some((birth, kind, entity, _)) = self.lifecycle481.get(&key) {
            if !birth
                || *kind != E::type_id()
                || *entity != crate::runtime::lifecycle_entity_id(E::type_id(), id.raw())
            {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "scalar edit requires a certified birth or an unchanged source owner",
                ));
            }
            self.reader.authority.require(crate::Permission::Write)?;
            self.objects::<E>()?;
            let (column, encoded) =
                crate::runtime::certify_scalar_field531::<E, V, F, P>(&self.reader, field, value)?;
            let (_, _, _, row) = self.lifecycle481.get_mut(&key).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "newborn source receipt disappeared during scalar certification",
                )
            })?;
            let slot = row.get_mut(column).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "newborn scalar column outside issued Physical row",
                )
            })?;
            if *slot == encoded {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "newborn scalar edit has no persisted change",
                ));
            }
            *slot = encoded;
            return Ok(self);
        }
        let patch = self
            .objects::<E>()?
            .stage_scalar_patch472(id, field, value)?;
        self.append_row_rewrite(patch)?;
        Ok(self)
    }

    /// Stage an independently declared *nonrelation* model field for an
    /// existing, source-certified object identity. It cannot mirror a Physical
    /// column; those are exclusively updated by the object-row issuer.
    pub fn set_nonrelation_field480<E: Object, V: ObjectValue>(
        &mut self,
        id: Id<E>,
        field: crate::FieldId,
        value: V,
    ) -> Result<&mut Self> {
        self.reader.authority.require(crate::Permission::Write)?;
        self.objects::<E>()?.get(id)?.ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                "source model-field owner absent from pinned Physical/B1",
            )
        })?;
        let schema = &self.reader.source.source_semantic_context460().schema;
        let semantic = kernel_types::SemanticId::new(field.raw());
        let definition = schema.field(semantic).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source model field has no declared schema definition",
            )
        })?;
        if definition.owner != E::type_id().into()
            || definition.value != crate::schema::type_to_kernel(&V::object_type())
            || schema
                .relation_column_ordinal(E::relation_id().into(), semantic)
                .is_some()
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source model field owner/type is invalid or overlaps Physical object columns",
            ));
        }
        let owner = crate::runtime::lifecycle_entity_id(E::type_id(), id.raw());
        let state = self
            .reader
            .source
            .source_non_relation_view462()
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "model field source epoch differs from Physical/B1",
                )
            })?;
        if !state.lifecycle.entities.contains(&owner)
            || !state
                .carriers
                .get(&E::type_id().into())
                .is_some_and(|members| members.contains(&owner))
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "model field owner lacks pinned lifecycle/carrier membership",
            ));
        }
        let encoded: kernel_model::Value = value.into_value().into();
        if state.fields.get(&(semantic, owner)) == Some(&encoded)
            || self.model_fields480.contains_key(&(semantic, owner))
            || self
                .lifecycle481
                .contains_key(&(E::relation_id(), id.raw()))
            || self
                .lifecycle_ref_fields481
                .contains_key(&(semantic, owner))
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "model field has no change or repeats a staged coordinate",
            ));
        }
        self.model_fields480.insert((semantic, owner), encoded);
        Ok(self)
    }

    pub fn create_graph941<E: Object>(&mut self, value: E) -> Result<&mut Self> {
        let mut draft = self.clone();
        draft.stage_graph942(value)?;
        draft.candidate()?;
        *self = draft;
        Ok(self)
    }

    pub(crate) fn stage_graph942<E: Object>(&mut self, value: E) -> Result<()> {
        if !self.graph_reserved942.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source graph registration is already in progress",
            ));
        }
        E::__reserve_source_graph942(&value, self)?;
        E::__stage_source_graph941(value, self)?;
        for ((relation, id), (kind, identity_column)) in &self.graph_reserved942 {
            let Some((true, actual_kind, entity, row)) = self.lifecycle481.get(&(*relation, *id))
            else {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "graph declares an identity with no exact staged Carrier birth",
                ));
            };
            if *actual_kind != *kind
                || *entity != crate::runtime::lifecycle_entity_id(*kind, *id)
                || !matches!(row.get(*identity_column), Some(crate::Value::HistoricalEntityRef(reference))
                    if reference.entity_type == *kind && reference.id == *id)
            {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "graph reserved identity differs from actual typed Carrier birth",
                ));
            }
        }
        self.graph_reserved942.clear();
        Ok(())
    }

    pub fn reserve_graph_birth942<E: Object>(&mut self, id: Id<E>) -> Result<()> {
        self.reader.authority.require(crate::Permission::Write)?;
        self.objects::<E>()?;
        let key = (E::relation_id(), id.raw());
        if self.graph_reserved942.contains_key(&key)
            || self.lifecycle481.contains_key(&key)
            || self.rewrites.contains_key(&key)
            || self.objects::<E>()?.get(id)?.is_some()
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source graph birth is duplicated or collides with pinned Physical/B1",
            ));
        }
        let identity_column = crate::object::object_contract::<E>()?
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source graph birth requires a typed identity contract",
                )
            })?
            .identity_column;
        self.graph_reserved942
            .insert(key, (E::type_id(), identity_column));
        Ok(())
    }

    /// Introduce a flat authoritative object in the pinned source. The lifecycle
    /// entity and its single Physical occurrence are one indivisible effect.
    /// Direct references use source B1 target certificates and mirrored
    /// nonrelation fields; explicitly declared Many/OwnedMany relationships
    /// require a source-certified edge issuer and are not implicit here.
    pub fn create_flat481<E: Object>(&mut self, value: E) -> Result<&mut Self> {
        self.reader.authority.require(crate::Permission::Write)?;
        self.require_flat_lifecycle_shape481::<E>()?;
        value.__source_empty_relationships483()?;
        let id = value.__identity_raw()?;
        let set = self.objects::<E>()?;
        if set.get(Id::new(id))?.is_some() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source object birth identity already exists",
            ));
        }
        let key = (E::relation_id(), id);
        if self.lifecycle481.contains_key(&key) || self.rewrites.contains_key(&key) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source object identity was already staged",
            ));
        }
        let entity = crate::runtime::lifecycle_entity_id(E::type_id(), id);
        let source = self
            .reader
            .source
            .source_non_relation_view462()
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "source lifecycle view does not match Physical epoch",
                )
            })?;
        if source.lifecycle.entities.contains(&entity)
            || source.carriers.values().any(|v| v.contains(&entity))
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source object birth collides with existing carrier/lifecycle",
            ));
        }
        let row = value.into_row();
        let mirrors = self.reference_mirrors481::<E>(&row, entity, true)?;
        self.lifecycle_ref_fields481.extend(mirrors);
        self.record_lifecycle1702(key, (true, E::type_id(), entity, row))?;
        Ok(self)
    }

    /// Remove one source-certified flat object. Incoming edges/references,
    /// including nonrelation ModelFields, remain subject to the kernel's
    /// globally indexed lifecycle receipt; no implicit cascade/fallback.
    pub fn delete_flat481<E: Object>(&mut self, id: Id<E>) -> Result<&mut Self> {
        self.reader.authority.require(crate::Permission::Write)?;
        self.require_flat_lifecycle_shape481::<E>()?;
        self.require_no_source_edges483::<E>(id)?;
        let key = (E::relation_id(), id.raw());
        if self.lifecycle481.contains_key(&key) || self.rewrites.contains_key(&key) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source object identity was already staged",
            ));
        }
        let value = self
            .objects::<E>()?
            .get(id)?
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::NotFound,
                    "source object death identity is absent",
                )
            })?
            .into_value();
        let entity = crate::runtime::lifecycle_entity_id(E::type_id(), id.raw());
        let source = self
            .reader
            .source
            .source_non_relation_view462()
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "source lifecycle view does not match Physical epoch",
                )
            })?;
        if !source.lifecycle.entities.contains(&entity)
            || !source
                .carriers
                .get(&E::type_id().into())
                .is_some_and(|c| c.contains(&entity))
        {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "object removal is missing its source lifecycle/carrier certificate",
            ));
        }
        let row = value.into_row();
        let mirrors = self.reference_mirrors481::<E>(&row, entity, false)?;
        self.lifecycle_ref_fields481.extend(mirrors);
        self.record_lifecycle1702(key, (false, E::type_id(), entity, row))?;
        Ok(self)
    }

    /// A declared relationship is an explicit schema edge, even though its
    /// field is intentionally absent from the inline object row. The birth
    /// issuer checks detached pending members; the death issuer checks the
    /// pinned B1 index before removing its owner. Neither silently discards
    /// relation data or invokes a full-Revision planner.
    fn require_flat_lifecycle_shape481<E: Object>(&self) -> Result<()> {
        self.objects::<E>()?;
        Ok(())
    }

    fn require_no_source_edges483<E: Object>(&self, id: Id<E>) -> Result<()> {
        for field in E::many_fields() {
            self.reader
                .authority
                .require(crate::Permission::ReadRelation(field.relation()))?;
            let witness = self
                .reader
                .source
                .source_relation_b1_witness475(field.relation().into())
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::InvariantViolation,
                        "source Many edge B1 certificate missing from pinned Physical epoch",
                    )
                })?;
            if !witness
                .typed_entity_positions(
                    0,
                    E::type_id().into(),
                    kernel_types::EntityId::new(id.raw()),
                )
                .is_empty()
            {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "source object has live declared Many/OwnedMany edges; closure required",
                ));
            }
        }
        Ok(())
    }

    /// Mirror the declared direct references into the independent model
    /// authority. Inbound targets are proven through B1 and Physical in the
    /// *same pinned epoch*, never via a live HEAD or a fallback query scan.
    fn reference_mirrors481<E: Object>(
        &self,
        row: &[crate::Value],
        owner: kernel_types::EntityId,
        birth: bool,
    ) -> Result<
        Vec<(
            (kernel_types::SemanticId, kernel_types::EntityId),
            Option<kernel_model::Value>,
        )>,
    > {
        let contract = crate::object::object_contract::<E>()?.ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source lifecycle requires a typed identity contract",
            )
        })?;
        let fields = E::fields();
        let mut result = Vec::new();
        for reference in &contract.references {
            let descriptor = fields.get(reference.column).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "reference is outside typed object field schema",
                )
            })?;
            let (target_relation, target_identity) = match descriptor.role() {
                crate::ObjectFieldRole::Reference {
                    target_relation,
                    target_identity_column,
                    ..
                }
                | crate::ObjectFieldRole::OptionalReference {
                    target_relation,
                    target_identity_column,
                    ..
                } => (target_relation, target_identity_column),
                _ => {
                    return Err(Error::new(
                        ErrorKind::InvalidSchema,
                        "source lifecycle reference contract no longer matches field role",
                    ));
                }
            };
            let value = row.get(reference.column).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source reference field absent from object row",
                )
            })?;
            let mirror = crate::runtime::mirrored_reference_value_for_role(
                value,
                reference.target_type,
                reference.optional,
            )?;
            if birth {
                let target_id = match value {
                    crate::Value::HistoricalEntityRef(r) if !reference.optional => Some(r.id),
                    crate::Value::Option(Some(inner)) if reference.optional => match inner.as_ref()
                    {
                        crate::Value::HistoricalEntityRef(r) => Some(r.id),
                        _ => {
                            return Err(Error::new(
                                ErrorKind::TypeMismatch,
                                "optional reference target is not a historical object identity",
                            ));
                        }
                    },
                    crate::Value::Option(None) if reference.optional => None,
                    _ => {
                        return Err(Error::new(
                            ErrorKind::TypeMismatch,
                            "reference field does not match its declared source type",
                        ));
                    }
                };
                if let Some(target_id) = target_id {
                    if self.staged_target_carrier_birth532(
                        target_relation,
                        reference.target_type,
                        target_identity,
                        target_id,
                    )? || self.graph_reserved942.get(&(target_relation, target_id))
                        == Some(&(reference.target_type, target_identity))
                    {
                        result.push(((reference.field.into(), owner), Some(mirror)));
                        continue;
                    }
                    let semantic: kernel_types::SemanticId = target_relation.into();
                    let witness = self
                        .reader
                        .source
                        .source_relation_b1_witness475(semantic)
                        .ok_or_else(|| {
                            Error::new(
                                ErrorKind::InvariantViolation,
                                "reference target B1 certificate is missing",
                            )
                        })?;
                    let count = witness.historical_entity_occurrence_count(
                        target_identity,
                        kernel_types::EntityId::new(target_id),
                    );
                    if count != 1 {
                        return Err(Error::new(
                            if count == 0 {
                                ErrorKind::NotFound
                            } else {
                                ErrorKind::Cardinality
                            },
                            "reference target is absent or ambiguous in pinned B1",
                        ));
                    }
                    let position = witness
                        .unique_historical_entity_position(
                            target_identity,
                            kernel_types::EntityId::new(target_id),
                        )
                        .ok_or_else(|| {
                            Error::new(
                                ErrorKind::InvariantViolation,
                                "reference target has no unique B1 occurrence",
                            )
                        })?;
                    let handle =
                        witness
                            .occurrence_handle_at_position(position)
                            .ok_or_else(|| {
                                Error::new(
                                    ErrorKind::InvariantViolation,
                                    "reference B1 handle absent",
                                )
                            })?;
                    let bound = self
                        .reader
                        .source
                        .bind_source_epoch([semantic])
                        .map_err(|_| {
                            Error::new(
                                ErrorKind::InvariantViolation,
                                "reference Physical epoch differs from B1",
                            )
                        })?;
                    let physical = kernel_revision::RelationMutationSource::row_at_handle(
                        bound.reader(),
                        semantic,
                        handle,
                    )
                    .ok_or_else(|| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            "reference target Physical occurrence missing",
                        )
                    })?;
                    if !witness
                        .certifies_physical_row_for_handle(handle, &physical)
                        .map_err(|_| {
                            Error::new(
                                ErrorKind::InvariantViolation,
                                "reference target equivalence proof failed",
                            )
                        })?
                    {
                        return Err(Error::new(
                            ErrorKind::InvariantViolation,
                            "reference target Physical/B1 certificate disagrees",
                        ));
                    }
                }
            }
            result.push((
                (reference.field.into(), owner),
                if birth { Some(mirror) } else { None },
            ));
        }
        Ok(result)
    }

    /// The only authority for a same-formation reference target that is
    /// absent from pinned B1: an exact typed Carrier birth in this plan.
    fn staged_target_carrier_birth532(
        &self,
        relation: RelationId,
        kind: crate::TypeId,
        identity_column: usize,
        id: u128,
    ) -> Result<bool> {
        let Some((born, actual_kind, entity, row)) = self.lifecycle481.get(&(relation, id)) else {
            return Ok(false);
        };
        if !*born
            || *actual_kind != kind
            || *entity != crate::runtime::lifecycle_entity_id(kind, id)
            || !matches!(row.get(identity_column),
                Some(crate::Value::HistoricalEntityRef(reference))
                if reference.entity_type == kind && reference.id == id)
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "reference target has no exact same-plan Carrier birth witness",
            ));
        }
        Ok(true)
    }

    fn staged_reference_target532<T: Object>(&self, id: Id<T>) -> Result<bool> {
        let contract = crate::object::object_contract::<T>()?.ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "reference target has no object identity contract",
            )
        })?;
        if self.staged_target_carrier_birth532(
            T::relation_id(),
            T::type_id(),
            contract.identity_column,
            id.raw(),
        )? {
            return Ok(true);
        }
        if self.reader.source_objects469::<T>()?.get(id)?.is_none() {
            return Err(Error::new(
                ErrorKind::NotFound,
                "reference target absent from pinned Physical/B1 and staged Carrier births",
            ));
        }
        Ok(false)
    }

    /// Compose one direct Ref edit with the existing formation receipt.
    /// A newborn owner retains a single Carrier birth; a pinned source owner
    /// retains a single exact Remove(old)/Insert(new) pair.
    pub fn set_reference<E, T, V, F, P>(
        &mut self,
        id: Id<E>,
        field: F,
        value: V,
    ) -> Result<&mut Self>
    where
        E: Object,
        T: Object,
        V: SourceReferenceValue474<T>,
        F: FnOnce(&E::Proxy) -> P,
        P: ObjectPatchField<E, V>,
    {
        let key = (E::relation_id(), id.raw());
        let staged_owner = match self.lifecycle481.get(&key) {
            Some((born, kind, entity, row)) => {
                if !*born
                    || *kind != E::type_id()
                    || *entity != crate::runtime::lifecycle_entity_id(E::type_id(), id.raw())
                {
                    return Err(Error::new(
                        ErrorKind::InvalidPlan,
                        "reference owner is not a certified same-plan Carrier birth",
                    ));
                }
                Some((*entity, row.clone()))
            }
            None => None,
        };
        if let Some((entity, mut row)) = staged_owner {
            self.reader.authority.require(crate::Permission::Write)?;
            self.objects::<E>()?;
            let (column, encoded, target) =
                crate::runtime::certify_reference_field532::<E, T, V, F, P>(
                    &self.reader,
                    field,
                    value,
                )?;
            if let Some(target) = target {
                self.staged_reference_target532(target)?;
            }
            let slot = row.get_mut(column).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "staged reference column outside Physical row",
                )
            })?;
            if *slot == encoded {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "staged reference edit has no persisted change",
                ));
            }
            *slot = encoded;
            let mirrors = self.reference_mirrors481::<E>(&row, entity, true)?;
            let (_, _, _, staged) = self.lifecycle481.get_mut(&key).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "staged reference owner disappeared",
                )
            })?;
            *staged = row;
            self.lifecycle_ref_fields481.extend(mirrors);
        } else {
            let staged_target = if let Some(target) = value.target_id474() {
                self.staged_reference_target532(target)?
            } else {
                false
            };
            let patch: SourceReferencePatch474 = self
                .objects::<E>()?
                .stage_reference_patch_with_target532::<T, V, F, P>(
                    id,
                    field,
                    value,
                    staged_target,
                )?;
            let relation = patch.patch.mutation.relation;
            self.append_row_rewrite(patch.patch)?;
            self.reference_rewrite_relations528.insert(relation);
        }
        Ok(self)
    }

    /// Issue one source-native non-owning edge to a target born in this plan.
    /// The existing owner has an exact pinned Physical/B1 occurrence. The
    /// newborn target is certified by this plan's typed lifecycle receipt.
    fn issue_existing_to_newborn_many950<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
        target: Id<T>,
    ) -> Result<SourceManyEdgePatch474> {
        let (birth, kind, entity, _) = self
            .lifecycle481
            .get(&(T::relation_id(), target.raw()))
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    "source Many newborn target has no typed same-plan birth",
                )
            })?;
        if !*birth
            || *kind != T::type_id()
            || *entity != crate::runtime::lifecycle_entity_id(T::type_id(), target.raw())
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source Many newborn target has an incompatible lifecycle transition",
            ));
        }
        let source = self.objects::<E>()?.get(owner)?.ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                "source Many newborn edge owner is absent from pinned Physical/B1",
            )
        })?;
        source.many_query471::<T>(field)?;
        let relation = E::many_fields()
            .into_iter()
            .find(|item| item.name() == field)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source Many newborn edge has no declared field",
                )
            })?;
        if relation.is_owned() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source Many newborn edge cannot bypass OwnedMany orphan/closure policy",
            ));
        }
        if relation.target_type() != T::type_id() || relation.target_relation() != T::relation_id()
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source Many newborn edge target differs from declared object type",
            ));
        }
        self.reader
            .authority
            .require(crate::Permission::WriteRelation(relation.relation()))?;
        self.reader
            .authority
            .require(crate::Permission::ReadRelation(relation.relation()))?;
        self.reader
            .source
            .source_relation_b1_witness475(relation.relation().into())
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "source Many newborn edge lacks pinned Physical/B1 relation witness",
                )
            })?;
        let row = vec![
            crate::Value::HistoricalEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: owner.raw(),
            }),
            crate::Value::HistoricalEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: target.raw(),
            }),
            crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: crate::runtime::lifecycle_entity_id(E::type_id(), owner.raw()).raw(),
            }),
            crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: crate::runtime::lifecycle_entity_id(T::type_id(), target.raw()).raw(),
            }),
        ];
        Ok(SourceManyEdgePatch474 {
            patch: SourceObjectPatch472 {
                database_identity: self.reader.database_identity,
                epoch: crate::runtime::SourceNativeEpoch466 {
                    source_revision: self.reader.revision(),
                    source_context: self.reader.source.source_semantic_context460().clone(),
                    local_source_owner1042: None,
                },
                owner_id: owner.raw(),
                mutation: ExactRelationMutation {
                    relation: relation.relation(),
                    inserted: vec![row],
                    removed: Vec::new(),
                },
            },
        })
    }

    /// Source-certified non-owning Many edge. Ownership/cascade effects are
    /// not admitted through this composer; they require a different lifecycle
    /// certificate and cannot be reduced to an ordinary edge mutation.
    pub fn change_many<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        target: Id<T>,
        action: SourceManyEdgeAction474,
    ) -> Result<&mut Self> {
        let patch = if action == SourceManyEdgeAction474::Attach
            && self
                .lifecycle481
                .contains_key(&(T::relation_id(), target.raw()))
        {
            self.issue_existing_to_newborn_many950(owner, field, target)?
        } else {
            self.objects::<E>()?
                .stage_many_edge474(owner, field, target, action)?
        };
        self.append_many(patch)?;
        Ok(self)
    }

    /// Replace the complete non-owning Many relationship of one persistent owner.
    /// The exact existing edges are read from the pinned Physical/B1 formation;
    /// all additions/removals are staged atomically in the same source plan.
    /// Pending updates of this owner/field are rejected instead of rebased.
    pub fn replace_many<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        targets: impl IntoIterator<Item = Id<T>>,
    ) -> Result<&mut Self> {
        let relationship = E::many_fields()
            .into_iter()
            .find(|item| item.name() == field)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source Many replacement field is not declared",
                )
            })?;
        if relationship.is_owned() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "OwnedMany replacement requires an orphan/closure certificate",
            ));
        }
        if relationship.target_type() != T::type_id()
            || relationship.target_relation() != T::relation_id()
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source Many replacement target type differs from its declared contract",
            ));
        }
        self.reader
            .authority
            .require(crate::Permission::WriteRelation(relationship.relation()))?;
        self.reader
            .authority
            .require(crate::Permission::ReadRelation(relationship.relation()))?;
        if self.edges.iter().any(|edge| {
            edge.patch.owner_id == owner.raw()
                && edge.patch.mutation.relation == relationship.relation()
        }) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source Many replacement conflicts with staged changes of the same field",
            ));
        }
        let source = self.objects::<E>()?.get(owner)?.ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                "source Many replacement owner is absent from the pinned Physical/B1",
            )
        })?;
        source.many_query471::<T>(field)?;
        let requested = targets.into_iter().map(Id::raw).collect::<Vec<_>>();
        let desired = requested.iter().copied().collect::<BTreeSet<_>>();
        if requested.len() != desired.len() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source Many replacement repeats one target identity",
            ));
        }
        let owner_ref = crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: E::type_id(),
            id: owner.raw(),
        });
        let current_rows =
            self.reader
                .execute(&crate::Query::scan(relationship.relation()).filter_eq(
                    0,
                    owner_ref.clone(),
                    relationship.source_equivalence(),
                ))?;
        let mut current = BTreeSet::<u128>::new();
        for row in current_rows.rows() {
            let [src, dst, live_src, live_dst] = row.as_slice() else {
                return Err(Error::new(
                    ErrorKind::InvariantViolation,
                    "source Many replacement observed a malformed Physical edge",
                ));
            };
            let crate::Value::HistoricalEntityRef(reference) = dst else {
                return Err(Error::new(
                    ErrorKind::InvariantViolation,
                    "source Many replacement observed an invalid target reference",
                ));
            };
            let expected_target = crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: crate::runtime::lifecycle_entity_id(T::type_id(), reference.id).raw(),
            });
            let expected_owner = crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: crate::runtime::lifecycle_entity_id(E::type_id(), owner.raw()).raw(),
            });
            if src != &owner_ref
                || reference.entity_type != T::type_id()
                || live_src != &expected_owner
                || live_dst != &expected_target
                || !current.insert(reference.id)
            {
                return Err(Error::new(
                    ErrorKind::InvariantViolation,
                    "source Many replacement observed invalid or duplicate edge support",
                ));
            }
        }
        let mut patches = Vec::new();
        for target in current.difference(&desired) {
            patches.push(self.objects::<E>()?.stage_many_edge474(
                owner,
                field,
                Id::<T>::new(*target),
                SourceManyEdgeAction474::Detach,
            )?);
        }
        for target in desired.difference(&current) {
            let id = Id::<T>::new(*target);
            patches.push(
                if self.lifecycle481.contains_key(&(T::relation_id(), *target)) {
                    self.issue_existing_to_newborn_many950(owner, field, id)?
                } else {
                    self.objects::<E>()?.stage_many_edge474(
                        owner,
                        field,
                        id,
                        SourceManyEdgeAction474::Attach,
                    )?
                },
            );
        }
        let prior = self.edges.len();
        for patch in patches {
            if let Err(error) = self.append_many(patch) {
                self.edges.truncate(prior);
                return Err(error);
            }
        }
        Ok(self)
    }

    fn stage_owned_transition951<E: Object, T: Object>(
        &mut self,
        before: Option<Id<E>>,
        after: Option<Id<E>>,
        field: &str,
        target: Id<T>,
    ) -> Result<()> {
        if self
            .owned_targets483
            .contains(&(T::type_id(), target.raw()))
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source OwnedMany target already has a staged exclusive-owner transition",
            ));
        }
        let patch = self
            .objects::<E>()?
            .stage_owned_edge475::<T>(field, target, before, after)?;
        self.owned_targets483.insert((T::type_id(), target.raw()));
        self.owned_edges483.push(patch);
        Ok(())
    }

    /// Attach a pinned unowned target to a pinned owner, with a global
    /// cross-relation exclusive-owner B1 receipt and no second publisher.
    pub fn attach_owned<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        target: Id<T>,
    ) -> Result<&mut Self> {
        self.stage_owned_transition951(None, Some(owner), field, target)?;
        Ok(self)
    }

    /// Detach an existing exclusive edge only under OrphanPolicy::Keep.
    /// DeleteIfUnowned requires an explicit lifecycle/closure issuer.
    pub fn detach_owned_keep<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        target: Id<T>,
    ) -> Result<&mut Self> {
        self.stage_owned_transition951(Some(owner), None, field, target)?;
        Ok(self)
    }

    /// Atomically transfer one exclusively owned target between two existing
    /// owners of the same declared OwnedMany field, with no orphan interval.
    pub fn transfer_owned<E: Object, T: Object>(
        &mut self,
        before: Id<E>,
        after: Id<E>,
        field: &str,
        target: Id<T>,
    ) -> Result<&mut Self> {
        self.stage_owned_transition951(Some(before), Some(after), field, target)?;
        Ok(self)
    }

    /// Replace all members of one OrphanPolicy::Keep OwnedMany field, retaining
    /// detached objects. Read the exact pinned edge set once, verify four-column
    /// Physical identities, then stage only the difference under global B1
    /// exclusivity receipts. A draft makes this atomic even for direct Plan users.
    pub fn replace_owned_keep<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        targets: impl IntoIterator<Item = Id<T>>,
    ) -> Result<&mut Self> {
        let edge = E::many_fields()
            .into_iter()
            .find(|item| item.name() == field)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source owned replacement field is not declared",
                )
            })?;
        if edge.orphan_policy() != Some(crate::OrphanPolicy::Keep) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source OwnedMany replacement requires keep-orphan policy; delete needs closure",
            ));
        }
        if edge.target_type() != T::type_id() || edge.target_relation() != T::relation_id() {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source OwnedMany replacement target differs from declared schema",
            ));
        }
        self.reader
            .authority
            .require(crate::Permission::ReadRelation(edge.relation()))?;
        self.reader
            .authority
            .require(crate::Permission::WriteRelation(edge.relation()))?;
        let owner_ref = crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: E::type_id(),
            id: owner.raw(),
        });
        if self.owned_edges483.iter().any(|previous| {
            previous.patch.mutation.relation == edge.relation()
                && previous
                    .patch
                    .mutation
                    .inserted
                    .iter()
                    .chain(previous.patch.mutation.removed.iter())
                    .any(|row| row.first() == Some(&owner_ref))
        }) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source owned replacement conflicts with staged owner-field changes",
            ));
        }
        let source = self.objects::<E>()?.get(owner)?.ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                "source OwnedMany replacement owner absent from pinned Physical/B1",
            )
        })?;
        source.many_query471::<T>(field)?;
        let requested = targets.into_iter().map(Id::raw).collect::<Vec<_>>();
        let desired = requested.iter().copied().collect::<BTreeSet<_>>();
        if desired.len() != requested.len() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source OwnedMany replacement repeats one target identity",
            ));
        }
        let rows = self
            .reader
            .execute(&crate::Query::scan(edge.relation()).filter_eq(
                0,
                owner_ref.clone(),
                edge.source_equivalence(),
            ))?;
        let mut current = BTreeSet::new();
        for row in rows.rows() {
            let [src, dst, live_src, live_dst] = row.as_slice() else {
                return Err(Error::new(
                    ErrorKind::InvariantViolation,
                    "source OwnedMany replacement saw malformed edge",
                ));
            };
            let crate::Value::HistoricalEntityRef(reference) = dst else {
                return Err(Error::new(
                    ErrorKind::InvariantViolation,
                    "source OwnedMany replacement saw invalid target",
                ));
            };
            let expected_owner = crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: crate::runtime::lifecycle_entity_id(E::type_id(), owner.raw()).raw(),
            });
            let expected_target = crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: crate::runtime::lifecycle_entity_id(T::type_id(), reference.id).raw(),
            });
            if src != &owner_ref
                || reference.entity_type != T::type_id()
                || live_src != &expected_owner
                || live_dst != &expected_target
                || !current.insert(reference.id)
            {
                return Err(Error::new(
                    ErrorKind::InvariantViolation,
                    "source OwnedMany replacement saw invalid or duplicate support",
                ));
            }
        }
        let mut draft = self.clone();
        for target in current.difference(&desired) {
            draft.stage_owned_transition951::<E, T>(Some(owner), None, field, Id::new(*target))?;
        }
        for target in desired.difference(&current) {
            draft.stage_owned_transition951::<E, T>(None, Some(owner), field, Id::new(*target))?;
        }
        *self = draft;
        Ok(self)
    }

    /// Attach a *previously existing* typed target to a newborn owner in
    /// this very plan. The owner is certified by the staged birth receipt,
    /// the target by the pinned Physical/B1 reader. Both rows enter one WAL.
    /// OwnedMany needs an additional cross-relation exclusivity certificate.
    pub fn attach_newborn_many483<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        target: Id<T>,
    ) -> Result<&mut Self> {
        let key = (E::relation_id(), owner.raw());
        let Some((true, kind, entity, _)) = self.lifecycle481.get(&key) else {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "newborn Many attach requires an object birth in the same source plan",
            ));
        };
        if *kind != E::type_id()
            || *entity != crate::runtime::lifecycle_entity_id(E::type_id(), owner.raw())
        {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "staged newborn identity/lifecycle witness disagrees",
            ));
        }
        self.objects::<E>()?;
        let relation = E::many_fields()
            .into_iter()
            .find(|item| item.name() == field)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "newborn Many field absent from declared schema",
                )
            })?;
        if relation.is_owned() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "newborn OwnedMany attach requires a global exclusive-owner witness",
            ));
        }
        if relation.target_type() != T::type_id() || relation.target_relation() != T::relation_id()
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "newborn Many target type disagrees with declared relation",
            ));
        }
        self.reader
            .authority
            .require(crate::Permission::WriteRelation(relation.relation()))?;
        self.reader
            .authority
            .require(crate::Permission::ReadRelation(relation.relation()))?;
        self.reader
            .source
            .source_relation_b1_witness475(relation.relation().into())
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "newborn edge lacks pinned B1 relation witness",
                )
            })?;
        let staged_target_birth = match self.lifecycle481.get(&(T::relation_id(), target.raw())) {
            Some((true, kind, entity, _))
                if *kind == T::type_id()
                    && *entity
                        == crate::runtime::lifecycle_entity_id(T::type_id(), target.raw()) =>
            {
                true
            }
            Some(_) => {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "newborn Many target has an incompatible staged lifecycle transition",
                ));
            }
            None => false,
        };
        if !staged_target_birth && self.reader.source_objects469::<T>()?.get(target)?.is_none() {
            return Err(Error::new(
                ErrorKind::NotFound,
                "newborn Many target is absent from pinned Physical/B1 and staged births",
            ));
        }
        let row = vec![
            crate::Value::HistoricalEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: owner.raw(),
            }),
            crate::Value::HistoricalEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: target.raw(),
            }),
            crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: crate::runtime::lifecycle_entity_id(E::type_id(), owner.raw()).raw(),
            }),
            crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: crate::runtime::lifecycle_entity_id(T::type_id(), target.raw()).raw(),
            }),
        ];
        let patch = SourceManyEdgePatch474 {
            patch: SourceObjectPatch472 {
                database_identity: self.reader.database_identity,
                epoch: crate::runtime::SourceNativeEpoch466 {
                    source_revision: self.reader.revision(),
                    source_context: self.reader.source.source_semantic_context460().clone(),
                    local_source_owner1042: None,
                },
                owner_id: owner.raw(),
                mutation: ExactRelationMutation {
                    relation: relation.relation(),
                    inserted: vec![row],
                    removed: Vec::new(),
                },
            },
        };
        self.append_many(patch)?;
        Ok(self)
    }

    /// Attach an existing object to a newly born exclusive owner. Every
    /// incoming owning relation of the target type is checked through the
    /// pinned, typed B1 index; no source graph scan or retained owner catalog.
    /// Competing attachments within the same staged plan are also rejected.
    pub fn attach_newborn_owned483<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        target: Id<T>,
    ) -> Result<&mut Self> {
        let key = (E::relation_id(), owner.raw());
        let Some((true, kind, entity, _)) = self.lifecycle481.get(&key) else {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "newborn owned attach requires birth in the same source plan",
            ));
        };
        if *kind != E::type_id()
            || *entity != crate::runtime::lifecycle_entity_id(E::type_id(), owner.raw())
        {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "newborn owned identity/lifecycle witness disagrees",
            ));
        }
        self.objects::<E>()?;
        let edge = E::many_fields()
            .into_iter()
            .find(|item| item.name() == field)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "newborn owned field absent from declared schema",
                )
            })?;
        let policy = edge.orphan_policy().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "newborn owned attach requires explicit OwnedMany",
            )
        })?;
        if edge.target_type() != T::type_id() || edge.target_relation() != T::relation_id() {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "newborn owned target disagrees with declared relationship",
            ));
        }
        let schema = &self.reader.source.source_semantic_context460().schema;
        let contract = schema
            .owned_relationship(edge.relation().into())
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "newborn OwnedMany lacks authoritative schema contract",
                )
            })?;
        let matching = matches!(
            (policy, contract.orphan_policy),
            (
                crate::OrphanPolicy::Keep,
                kernel_schema::OrphanPolicyDef::Keep
            ) | (
                crate::OrphanPolicy::DeleteIfUnowned,
                kernel_schema::OrphanPolicyDef::DeleteIfUnowned
            )
        );
        if !matching
            || contract.target_relation != T::relation_id().into()
            || schema.owned_target_column_binding(contract) != Some((1, T::type_id().into()))
        {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                "newborn OwnedMany schema target/policy disagree",
            ));
        }
        self.reader
            .authority
            .require(crate::Permission::WriteRelation(edge.relation()))?;
        self.reader
            .authority
            .require(crate::Permission::ReadRelation(edge.relation()))?;
        let staged_target_birth = match self.lifecycle481.get(&(T::relation_id(), target.raw())) {
            Some((true, kind, entity, _))
                if *kind == T::type_id()
                    && *entity
                        == crate::runtime::lifecycle_entity_id(T::type_id(), target.raw()) =>
            {
                true
            }
            Some(_) => {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "newborn OwnedMany target has an incompatible staged lifecycle transition",
                ));
            }
            None => false,
        };
        if !staged_target_birth && self.reader.source_objects469::<T>()?.get(target)?.is_none() {
            return Err(Error::new(
                ErrorKind::NotFound,
                "newborn OwnedMany target absent from source Physical/B1 and staged births",
            ));
        }
        for owned in schema
            .owned_relationships()
            .filter(|item| item.target_relation == T::relation_id().into())
        {
            self.reader
                .authority
                .require(crate::Permission::ReadRelation(RelationId::new(
                    owned.relation.raw(),
                )))?;
            let (column, ty) = schema.owned_target_column_binding(owned).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "owning relation lacks typed target binding",
                )
            })?;
            let witness = self
                .reader
                .source
                .source_relation_b1_witness475(owned.relation)
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::InvariantViolation,
                        "owning relation missing pinned B1 witness",
                    )
                })?;
            if !witness
                .typed_entity_positions(column, ty, kernel_types::EntityId::new(target.raw()))
                .is_empty()
            {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "target already has an exclusive owner in pinned B1",
                ));
            }
        }
        if !self.owned_targets483.insert((T::type_id(), target.raw())) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "one staged target cannot have multiple newborn owners",
            ));
        }
        let row = vec![
            crate::Value::HistoricalEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: owner.raw(),
            }),
            crate::Value::HistoricalEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: target.raw(),
            }),
            crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: crate::runtime::lifecycle_entity_id(E::type_id(), owner.raw()).raw(),
            }),
            crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: crate::runtime::lifecycle_entity_id(T::type_id(), target.raw()).raw(),
            }),
        ];
        self.owned_edges483.push(SourceOwnedEdgePatch475 {
            patch: SourceObjectPatch472 {
                database_identity: self.reader.database_identity,
                epoch: crate::runtime::SourceNativeEpoch466 {
                    source_revision: self.reader.revision(),
                    source_context: self.reader.source.source_semantic_context460().clone(),
                    local_source_owner1042: None,
                },
                owner_id: owner.raw(),
                mutation: ExactRelationMutation {
                    relation: edge.relation(),
                    inserted: vec![row],
                    removed: Vec::new(),
                },
            },
        });
        Ok(self)
    }

    fn append_row_rewrite(&mut self, patch: SourceObjectPatch472) -> Result<()> {
        patch.validate_formation473(self.reader.database_identity, &self.reader)?;
        let key = (patch.mutation.relation, patch.owner_id);
        if self.lifecycle481.contains_key(&key) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "object cannot be rewritten and created/deleted in one source plan",
            ));
        }
        if patch.mutation.removed.len() != 1 || patch.mutation.inserted.len() != 1 {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source object rewrite must replace exactly one certified occurrence",
            ));
        }
        let old = &patch.mutation.removed[0];
        let new = &patch.mutation.inserted[0];
        if old.len() != new.len() || old == new {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source object rewrite has an invalid or empty field delta",
            ));
        }
        if let Some(existing) = self.rewrites.get_mut(&key) {
            if existing.mutation.removed[0] != *old {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "two patches of one object disagree on the pinned source occurrence",
                ));
            }
            let combined = &mut existing.mutation.inserted[0];
            for (column, (before, after)) in old.iter().zip(new.iter()).enumerate() {
                if before != after {
                    if combined[column] != *before {
                        return Err(Error::new(
                            ErrorKind::InvalidPlan,
                            "two staged patches write the same source object column",
                        ));
                    }
                    combined[column] = after.clone();
                }
            }
        } else {
            self.rewrites.insert(key, patch);
        }
        Ok(())
    }

    fn append_many(&mut self, patch: SourceManyEdgePatch474) -> Result<()> {
        patch
            .patch
            .validate_formation473(self.reader.database_identity, &self.reader)?;
        let mutation = &patch.patch.mutation;
        if mutation.inserted.is_empty() == mutation.removed.is_empty()
            || mutation.inserted.len() + mutation.removed.len() != 1
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source Many patch must insert or remove one occurrence",
            ));
        }
        if self.edges.iter().any(|previous| {
            previous.patch.mutation.relation == mutation.relation
                && ((!mutation.removed.is_empty()
                    && previous.patch.mutation.removed == mutation.removed)
                    || (!mutation.inserted.is_empty()
                        && previous.patch.mutation.inserted == mutation.inserted))
        }) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source plan duplicates the same non-owning edge occurrence",
            ));
        }
        self.edges.push(patch);
        Ok(())
    }

    fn record_lifecycle1702(
        &mut self,
        key: (RelationId, u128),
        value: (bool, crate::TypeId, kernel_types::EntityId, crate::Row),
    ) -> Result<()> {
        if self.lifecycle481.contains_key(&key) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source lifecycle occurred twice",
            ));
        }
        let (ins, del) = self
            .lifecycle_geometry1702
            .get(&key.0)
            .copied()
            .unwrap_or_default();
        let geometry = if value.0 {
            ins.checked_add(1).map(|ins| (ins, del))
        } else {
            del.checked_add(1).map(|del| (ins, del))
        }
        .ok_or_else(|| Error::new(ErrorKind::ResourceLimit, "source lifecycle extent overflow"))?;
        if !value.0 {
            self.lifecycle_deaths1702.insert(key);
        }
        self.lifecycle481.insert(key, value);
        self.lifecycle_geometry1702.insert(key.0, geometry);
        Ok(())
    }

    /// Check precisely the fallible candidate admission, without converting
    /// any inserted row to a second typed payload merely to stage a write.
    /// Removed rows still go through the same independent Physical/B1 test.
    pub(crate) fn admit_stage1702(&self) -> Result<SourceEffectPreview478> {
        use crate::source_candidate478::ExactCandidateCore478 as Core;
        if !self.graph_reserved942.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "unfulfilled provisional graph births cannot be issued as a Carrier candidate",
            ));
        }
        let no_effect = || {
            Error::new(
                ErrorKind::InvalidPlan,
                "cannot publish an empty source plan",
            )
        };
        let overflow = || Error::new(ErrorKind::ResourceLimit, "source candidate extent overflow");
        struct Geometry<'a> {
            inserted: usize,
            removed: Vec<&'a crate::Row>,
        }
        let mut relations = BTreeMap::<RelationId, Geometry<'_>>::new();
        if let Some(closure) = &self.certified_owned_closure951 {
            if !self.rewrites.is_empty()
                || !self.edges.is_empty()
                || !self.owned_edges483.is_empty()
                || !self.owned_targets483.is_empty()
                || !self.lifecycle481.is_empty()
                || !self.lifecycle_ref_fields481.is_empty()
                || !self.model_fields480.is_empty()
            {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "source closure cannot silently discard independent staged effects",
                ));
            }
            for mutation in closure.exact_mutations478() {
                if relations
                    .insert(
                        mutation.relation,
                        Geometry {
                            inserted: mutation.inserted.len(),
                            removed: mutation.removed.iter().collect(),
                        },
                    )
                    .is_some()
                {
                    return Err(Error::new(
                        ErrorKind::InvalidPlan,
                        "candidate duplicates one relation delta",
                    ));
                }
            }
        } else {
            for patch in self
                .rewrites
                .values()
                .chain(self.edges.iter().map(|edge| &edge.patch))
                .chain(self.owned_edges483.iter().map(|edge| &edge.patch))
            {
                let mutation = &patch.mutation;
                let entry = relations
                    .entry(mutation.relation)
                    .or_insert_with(|| Geometry {
                        inserted: 0,
                        removed: Vec::new(),
                    });
                entry.inserted = entry
                    .inserted
                    .checked_add(mutation.inserted.len())
                    .ok_or_else(overflow)?;
                for row in &mutation.removed {
                    if entry.removed.contains(&row) {
                        return Err(Error::new(
                            ErrorKind::InvalidPlan,
                            "source plan would consume one source occurrence more than once",
                        ));
                    }
                    entry.removed.push(row);
                }
            }
            for (&relation, &(inserted, _)) in &self.lifecycle_geometry1702 {
                let entry = relations.entry(relation).or_insert_with(|| Geometry {
                    inserted: 0,
                    removed: Vec::new(),
                });
                entry.inserted = entry.inserted.checked_add(inserted).ok_or_else(overflow)?;
            }
            for key in &self.lifecycle_deaths1702 {
                let Some((false, _, _, row)) = self.lifecycle481.get(key) else {
                    return Err(Error::new(
                        ErrorKind::InvariantViolation,
                        "source lifecycle death geometry differs",
                    ));
                };
                relations
                    .get_mut(&key.0)
                    .ok_or_else(|| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            "source lifecycle geometry omitted a removal",
                        )
                    })?
                    .removed
                    .push(row);
            }
            if relations.is_empty() && self.model_fields480.is_empty() {
                return Err(no_effect());
            }
        }
        let mut inserted = 0usize;
        let mut removed = 0usize;
        for (&relation, geometry) in &relations {
            if geometry.inserted == 0 && geometry.removed.is_empty() {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "candidate contains an empty effect",
                ));
            }
            let semantic = relation.into();
            Core::certify_candidate_read1702(&self.reader, semantic)?;
            inserted = inserted
                .checked_add(geometry.inserted)
                .ok_or_else(overflow)?;
            removed = removed
                .checked_add(geometry.removed.len())
                .ok_or_else(overflow)?;
        }
        for (&relation, geometry) in &relations {
            let raw = geometry
                .removed
                .iter()
                .map(|row| {
                    row.iter()
                        .cloned()
                        .map(Into::into)
                        .collect::<kernel_query::Row>()
                })
                .collect::<Vec<_>>();
            Core::certify_exact_removals503(&self.reader, relation.into(), &raw)?;
        }
        Ok(SourceEffectPreview478 {
            source_revision: self.reader.revision(),
            target_revision: crate::RevisionId::new(
                self.reader
                    .revision()
                    .raw()
                    .checked_add(1)
                    .ok_or_else(overflow)?,
            ),
            touched_relations: relations.len(),
            inserted_occurrences: inserted,
            removed_occurrences: removed,
        })
    }

    pub(crate) fn materialize_stage1702(&self) -> Result<SourcePlanCandidate479> {
        let effects = self.mutations()?;
        Ok(SourcePlanCandidate479 {
            core: crate::source_candidate478::ExactCandidateCore478::materialize_admitted1702(
                self.reader.clone(),
                &effects,
            ),
        })
    }

    fn mutations(&self) -> Result<Vec<ExactRelationMutation>> {
        if let Some(closure) = &self.certified_owned_closure951 {
            if !self.rewrites.is_empty()
                || !self.edges.is_empty()
                || !self.owned_edges483.is_empty()
                || !self.owned_targets483.is_empty()
                || !self.lifecycle481.is_empty()
                || !self.lifecycle_ref_fields481.is_empty()
                || !self.graph_reserved942.is_empty()
                || !self.model_fields480.is_empty()
            {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "source closure cannot silently discard independent staged effects",
                ));
            }
            return Ok(closure.exact_mutations478().to_vec());
        }
        let mut combined = BTreeMap::<RelationId, ExactRelationMutation>::new();
        for patch in self
            .rewrites
            .values()
            .chain(self.edges.iter().map(|edge| &edge.patch))
            .chain(self.owned_edges483.iter().map(|edge| &edge.patch))
        {
            let mutation = &patch.mutation;
            let entry =
                combined
                    .entry(mutation.relation)
                    .or_insert_with(|| ExactRelationMutation {
                        relation: mutation.relation,
                        inserted: Vec::new(),
                        removed: Vec::new(),
                    });
            for old in &mutation.removed {
                if entry.removed.contains(old) {
                    return Err(Error::new(
                        ErrorKind::InvalidPlan,
                        "source plan would consume one source occurrence more than once",
                    ));
                }
                entry.removed.push(old.clone());
            }
            entry.inserted.extend(mutation.inserted.iter().cloned());
        }
        for (&(relation, _), (birth, _, _, row)) in &self.lifecycle481 {
            let entry = combined
                .entry(relation)
                .or_insert_with(|| ExactRelationMutation {
                    relation,
                    inserted: Vec::new(),
                    removed: Vec::new(),
                });
            if *birth {
                entry.inserted.push(row.clone());
            } else {
                entry.removed.push(row.clone());
            }
        }
        if combined.is_empty() && self.model_fields480.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "cannot publish an empty source plan",
            ));
        }
        Ok(combined.into_values().collect())
    }

    fn model_delta480(&self) -> kernel_durability::DurableModelDelta {
        if let Some(closure) = &self.certified_owned_closure951 {
            return closure.exact_model_delta951();
        }
        let mut carriers = BTreeMap::<
            crate::TypeId,
            (Vec<kernel_types::EntityId>, Vec<kernel_types::EntityId>),
        >::new();
        let mut born = Vec::new();
        let mut dead = Vec::new();
        for (birth, kind, entity, _) in self.lifecycle481.values() {
            let entry = carriers.entry(*kind).or_default();
            if *birth {
                entry.0.push(*entity);
                born.push(*entity);
            } else {
                entry.1.push(*entity);
                dead.push(*entity);
            }
        }
        // The typed historical key order of lifecycle481 is not the order of
        // lifecycle EntityId (derived in a different hash domain). Durable
        // deltas use canonical *semantic coordinates*, independent of the
        // incoming staged order or object-relation ID ordering.
        born.sort_unstable();
        dead.sort_unstable();
        let carriers = carriers
            .into_iter()
            .map(|(kind, (mut inserted, mut removed))| {
                inserted.sort_unstable();
                removed.sort_unstable();
                kernel_durability::DurableCarrierPatch {
                    carrier: kind.into(),
                    target_present: true,
                    inserted: inserted.into(),
                    removed: removed.into(),
                }
            })
            .collect();
        let mut fields = self
            .model_fields480
            .iter()
            .map(
                |(&(field, owner), value)| kernel_durability::DurableFieldPatch {
                    field,
                    owner,
                    value: Some(value.clone()),
                },
            )
            .chain(
                self.lifecycle_ref_fields481
                    .iter()
                    .map(
                        |(&(field, owner), value)| kernel_durability::DurableFieldPatch {
                            field,
                            owner,
                            value: value.clone(),
                        },
                    ),
            )
            .collect::<Vec<_>>();
        fields.sort_by_key(|patch| (patch.field, patch.owner));
        kernel_durability::DurableModelDelta::from_parts(
            kernel_durability::DurableModelDeltaFields {
                carriers,
                lifecycle_entities_inserted: (born.clone()).into(),
                lifecycle_roots_inserted: (born).into(),
                lifecycle_entities_removed: (dead.clone()).into(),
                lifecycle_roots_removed: (dead).into(),
                fields,
                ..Default::default()
            },
        )
    }

    /// Validate FIFO source occurrence consumption and evaluate any ordinary
    /// relational query on the exact proposed world before publishing.
    pub fn candidate(&self) -> Result<SourcePlanCandidate479> {
        if !self.graph_reserved942.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "unfulfilled provisional graph births cannot be issued as a Carrier candidate",
            ));
        }
        let effects = self.mutations()?;
        Ok(SourcePlanCandidate479 {
            core: crate::source_candidate478::ExactCandidateCore478::issue_with_model480(
                self.reader.clone(),
                &effects,
                !self.model_fields480.is_empty()
                    || !self.lifecycle481.is_empty()
                    || self.certified_owned_closure951.is_some(),
            )?,
        })
    }

    /// A causal observation references the complete, already-admitted source
    /// effect at the read's stage, not a speculative full Revision. This single
    /// cumulative prefix is equivalent to its accepted stage chain for the
    /// relational state read by the candidate overlay.
    pub(crate) fn causal_prefix489(&self) -> Result<kernel_durability::DurableIntentPrefix> {
        if self.is_empty484() {
            return Ok(kernel_durability::DurableIntentPrefix::empty());
        }
        let segment = self
            .mutations()?
            .into_iter()
            .map(|mutation| kernel_durability::DurableRelationMutation {
                relation: mutation.relation.into(),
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
                object_field_writes: Vec::new(),
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            })
            .collect();
        Ok(kernel_durability::DurableIntentPrefix::empty().append(segment))
    }

    pub(crate) fn commit_effects(
        &self,
        database_identity: u64,
    ) -> Result<(
        crate::runtime::SourceNativeEpoch466,
        Vec<ExactRelationMutation>,
        kernel_durability::DurableModelDelta,
    )> {
        if database_identity != self.reader.database_identity {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source plan belongs to a different database owner",
            ));
        }
        if let Some(closure) = &self.certified_owned_closure951 {
            closure.validate_journal_formation477(self.reader.database_identity, &self.reader)?;
            closure.verify_live_authority951()?;
        }
        // Issue the same FIFO-admitted mutation set used by candidate().
        self.candidate()?;
        Ok((
            crate::runtime::SourceNativeEpoch466 {
                source_revision: self.reader.revision(),
                source_context: self.reader.source.source_semantic_context460().clone(),
                local_source_owner1042: None,
            },
            self.mutations()?,
            self.model_delta480(),
        ))
    }
}

impl crate::SourceNativeDatabase466 {
    /// One plan-shaped source-native formation, with no strong full `Plan` or
    /// `Revision` owner, and no database writer retained during staging.
    pub fn plan(&self) -> Result<SourcePlan479> {
        Ok(SourcePlan479::new(
            self.snapshot()?.detach_source_native468()?,
        ))
    }

    pub(crate) fn commit_source_plan_with_guard496(
        &self,
        plan: &SourcePlan479,
        id: TransactionId,
        observations: &[kernel_plan::RuntimeRelationalCausalObservation],
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        footprint: Option<&kernel_plan::RuntimeGuardObservationFootprint>,
    ) -> Result<crate::CommitOutcome> {
        let (epoch, effects, model_delta) =
            plan.commit_effects(self.snapshot()?.source_database_identity472())?;
        crate::security::with_source_plan_publication_authority943(
            plan,
            &effects,
            &model_delta,
            || {
                self.commit_exact_source_native_mixed_guarded496(
                    id,
                    &epoch,
                    &effects,
                    &model_delta,
                    observations,
                    client_guard_digest,
                    footprint,
                    plan.source_scalar_reissue_eligible536()
                        .then(|| plan.source_formation495().source.checkpoint())
                        .flatten(),
                )
            },
        )
    }
}
