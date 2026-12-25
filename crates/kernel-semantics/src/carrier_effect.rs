use std::collections::BTreeSet;
use std::sync::Arc;

pub use kernel_model::{Carrier, CarrierOwner, CarrierPayload, CarrierSemanticCoordinate};
use kernel_types::{RevisionId, StableRowHandle};

/// Exact source-relative physical occurrence authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceOccurrenceHandle {
    pub revision: RevisionId,
    pub owner: CarrierOwner,
    pub occurrence: StableRowHandle,
}

impl SourceOccurrenceHandle {
    #[must_use]
    pub const fn new(
        revision: RevisionId,
        owner: CarrierOwner,
        occurrence: StableRowHandle,
    ) -> Self {
        Self {
            revision,
            owner,
            occurrence,
        }
    }
}

/// Physical mutation intent after raw payload ingress.
///
/// DELETE remains source-relative. UPDATE names both the exact source occurrence
/// and the immutable replacement Carrier. No operation carries a recoded row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CarrierMutation {
    Create {
        new: Arc<Carrier>,
    },
    Update {
        source: SourceOccurrenceHandle,
        old: Arc<Carrier>,
        new: Arc<Carrier>,
    },
    Delete {
        source: SourceOccurrenceHandle,
        old: Arc<Carrier>,
    },
}

impl CarrierMutation {
    #[must_use]
    pub fn replacement(&self) -> Option<&Arc<Carrier>> {
        match self {
            Self::Create { new } | Self::Update { new, .. } => Some(new),
            Self::Delete { .. } => None,
        }
    }

    #[must_use]
    pub const fn source(&self) -> Option<SourceOccurrenceHandle> {
        match self {
            Self::Create { .. } => None,
            Self::Update { source, .. } | Self::Delete { source, .. } => Some(*source),
        }
    }

    #[must_use]
    pub fn previous(&self) -> Option<&Arc<Carrier>> {
        match self {
            Self::Create { .. } => None,
            Self::Update { old, .. } | Self::Delete { old, .. } => Some(old),
        }
    }

    #[must_use]
    pub fn owner(&self) -> CarrierOwner {
        match self {
            Self::Create { new } => new.owner(),
            Self::Update { source, .. } | Self::Delete { source, .. } => source.owner,
        }
    }
}

/// Immediate predecessor in the admitted source B1 order, before any edit
/// of this edge. The marker survives a cold collapse to monotone live order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarrierDeleteOrder1110 {
    pub source: SourceOccurrenceHandle,
    pub predecessor: Option<StableRowHandle>,
    pub explicit: bool,
}

/// One certified Revision transition expressed in the single Carrier domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierCommitEffect {
    source_revision: RevisionId,
    target_revision: RevisionId,
    mutations: Arc<[CarrierMutation]>,
    delete_order: Option<Arc<Vec<CarrierDeleteOrder1110, cfmd_allocator::MetadataAllocation>>>,
}

impl CarrierCommitEffect {
    #[must_use]
    pub fn new(
        source_revision: RevisionId,
        target_revision: RevisionId,
        mutations: impl Into<Arc<[CarrierMutation]>>,
    ) -> Self {
        Self {
            source_revision,
            target_revision,
            mutations: mutations.into(),
            delete_order: None,
        }
    }

    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }

    #[must_use]
    pub const fn target_revision(&self) -> RevisionId {
        self.target_revision
    }

    #[must_use]
    pub fn mutations(&self) -> &[CarrierMutation] {
        &self.mutations
    }

    /// The durable publisher enriches the submitted intent with source-issued order.
    pub fn matches_submitted_intent1110(&self, submitted: &Self) -> bool {
        self.source_revision == submitted.source_revision
            && self.target_revision == submitted.target_revision
            && self.mutations == submitted.mutations
            && (submitted.delete_order1110().is_empty()
                || self.delete_order1110() == submitted.delete_order1110())
    }

    pub fn delete_order1110(&self) -> &[CarrierDeleteOrder1110] {
        self.delete_order
            .as_ref()
            .map_or(&[], |entries| entries.as_slice())
    }

    pub fn delete_order_for1110(
        &self,
        source: SourceOccurrenceHandle,
    ) -> Option<&CarrierDeleteOrder1110> {
        let entries = self.delete_order1110();
        entries
            .binary_search_by_key(&source, |proof| proof.source)
            .ok()
            .map(|i| &entries[i])
    }

    /// Shape admission only. The source B1 issuer verifies the actual predecessor.
    pub fn with_delete_order1110(
        mut self,
        mut order: Vec<CarrierDeleteOrder1110, cfmd_allocator::MetadataAllocation>,
    ) -> Option<Self> {
        if order.is_empty() {
            self.delete_order = None;
            return Some(self);
        }
        order.sort_unstable_by_key(|proof| proof.source);
        if order
            .windows(2)
            .any(|pair| pair[0].source == pair[1].source)
            || order.iter().any(|proof| {
                proof.source.revision != self.source_revision
                    || !matches!(proof.source.owner, CarrierOwner::Relation(_))
                    || proof.predecessor == Some(proof.source.occurrence)
            })
        {
            return None;
        }
        let matched = self.mutations.iter().filter(|mutation| matches!(mutation,
            CarrierMutation::Delete { source, .. } if order.binary_search_by_key(source, |proof| proof.source).is_ok())).count();
        if matched != order.len() {
            return None;
        }
        self.delete_order = Some(Arc::new(order));
        Some(self)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.mutations.is_empty()
    }
}

