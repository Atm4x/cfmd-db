use std::collections::BTreeSet;

use kernel_change::RevisionEffectId;
use kernel_types::{ClientTransactionId, RevisionId};

use super::{
    historical::SemanticChangeEvent,
    transaction::{
        DurableEffectKind, DurableRevisionChange, DurableTransactionIntent, IdempotencyEpoch,
    },
};

/// Exact original atomic publication identity. WAL generation and LSN are
/// deliberately excluded: normalized retained suffixes may reframe members.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurableAtomicGroup1213 {
    pub first_transaction: ClientTransactionId,
    pub formation: RevisionId,
    pub final_target: RevisionId,
    pub members: u16,
    pub ordinal: u16,
}

impl DurableAtomicGroup1213 {
    pub(crate) fn validate(
        self,
        tx: ClientTransactionId,
        source: RevisionId,
        target: RevisionId,
    ) -> Result<(), &'static str> {
        if self.members == 0
            || self.members > 256
            || self.ordinal >= self.members
            || self.formation >= self.final_target
            || source >= target
            || (self.ordinal == 0 && (source != self.formation || tx != self.first_transaction))
            || (self.ordinal != 0 && (source <= self.formation || tx == self.first_transaction))
            || (self.ordinal + 1 == self.members && target != self.final_target)
            || (self.ordinal + 1 < self.members && target >= self.final_target)
        {
            return Err("invalid original atomic group member identity");
        }
        Ok(())
    }
}

/// Durable causal identity for one exact committed transition.
///
/// Event identity is deliberately independent from the client retry id: raw
/// transaction ids may be reused in a later idempotency epoch.  The canonical
/// intent is retained by the causal record itself so retry-payload GC cannot
/// tear a Γ-REIC ideal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRevisionEffectRecord {
    pub atomic_group1213: Option<DurableAtomicGroup1213>,
    pub id: RevisionEffectId,
    pub prerequisites: BTreeSet<RevisionEffectId>,
    pub transaction_epoch: IdempotencyEpoch,
    pub transaction_id: ClientTransactionId,
    pub intent: DurableTransactionIntent,
    /// Exact realized publication/recovery authority. Client intent never substitutes for this.
    pub change: DurableRevisionChange,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurableEffectCoordinationClass {
    /// No durable confluence/coherence certificate is attached to this effect.
    /// It must therefore be ordered, explicitly resolved, or coordinated; it
    /// is never eligible for automatic REIC union merely because its payload
    /// happens to be a Rewrite.
    OpaqueNonConfluent,
}

impl DurableRevisionEffectRecord {
    #[must_use]
    pub const fn kind(&self) -> DurableEffectKind {
        self.intent.effect_kind()
    }

    #[must_use]
    pub const fn coordination_class(&self) -> DurableEffectCoordinationClass {
        DurableEffectCoordinationClass::OpaqueNonConfluent
    }

    /// Projects a committed schema migration into semantic history without
    /// creating another history authority. Non-migration causal effects return
    /// `None`.
    #[must_use]
    pub fn semantic_change_event(&self) -> Option<SemanticChangeEvent> {
        let DurableTransactionIntent::SchemaMigration {
            source_revision,
            target_revision,
            migration_complement,
            ..
        } = &self.intent
        else {
            return None;
        };
        debug_assert_eq!(*source_revision, self.source_revision);
        debug_assert_eq!(*target_revision, self.target_revision);
        Some(SemanticChangeEvent {
            effect_id: self.id,
            transaction_epoch: self.transaction_epoch,
            transaction_id: self.transaction_id,
            source_revision: self.source_revision,
            target_revision: self.target_revision,
            source_schema: migration_complement.source_schema,
            target_schema: migration_complement.target_schema,
            lens_spec: migration_complement.lens_spec,
            semantic_pins: migration_complement.semantic_pins,
            encoding_version: migration_complement.encoding_version,
            historical_authority: migration_complement.historical_boundary_authority(),
        })
    }

    /// Exact serialized causal payload size, without allocating a byte buffer.
    pub fn canonical_wire_len1090(&self) -> Result<u64, crate::CodecError> {
        let mut sink = crate::binary_codec::CountingBinarySink::default();
        crate::native_causal_codec::encode_effect(&mut sink, self)?;
        sink.len()
    }

