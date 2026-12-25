use std::sync::Arc;

use kernel_types::{EntityId, RevisionId, SemanticId, StableRowHandle};

use crate::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CarrierOwner {
    Entity(EntityId),
    Relation(SemanticId),
    /// Migration-only owner for legacy row constructors that have not yet been
    /// cut over to relation-bound Carrier ingress.
    MigrationUnboundRelation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carrier {
    payload: CarrierPayload,
    owner: CarrierOwner,
    source_revision: RevisionId,
    occurrence: StableRowHandle,
    semantic_coordinates: Arc<[CarrierSemanticCoordinate]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CarrierPayload {
    OpaqueFrame(Arc<[u8]>),
    RelationRow(Arc<Vec<Value>>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierSemanticCoordinate {
    coordinate: SemanticId,
    equivalence: SemanticId,
    key: Arc<[u8]>,
}

impl CarrierSemanticCoordinate {
    #[must_use]
    pub fn new(coordinate: SemanticId, equivalence: SemanticId, key: impl Into<Arc<[u8]>>) -> Self {
        Self {
            coordinate,
            equivalence,
            key: key.into(),
        }
    }
    #[must_use]
    pub const fn coordinate(&self) -> SemanticId {
        self.coordinate
    }
    #[must_use]
    pub const fn equivalence(&self) -> SemanticId {
        self.equivalence
    }
    #[must_use]
    pub fn key(&self) -> &[u8] {
        &self.key
    }
}

impl Carrier {
    #[must_use]
    pub fn new(
        frame: impl Into<Arc<[u8]>>,
        entity: EntityId,
        source_revision: RevisionId,
        occurrence: StableRowHandle,
        semantic_coordinates: impl Into<Arc<[CarrierSemanticCoordinate]>>,
    ) -> Self {
        Self::new_with_owner(
            CarrierPayload::OpaqueFrame(frame.into()),
            CarrierOwner::Entity(entity),
            source_revision,
            occurrence,
            semantic_coordinates,
        )
    }

    #[must_use]
    pub fn new_relation_row(
        row: impl Into<Arc<Vec<Value>>>,
        entity: EntityId,
        source_revision: RevisionId,
        occurrence: StableRowHandle,
        semantic_coordinates: impl Into<Arc<[CarrierSemanticCoordinate]>>,
    ) -> Self {
        Self::new_with_owner(
            CarrierPayload::RelationRow(row.into()),
            CarrierOwner::Entity(entity),
            source_revision,
            occurrence,
            semantic_coordinates,
        )
    }

    #[must_use]
    pub fn new_relation_occurrence(
        relation: SemanticId,
        row: impl Into<Arc<Vec<Value>>>,
        source_revision: RevisionId,
        occurrence: StableRowHandle,
        semantic_coordinates: impl Into<Arc<[CarrierSemanticCoordinate]>>,
    ) -> Self {
        Self::new_with_owner(
            CarrierPayload::RelationRow(row.into()),
            CarrierOwner::Relation(relation),
            source_revision,
            occurrence,
            semantic_coordinates,
        )
    }

    #[must_use]
    pub fn migration_unbound_relation_row(row: Vec<Value>, occurrence: StableRowHandle) -> Self {
        Self::new_with_owner(
            CarrierPayload::RelationRow(Arc::new(row)),
            CarrierOwner::MigrationUnboundRelation,
            RevisionId::new(0),
            occurrence,
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        )
    }

    fn new_with_owner(
        payload: CarrierPayload,
        owner: CarrierOwner,
        source_revision: RevisionId,
        occurrence: StableRowHandle,
        semantic_coordinates: impl Into<Arc<[CarrierSemanticCoordinate]>>,
    ) -> Self {
        Self {
            payload,
            owner,
            source_revision,
            occurrence,
            semantic_coordinates: semantic_coordinates.into(),
        }
    }

    /// Rebind only the provenance of an existing immutable Carrier payload.
    /// Callers must independently certify the original birth epoch from
    /// source-issued occurrence identities before invoking this method.
    #[must_use]
    pub fn with_certified_birth_epoch(&self, source_revision: RevisionId) -> Self {
        Self {
            source_revision,
            ..self.clone()
        }
    }

    /// Rebind the previous Carrier envelope to independently authenticated
    /// checkpoint/B1 and Γ lineage. This never changes its row or handle.
    #[must_use]
    pub fn with_certified_origin658(
        &self,
        source_revision: RevisionId,
        semantic_coordinates: impl Into<Arc<[CarrierSemanticCoordinate]>>,
    ) -> Self {
        Self {
            source_revision,
            semantic_coordinates: semantic_coordinates.into(),
            ..self.clone()
        }
    }

    #[must_use]
    pub const fn owner(&self) -> CarrierOwner {
        self.owner
    }
    #[must_use]
    pub fn entity(&self) -> EntityId {
        match self.owner {
            CarrierOwner::Entity(entity) => entity,
            _ => panic!("Carrier is not entity-owned"),
        }
    }
    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }
    #[must_use]
    pub const fn occurrence(&self) -> StableRowHandle {
        self.occurrence
    }
    #[must_use]
    pub fn frame(&self) -> &[u8] {
        match &self.payload {
            CarrierPayload::OpaqueFrame(frame) => frame,
            CarrierPayload::RelationRow(_) => panic!("relation-row Carrier has no opaque frame"),
        }
    }
    #[must_use]
    pub fn frame_arc(&self) -> Arc<[u8]> {
        match &self.payload {
            CarrierPayload::OpaqueFrame(frame) => Arc::clone(frame),
            CarrierPayload::RelationRow(_) => panic!("relation-row Carrier has no opaque frame"),
        }
    }
    #[must_use]
    pub fn relation_row(&self) -> Option<&Vec<Value>> {
        match &self.payload {
            CarrierPayload::OpaqueFrame(_) => None,
            CarrierPayload::RelationRow(row) => Some(row),
        }
    }
    #[must_use]
    pub fn relation_row_arc(&self) -> Option<Arc<Vec<Value>>> {
        match &self.payload {
            CarrierPayload::OpaqueFrame(_) => None,
            CarrierPayload::RelationRow(row) => Some(Arc::clone(row)),
        }
    }
    #[must_use]
    pub fn semantic_coordinate(
        &self,
        coordinate: SemanticId,
        equivalence: SemanticId,
    ) -> Option<&[u8]> {
        self.semantic_coordinates
            .iter()
            .find(|candidate| {
                candidate.coordinate() == coordinate && candidate.equivalence() == equivalence
            })
            .map(CarrierSemanticCoordinate::key)
    }
    #[must_use]
    pub fn semantic_coordinates(&self) -> &[CarrierSemanticCoordinate] {
        &self.semantic_coordinates
    }

    /// Share the immutable, already-owned coordinate payload with exact lineage.
    #[must_use]
    pub fn semantic_coordinates_arc1084(&self) -> Arc<[CarrierSemanticCoordinate]> {
        Arc::clone(&self.semantic_coordinates)
    }
}