/// Non-publishing inverse requirements for one exact, source-issued Carrier edge.
/// Restoring old bytes does not restore an old occurrence identity: the
/// successor builder must issue fresh source-bound B1 handles before commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CarrierInverseRequirement640 {
    Retire {
        current: Arc<Carrier>,
    },
    Reinstate {
        previous: Arc<Carrier>,
    },
    Replace {
        current: Arc<Carrier>,
        previous: Arc<Carrier>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarrierInverseError640 {
    InvalidRevisionEdge,
    InvalidPreviousIdentity,
    InvalidReplacementIdentity,
    DuplicateOccurrence,
    UnboundOwner,
}

impl CarrierCommitEffect {
    /// Certify the local reversal obligations without issuing a false undo.
    /// This validates the source/target occurrence framing and uses shared
    /// immutable Carrier payloads, never recoded rows or reconstructed Revision.
    /// It does not certify the live head or grant write authority.
    pub fn inverse_requirements640(
        &self,
    ) -> Result<Vec<CarrierInverseRequirement640>, CarrierInverseError640> {
        if self.source_revision >= self.target_revision {
            return Err(CarrierInverseError640::InvalidRevisionEdge);
        }
        let mut consumed = BTreeSet::new();
        let mut produced = BTreeSet::new();
        let mut requirements = Vec::with_capacity(self.mutations.len());
        for mutation in self.mutations.iter().rev() {
            if matches!(mutation.owner(), CarrierOwner::MigrationUnboundRelation) {
                return Err(CarrierInverseError640::UnboundOwner);
            }
            if let Some(source) = mutation.source() {
                let old = mutation
                    .previous()
                    .ok_or(CarrierInverseError640::InvalidPreviousIdentity)?;
                if source.revision != self.source_revision
                    || source.owner != old.owner()
                    || source.occurrence != old.occurrence()
                    || old.source_revision() > self.source_revision
                {
                    return Err(CarrierInverseError640::InvalidPreviousIdentity);
                }
                if !consumed.insert((source.owner, source.occurrence)) {
                    return Err(CarrierInverseError640::DuplicateOccurrence);
                }
            }
            if let Some(new) = mutation.replacement() {
                if new.source_revision() != self.target_revision || new.owner() != mutation.owner()
                {
                    return Err(CarrierInverseError640::InvalidReplacementIdentity);
                }
                if !produced.insert((new.owner(), new.occurrence())) {
                    return Err(CarrierInverseError640::DuplicateOccurrence);
                }
            }
            requirements.push(match mutation {
                CarrierMutation::Create { new } => CarrierInverseRequirement640::Retire {
                    current: Arc::clone(new),
                },
                CarrierMutation::Delete { old, .. } => CarrierInverseRequirement640::Reinstate {
                    previous: Arc::clone(old),
                },
                CarrierMutation::Update { old, new, .. } => CarrierInverseRequirement640::Replace {
                    current: Arc::clone(new),
                    previous: Arc::clone(old),
                },
            });
        }
        Ok(requirements)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel_model::Value;
    use kernel_types::EntityId;

    #[test]
    fn cont640_inverse_requirements_preserve_occurrence_and_payload_without_reencoding() {
        let relation = kernel_types::SemanticId::new(640);
        let old_handle = StableRowHandle {
            slot: 8,
            generation: 1,
        };
        let new_handle = StableRowHandle {
            slot: 9,
            generation: 1,
        };
        let old = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(17)]),
            RevisionId::new(4),
            old_handle,
            Arc::from([]),
        ));
        let new = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(25)]),
            RevisionId::new(8),
            new_handle,
            Arc::from([]),
        ));
        let effect = CarrierCommitEffect::new(
            RevisionId::new(7),
            RevisionId::new(8),
            vec![CarrierMutation::Update {
                source: SourceOccurrenceHandle::new(RevisionId::new(7), old.owner(), old_handle),
                old: Arc::clone(&old),
                new: Arc::clone(&new),
            }],
        );
        let steps = effect.inverse_requirements640().unwrap();
        let [CarrierInverseRequirement640::Replace { current, previous }] = steps.as_slice() else {
            panic!("an update requires one exact inverse replacement")
        };
        assert!(Arc::ptr_eq(current, &new));
        assert!(Arc::ptr_eq(previous, &old));
        assert_eq!(previous.source_revision(), RevisionId::new(4));
        assert_eq!(current.source_revision(), RevisionId::new(8));
    }

    #[test]
    fn cont640_inverse_obligations_reject_forged_and_overlapping_occurrences() {
        let owner = CarrierOwner::Entity(EntityId::new(641));
        let old = Arc::new(Carrier::new(
            Arc::<[u8]>::from(&b"old"[..]),
            EntityId::new(641),
            RevisionId::new(2),
            StableRowHandle {
                slot: 1,
                generation: 0,
            },
            Arc::from([]),
        ));
        let new = Arc::new(Carrier::new(
            Arc::<[u8]>::from(&b"new"[..]),
            EntityId::new(641),
            RevisionId::new(8),
            StableRowHandle {
                slot: 2,
                generation: 0,
            },
            Arc::from([]),
        ));
        let src = SourceOccurrenceHandle::new(RevisionId::new(7), owner, old.occurrence());
        let valid = CarrierMutation::Update {
            source: src,
            old: Arc::clone(&old),
            new: Arc::clone(&new),
        };
        let effect = CarrierCommitEffect::new(
            RevisionId::new(7),
            RevisionId::new(8),
            vec![valid.clone(), valid],
        );
        assert_eq!(
            effect.inverse_requirements640(),
            Err(CarrierInverseError640::DuplicateOccurrence)
        );
        let forged_source = CarrierCommitEffect::new(
            RevisionId::new(7),
            RevisionId::new(8),
            vec![CarrierMutation::Delete {
                source: SourceOccurrenceHandle::new(RevisionId::new(6), owner, old.occurrence()),
                old: Arc::clone(&old),
            }],
        );
        assert_eq!(
            forged_source.inverse_requirements640(),
            Err(CarrierInverseError640::InvalidPreviousIdentity)
        );
        let forged_target = CarrierCommitEffect::new(
            RevisionId::new(7),
            RevisionId::new(8),
            vec![CarrierMutation::Create {
                new: Arc::clone(&old),
            }],
        );
        assert_eq!(
            forged_target.inverse_requirements640(),
            Err(CarrierInverseError640::InvalidReplacementIdentity)
        );
        let negative_edge = CarrierCommitEffect::new(
            RevisionId::new(8),
            RevisionId::new(7),
            vec![CarrierMutation::Create { new }],
        );
        assert_eq!(
            negative_edge.inverse_requirements640(),
            Err(CarrierInverseError640::InvalidRevisionEdge)
        );
    }

    #[test]
    fn typed_relation_row_is_single_payload_not_a_second_frame() {
        let carrier = Carrier::new_relation_row(
            Arc::new(vec![Value::I64(7), Value::Text("x".into())]),
            EntityId::new(1),
            RevisionId::new(2),
            StableRowHandle {
                slot: 3,
                generation: 0,
            },
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        );
        assert_eq!(
            carrier.relation_row(),
            Some(&vec![Value::I64(7), Value::Text("x".into())])
        );
        assert!(carrier.relation_row_arc().is_some());
    }

    #[test]
    fn update_keeps_source_relative_authority_and_single_replacement_payload() {
        let source = RevisionId::new(7);
        let entity = EntityId::new(9);
        let replacement = Arc::new(Carrier::new(
            Arc::<[u8]>::from(&b"payload"[..]),
            entity,
            source,
            StableRowHandle {
                slot: 11,
                generation: 0,
            },
            Arc::<[CarrierSemanticCoordinate]>::from([]),
        ));
        let handle = SourceOccurrenceHandle::new(
            source,
            CarrierOwner::Entity(entity),
            StableRowHandle {
                slot: 3,
                generation: 0,
            },
        );
        let effect = CarrierCommitEffect::new(
            source,
            RevisionId::new(8),
            Arc::<[CarrierMutation]>::from(vec![CarrierMutation::Update {
                source: handle,
                old: Arc::clone(&replacement),
                new: Arc::clone(&replacement),
            }]),
        );
        let [
            CarrierMutation::Update {
                source: actual,
                new,
                ..
            },
        ] = effect.mutations()
        else {
            panic!("expected one update");
        };
        assert_eq!(*actual, handle);
        assert!(Arc::ptr_eq(new, &replacement));
        assert_eq!(new.frame(), b"payload");
    }
}