    /// Compare the exact canonical projection without cloning the realized
    /// Carrier or the migration program. Shared by replay and publication.
    pub(crate) fn matches_prepare_projection1091(
        &self,
        descriptor: &crate::descriptor::DurableRevisionDescriptor,
    ) -> bool {
        self.id
            == descriptor
                .revision_effect_id
                .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw()))
            && self.transaction_id == descriptor.transaction_id
            && self.transaction_epoch == descriptor.idempotency_epoch
            && self.atomic_group1213 == descriptor.atomic_group1213
            && self.source_revision == descriptor.source_revision
            && self.target_revision == descriptor.target_revision
            && self.intent == descriptor.intent
            && descriptor
                .change
                .matches_causal_projection1069(&self.change)
    }

    /// Exact returning-occurrence and reinstatement proof shared by native issuance and causal replay.
    pub fn certify_historical_finite1217<'a>(
        semantic: kernel_types::SemanticRevision,
        requirements: Vec<kernel_semantics::CarrierInverseRequirement640>,
        intervening: impl Iterator<Item = &'a Self>,
    ) -> Option<Vec<kernel_semantics::CarrierInverseRequirement640>> {
        use kernel_semantics::{CarrierInverseRequirement640 as Requirement, CarrierMutation};
        let _phase = cfmd_allocator::AllocationPhase::start("historical1217_finite_certify");
        let mut returning = std::collections::BTreeMap::new();
        let mut reinstated = std::collections::BTreeSet::new();
        let mut retired_preimages = Vec::new();
        for step in &requirements {
            match step {
                Requirement::Retire { current } | Requirement::Replace { current, .. } => {
                    returning.insert(
                        (current.owner(), current.occurrence()),
                        (
                            std::sync::Arc::clone(current),
                            std::sync::Arc::clone(current),
                        ),
                    );
                }
                Requirement::Reinstate { previous } => {
                    if !reinstated.insert((previous.owner(), previous.occurrence())) {
                        return None;
                    }
                    retired_preimages.push((previous.owner(), previous.relation_row()?.clone()));
                }
            }
        }
        for record in intervening {
            if record.validate_identity().is_err() {
                return None;
            }
            let (world, other) = match &record.change {
                crate::DurableRevisionChange::RelationData {
                    semantic_revision,
                    carrier_effect: Some(effect),
                    ..
                } => (*semantic_revision, Some(effect)),
                crate::DurableRevisionChange::MixedRevision {
                    semantic_revision,
                    carrier_effect,
                    relation_mutations,
                    model_delta,
                    model_complement,
                    ..
                } if (carrier_effect.is_some() || relation_mutations.is_empty())
                    && (model_delta.is_empty() || model_complement.is_some()) =>
                {
                    (*semantic_revision, carrier_effect.as_ref())
                }
                _ => return None,
            };
            if world != semantic {
                return None;
            }
            // A model-only transition does not change relation occurrences. Mixed
            // transitions must carry exact B1 effects, and the final issuer checks
            // all current model/relationship invariants before publication.
            let Some(other) = other else {
                continue;
            };
            if other.source_revision() != record.source_revision
                || other.target_revision() != record.target_revision
            {
                return None;
            }
            for mutation in other.mutations() {
                let introduced = match mutation {
                    CarrierMutation::Create { new } | CarrierMutation::Update { new, .. } => {
                        Some(new)
                    }
                    CarrierMutation::Delete { .. } => None,
                };
                if introduced.is_some_and(|new| {
                    retired_preimages.iter().any(|(owner, row)| {
                        *owner == new.owner() && new.relation_row() == Some(row)
                    })
                }) && record.intent.client_guard_digest()
                    != Some(crate::native_finite_ordinary_guard851(
                        record.source_revision,
                        record.target_revision,
                    ))
                {
                    // Only a first-party ordinary edit is known to be independent.
                    // Old untagged changes and any inverse-of marker remain ambiguous.
                    return None;
                }
                let identity = match mutation {
                    CarrierMutation::Create { new } => (new.owner(), new.occurrence()),
                    CarrierMutation::Update { source, .. }
                    | CarrierMutation::Delete { source, .. } => (source.owner, source.occurrence),
                };
                if reinstated.contains(&identity) {
                    return None;
                }
                let Some((_, expected)) = returning.get_mut(&identity) else {
                    continue;
                };
                let CarrierMutation::Update { source, old, new } = mutation else {
                    return None;
                };
                if source.revision != record.source_revision
                    || source.owner != identity.0
                    || source.occurrence != identity.1
                    || old.owner() != identity.0
                    || old.occurrence() != identity.1
                    || new.owner() != identity.0
                    || new.occurrence() != identity.1
                    || new.source_revision() != record.target_revision
                    || old.source_revision() > record.source_revision
                    || old.relation_row() != expected.relation_row()
                    || old.semantic_coordinates() != expected.semantic_coordinates()
                {
                    return None;
                }
                *expected = std::sync::Arc::clone(new);
            }
        }
        if returning.values().any(|(original, current)| {
            original.relation_row() != current.relation_row()
                || original.semantic_coordinates() != current.semantic_coordinates()
        }) {
            return None;
        }
        Some(requirements)
    }

    pub fn matches_historical_finite1217(
        requirements: &[kernel_semantics::CarrierInverseRequirement640],
        reverse_carrier: &kernel_semantics::CarrierCommitEffect,
        inverse_source: RevisionId,
        inverse_target: RevisionId,
    ) -> bool {
        use kernel_semantics::{CarrierInverseRequirement640 as Requirement, CarrierMutation};
        if reverse_carrier.source_revision() != inverse_source
            || reverse_carrier.target_revision() != inverse_target
            || reverse_carrier.mutations().len() != requirements.len()
        {
            return false;
        }
        let mut matched = vec![false; requirements.len()];
        for mutation in reverse_carrier.mutations() {
            let matching = requirements
                .iter()
                .enumerate()
                .find(|(index, requirement)| {
                    if matched[*index] {
                        return false;
                    }
                    match (requirement, mutation) {
                        (
                            Requirement::Retire { current },
                            CarrierMutation::Delete { source, old },
                        ) => {
                            source.revision == inverse_source
                                && source.owner == current.owner()
                                && source.occurrence == current.occurrence()
                                && old.owner() == current.owner()
                                && old.occurrence() == current.occurrence()
                                && old.relation_row() == current.relation_row()
                                && old.semantic_coordinates() == current.semantic_coordinates()
                        }
                        (Requirement::Reinstate { previous }, CarrierMutation::Create { new }) => {
                            new.owner() == previous.owner()
                                && new.relation_row() == previous.relation_row()
                                && new.semantic_coordinates() == previous.semantic_coordinates()
                                && new.source_revision() == inverse_target
                                && new.occurrence() != previous.occurrence()
                                && new.occurrence().slot > previous.occurrence().slot
                        }
                        (
                            Requirement::Replace { current, previous },
                            CarrierMutation::Update { source, old, new },
                        ) => {
                            source.revision == inverse_source
                                && source.owner == current.owner()
                                && source.occurrence == current.occurrence()
                                && old.owner() == current.owner()
                                && old.occurrence() == current.occurrence()
                                && old.relation_row() == current.relation_row()
                                && old.semantic_coordinates() == current.semantic_coordinates()
                                && new.owner() == previous.owner()
                                && new.occurrence() == previous.occurrence()
                                && new.relation_row() == previous.relation_row()
                                && new.semantic_coordinates() == previous.semantic_coordinates()
                                && new.source_revision() == inverse_target
                        }
                        _ => false,
                    }
                });
            let Some((index, _)) = matching else {
                return false;
            };
            matched[index] = true;
        }
        matched.into_iter().all(|value| value)
    }

    /// One verified immediate migration cut with unchanged physical relations.
    /// A later same-epoch suffix must be certified separately by both issuers.
    pub fn certifies_identity_epoch_inverse_origin1224(
        &self,
        migration: &Self,
        target_semantic: kernel_types::SemanticRevision,
    ) -> bool {
        let DurableRevisionChange::MixedRevision {
            semantic_revision,
            carrier_effect: Some(carrier),
            ..
        } = &self.change
        else {
            return false;
        };
        let Some((program, _)) = super::transaction::native_epoch_mixed_inverse_origin865(
            self,
            migration,
            carrier.mutations().len(),
        ) else {
            return false;
        };
        *semantic_revision != target_semantic
            && program.target().revision() == target_semantic
            && program.relation_rewrites().is_empty()
            && self.source_revision.raw().checked_add(1) == Some(self.target_revision.raw())
            && self.target_revision.raw().checked_add(1) == Some(migration.target_revision.raw())
            && carrier.source_revision() == self.source_revision
            && carrier.target_revision() == self.target_revision
    }

    pub(crate) fn validate_group_historical1217<'a>(
        &self,
        original: &Self,
        intervening: impl Iterator<Item = &'a Self>,
    ) -> bool {
        let Some((id, target)) = self
            .intent
            .client_guard_digest()
            .and_then(|g| g.group_historical1217())
        else {
            return false;
        };
        if self.atomic_group1213.is_none()
            || original.id.0 != id
            || original.target_revision != target
            || target > self.source_revision
            || original.validate_identity().is_err()
        {
            return false;
        }
        let mut cursor = target;
        let mut contiguous = true;
        let mut suffix = intervening.inspect(|record| {
            contiguous &= record.source_revision == cursor && record.target_revision > cursor;
            cursor = record.target_revision;
        });
        let accepted = match (&original.change, &self.change) {
            (
                DurableRevisionChange::RelationData {
                    semantic_revision: semantic,
                    carrier_effect: Some(forward),
                    ..
                },
                DurableRevisionChange::RelationData {
                    semantic_revision: reverse_semantic,
                    carrier_effect: Some(reverse),
                    ..
                },
            ) => {
                if semantic != reverse_semantic
                    || forward.source_revision() != original.source_revision
                    || forward.target_revision() != target
                {
                    return false;
                }
                let Ok(requirements) = forward.inverse_requirements640() else {
                    return false;
                };
                if requirements.is_empty() {
                    return false;
                }
                Self::certify_historical_finite1217(*semantic, requirements, suffix).is_some_and(
                    |requirements| {
                        Self::matches_historical_finite1217(
                            &requirements,
                            reverse,
                            self.source_revision,
                            self.target_revision,
                        )
                    },
                )
            }
            (
                DurableRevisionChange::MixedRevision {
                    semantic_revision: semantic,
                    relation_mutations,
                    carrier_effect: original_carrier,
                    model_delta: forward,
                    model_complement: Some(reverse),
                    ..
                },
                DurableRevisionChange::MixedRevision {
                    semantic_revision: reverse_semantic,
                    carrier_effect: Some(realized_carrier),
                    model_delta: realized,
                    model_complement: Some(realized_complement),
                    ..
                },
            ) => {
                if original.source_revision.raw().checked_add(1) != Some(target.raw())
                    || forward.is_empty()
                    || reverse.is_empty()
                {
                    return false;
                }
                if semantic != reverse_semantic {
                    let Some(migration) = suffix.next() else {
                        return false;
                    };
                    if !original
                        .certifies_identity_epoch_inverse_origin1224(migration, *reverse_semantic)
                    {
                        return false;
                    }
                    let Some(carrier) = original_carrier else {
                        return false;
                    };
                    let Ok(requirements) = carrier.inverse_requirements640() else {
                        return false;
                    };
                    let DurableTransactionIntent::SchemaMigration { program, .. } =
                        &migration.intent
                    else {
                        return false;
                    };
                    let Some((transported_forward, transported_reverse)) =
                        super::historical_inverse1222::replay_sparse_epoch_inverse867(
                            forward, reverse, program,
                        )
                    else {
                        return false;
                    };
                    if realized != &transported_reverse
                        || realized_complement.as_ref() != &transported_forward
                    {
                        return false;
                    }
                    let certified = super::historical_inverse1222::certify_historical_mixed1222(
                        *reverse_semantic,
                        &requirements,
                        &transported_forward,
                        &transported_reverse,
                        suffix,
                    )
                    .is_some_and(|obligations| {
                        super::historical_inverse1222::matches_historical_mixed1222(
                            &obligations,
                            realized_carrier,
                            self.source_revision,
                            self.target_revision,
                        )
                    });
                    return certified && contiguous && cursor == self.source_revision;
                }
                if realized != reverse.as_ref() || realized_complement.as_ref() != forward {
                    return false;
                }
                let requirements = match original_carrier {
                    Some(carrier)
                        if carrier.source_revision() == original.source_revision
                            && carrier.target_revision() == target =>
                    {
                        let Ok(requirements) = carrier.inverse_requirements640() else {
                            return false;
                        };
                        requirements
                    }
                    None if relation_mutations.is_empty() => Vec::new(),
                    _ => return false,
                };
                let DurableTransactionIntent::MixedRevision {
                    relation_mutations: original_intent_mutations,
                    ..
                } = &original.intent
                else {
                    return false;
                };
                if requirements.is_empty() != original_intent_mutations.is_empty() {
                    return false;
                }
                super::historical_inverse1222::certify_historical_mixed1222(
                    *semantic,
                    &requirements,
                    forward,
                    reverse,
                    suffix,
                )
                .is_some_and(|obligations| {
                    super::historical_inverse1222::matches_historical_mixed1222(
                        &obligations,
                        realized_carrier,
                        self.source_revision,
                        self.target_revision,
                    )
                })
            }
            _ => false,
        };
        accepted && contiguous && cursor == self.source_revision
    }

    /// One member grammar for issuance and independent causal import.
    pub(crate) fn supports_atomic_group1214(
        intent: &DurableTransactionIntent,
        change: &DurableRevisionChange,
    ) -> bool {
        let cascade = intent
            .client_guard_digest()
            .is_some_and(crate::ClientIntentGuardDigest::is_atomic_group_cascade1215);
        let guarded = intent
            .client_guard_digest()
            .is_some_and(crate::ClientIntentGuardDigest::is_atomic_group_guarded1219);
        let historical = intent
            .client_guard_digest()
            .and_then(|g| g.group_historical1217())
            .is_some();
        if guarded {
            let Some(identity) = crate::DurableGroupObservationIdentity1219::from_intent(intent)
            else {
                return false;
            };
            if identity.scalar() != intent.causal_observations()
                || identity.joint() != intent.causal_observation_groups()
                || identity.relational() != intent.relational_causal_observations()
            {
                return false;
            }
        } else if (intent.client_guard_digest().is_some() && !cascade && !historical)
            || !intent.causal_observations().is_empty()
            || !intent.causal_observation_groups().is_empty()
            || !intent.relational_causal_observations().is_empty()
        {
            return false;
        }
        match (intent, change) {
            (
                DurableTransactionIntent::RelationData {
                    retention805: None,
                    relation_mutations,
                    ..
                },
                DurableRevisionChange::RelationData {
                    carrier_effect: Some(_),
                    ..
                },
            ) => {
                !cascade
                    && !relation_mutations.is_empty()
                    && relation_mutations.iter().all(|m| {
                        m.object_field_writes.is_empty()
                            && (!historical
                                || m.authorization
                                    == crate::DurableRelationAuthorization::default())
                    })
            }
            (
                DurableTransactionIntent::MixedRevision {
                    model_delta,
                    relation_mutations,
                    ..
                },
                DurableRevisionChange::MixedRevision {
                    carrier_effect: Some(carrier),
                    model_delta: realized,
                    model_complement: Some(complement),
                    ..
                },
            ) => {
                if historical {
                    !model_delta.is_empty()
                        && model_delta == realized
                        && !complement.is_empty()
                        && carrier.is_empty() == relation_mutations.is_empty()
                        && relation_mutations.iter().all(|m| {
                            m.object_field_writes.is_empty()
                                && m.authorization == crate::DurableRelationAuthorization::default()
                        })
                } else if cascade {
                    !realized.is_empty()
                        && crate::DurableRelationMutation::group_cascade1215(relation_mutations)
                } else {
                    !model_delta.is_empty()
                        && model_delta == realized
                        && crate::DurableRelationMutation::group_annotations1215(
                            relation_mutations,
                            model_delta,
                        )
                }
            }
            _ => false,
        }
    }

    pub fn validate_identity(&self) -> Result<(), &'static str> {
        if self
            .intent
            .client_guard_digest()
            .is_some_and(crate::ClientIntentGuardDigest::is_atomic_group_guarded1219)
            && self.atomic_group1213.is_none()
        {
            return Err("guarded group marker outside atomic group");
        }
        if let Some((_, target)) = self
            .intent
            .client_guard_digest()
            .and_then(|g| g.group_historical1217())
        {
            if self.atomic_group1213.is_none() || target > self.source_revision {
                return Err("historical group origin outside source cut");
            }
        }
        if let Some(group) = self.atomic_group1213 {
            group.validate(
                self.transaction_id,
                self.source_revision,
                self.target_revision,
            )?;
            if !Self::supports_atomic_group1214(&self.intent, &self.change) {
                return Err("atomic group effect outside original member grammar");
            }
        }
        if self.source_revision == self.target_revision {
            return Err("revision effect does not advance revision identity");
        }
        if self.intent.target_revision() != self.target_revision {
            return Err("revision effect canonical intent targets another revision");
        }
        if self
            .intent
            .source_revision()
            .is_some_and(|source| source != self.source_revision)
        {
            return Err("revision effect canonical intent starts from another revision");
        }
        if !self.change.matches_canonical_intent(&self.intent) {
            return Err("causal effect realized transition family disagrees with canonical intent");
        }
        if self.prerequisites.contains(&self.id) {
            return Err("revision effect depends on itself");
        }
        Ok(())
    }
}
