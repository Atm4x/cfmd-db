use std::{collections::BTreeMap, sync::Arc};

use kernel_types::{RevisionId, SemanticId, StableRowHandle};

use super::{CheckpointAuthority, DurableRevisionStore, SourceIssuedCheckpointRows};
use crate::runtime::DurabilityError;

fn reject(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

impl DurableRevisionStore {
    /// Bind the genesis Physical/B1 checkpoint of a volatile store without
    /// opening a directory generation. The caller must retire the identical
    /// full genesis under the existing source-issued checkpoint verifier.
    pub fn bind_volatile_physical_genesis548(
        &mut self,
        image: &crate::DurablePhysicalCheckpointImage,
    ) -> Result<(), DurabilityError> {
        if !self.backend.is_volatile() || self.poisoned || self.streaming_checkpoint.is_some() {
            return Err(reject(
                "physical volatile genesis requires a healthy volatile owner",
            ));
        }
        image.validate().map_err(reject)?;
        let genesis = self.checkpoint.full()?;
        if genesis.id() != self.durable_head
            || image.revision != genesis.id()
            || image.schema_revision != genesis.semantic_context().schema.revision
            || self.physical_checkpoint.is_some()
        {
            return Err(reject("volatile Physical/B1 genesis identity mismatch"));
        }
        self.physical_checkpoint = Some(image.clone());
        Ok(())
    }
}

impl DurableRevisionStore {
    /// Retire the retained checkpoint payload against the physical root of
    /// *its own* epoch. If the durable head has advanced, the canonical causal
    /// ledger must prove a complete primary transition chain from the
    /// checkpoint to that head. Neither equal row values nor the current head
    /// can substitute for checkpoint-epoch identity.
    pub fn retire_checkpoint_rows_from_source(
        &mut self,
        source: Arc<dyn SourceIssuedCheckpointRows>,
    ) -> Result<(), DurabilityError> {
        if self.poisoned || self.streaming_checkpoint.is_some() {
            return Err(reject(
                "cannot retire checkpoint during uncertain/streaming durability",
            ));
        }
        let checkpoint_id = self.checkpoint.id();
        if checkpoint_id > self.durable_head {
            return Err(reject("checkpoint epoch exceeds durable head"));
        }
        if checkpoint_id != self.durable_head {
            if !self.has_complete_primary_lineage(checkpoint_id, self.durable_head)? {
                return Err(reject(
                    "checkpoint epoch has no complete durable causal lineage",
                ));
            }
        }
        self.retire_checkpoint_rows_at_verified_epoch(source)
    }

    fn retire_checkpoint_rows_at_verified_epoch(
        &mut self,
        source: Arc<dyn SourceIssuedCheckpointRows>,
    ) -> Result<(), DurabilityError> {
        if self.poisoned || self.streaming_checkpoint.is_some() {
            return Err(reject(
                "cannot retire checkpoint during uncertain/streaming durability",
            ));
        }
        let checkpoint = self.checkpoint.full()?;
        if source.source_revision() != checkpoint.id()
            || source.semantic_context() != checkpoint.semantic_context()
        {
            return Err(reject(
                "source-issued physical root is not the exact checkpoint epoch",
            ));
        }
        for definition in checkpoint.semantic_context().schema.relations() {
            let relation: SemanticId = definition.id;
            let rows = checkpoint.state().model.relations.get_shared(&relation);
            let mut expected = rows.into_iter().flat_map(|rows| rows.iter());
            let mut rank = 0usize;
            source.visit_occurrences(relation, &mut |handle, row| {
                let observed = expected
                    .next()
                    .ok_or_else(|| reject("physical checkpoint contains extra occurrences"))?;
                if observed.as_slice() != row {
                    return Err(reject(
                        "physical checkpoint row values disagree with semantic source",
                    ));
                }
                if let Some(carriers) = rows.filter(|rows| rows.is_carrier_owned()) {
                    let carrier = carriers
                        .carrier_at(rank)
                        .ok_or_else(|| reject("missing checkpoint Carrier occurrence"))?;
                    if carrier.occurrence() != handle
                        || carrier.source_revision() > checkpoint.id()
                        || carrier.owner() != kernel_model::CarrierOwner::Relation(relation)
                    {
                        return Err(reject(
                            "physical checkpoint occurrence handle, birth or owner differs from Carrier source",
                        ));
                    }
                } else if handle
                    != (StableRowHandle {
                        slot: rank,
                        generation: 0,
                    })
                {
                    return Err(reject(
                        "unbound legacy checkpoint has noncanonical occurrence identity",
                    ));
                }
                rank = rank
                    .checked_add(1)
                    .ok_or_else(|| reject("checkpoint occurrence count overflow"))?;
                Ok(())
            })?;
            if expected.next().is_some()
                || rank != rows.map_or(0, kernel_model::SharedRelationRows::len)
            {
                return Err(reject(
                    "physical checkpoint is missing semantic occurrences",
                ));
            }
        }
        // Borrow only Γ/M and non-relation state: cloning the entire Revision
        // here would create a transient duplicate catalog of every row.
        let candidate = checkpoint.clone_rowless_candidate_without_rows();
        let old = std::mem::replace(
            &mut self.checkpoint,
            CheckpointAuthority::Rowless {
                semantic: candidate,
                physical: source,
            },
        );
        drop(old);
        Ok(())
    }

    /// Certify the birth epochs of a source-certified *current head* carrier
    /// cursor before consuming a writable full runtime. The persisted checkpoint
    /// is the causal boundary: a surviving older handle must occur in that
    /// checkpoint, while a later birth must be on the unique durable primary
    /// path. This does not read or retain any duplicate row values.
    pub fn certify_live_carrier_origins384(
        &self,
        origins: &BTreeMap<SemanticId, Vec<crate::checkpoint::SourceNativeOccurrence>>,
        later_rows: &BTreeMap<(SemanticId, StableRowHandle), Arc<Vec<kernel_model::Value>>>,
    ) -> Result<(), DurabilityError> {
        if self.poisoned || self.streaming_checkpoint.is_some() {
            return Err(reject(
                "uncertain durability cannot certify live Carrier origins",
            ));
        }
        let checkpoint = self.checkpoint.full()?;
        let base = checkpoint.id();
        if base > self.durable_head
            || !self.has_complete_primary_lineage(base, self.durable_head)?
        {
            return Err(reject(
                "live Carrier provenance lacks checkpoint-to-head causal lineage",
            ));
        }
        // Only handles born *after* the checkpoint require a WAL birth proof.
        // One tree lookup per birth revision, one scan per committed Carrier
        // effect; never a second O(N) lookup catalog or N-by-WAL search.
        let mut later = BTreeMap::<
            RevisionId,
            BTreeMap<(SemanticId, StableRowHandle), &crate::checkpoint::SourceNativeOccurrence>,
        >::new();
        for (&relation, occurrences) in origins {
            for occurrence in occurrences {
                let handle = occurrence.handle;
                let birth = occurrence.source_revision;
                if birth > self.durable_head {
                    return Err(reject("live Carrier birth exceeds durable head"));
                }
                if birth <= base {
                    let base_rows = checkpoint
                        .state()
                        .model
                        .relations
                        .get_shared(&relation)
                        .ok_or_else(|| reject("older live Carrier is missing from checkpoint"))?;
                    if base_rows.is_carrier_owned() {
                        let rank = base_rows.carrier_rank_in_order(handle).ok_or_else(|| {
                            reject("older live Carrier handle absent from checkpoint")
                        })?;
                        let original = base_rows
                            .carrier_at(rank)
                            .ok_or_else(|| reject("checkpoint Carrier occurrence is missing"))?;
                        if original.source_revision() != birth
                            || original.semantic_coordinates() != occurrence.coordinates.as_ref()
                        {
                            return Err(reject(
                                "live Carrier origin differs from checkpoint provenance",
                            ));
                        }
                    } else if birth != base
                        || handle.generation != 0
                        || handle.slot >= base_rows.len()
                        || !occurrence.coordinates.is_empty()
                    {
                        return Err(reject(
                            "legacy checkpoint cannot certify foreign Carrier origin",
                        ));
                    }
                } else if later
                    .entry(birth)
                    .or_default()
                    .insert((relation, handle), occurrence)
                    .is_some()
                {
                    return Err(reject("duplicate live Carrier source handle"));
                }
            }
        }
        for (birth, mut pending) in later {
            if !self.has_complete_primary_lineage(birth, self.durable_head)? {
                return Err(reject(
                    "live Carrier birth is not on durable causal lineage",
                ));
            }
            let frontier = self
                .revision_effect_frontiers
                .get(&birth)
                .ok_or_else(|| reject("live Carrier birth lacks a durable effect frontier"))?;
            if frontier.len() != 1 {
                return Err(reject("live Carrier birth has ambiguous durable frontier"));
            }
            let effect_id = *frontier.first().expect("singleton checked");
            let record = self
                .revision_effects
                .get(&effect_id)
                .ok_or_else(|| reject("live Carrier birth references missing durable effect"))?;
            // CONT523: one Carrier-origin law applies to both relation-only
            // and mixed (object/lifecycle) durable effects. A MixedRevision
            // supplies exactly the same source-issued relation Carrier
            // mutations; its nonrelation side is not a substitute for a
            // missing Carrier proof. Never infer births from equal row values.
            let effect = match &record.change {
                crate::domain::DurableRevisionChange::RelationData {
                    carrier_effect: Some(effect),
                    ..
                } => effect,
                crate::domain::DurableRevisionChange::MixedRevision {
                    carrier_effect: Some(effect),
                    model_delta,
                    model_complement,
                    ..
                } if model_delta.is_empty() || model_complement.is_some() => effect,
                _ => {
                    return Err(reject(
                        "live Carrier birth lacks certified Carrier authority",
                    ));
                }
            };
            if record.target_revision != birth || effect.target_revision() != birth {
                return Err(reject(
                    "live Carrier birth has inconsistent durable revision",
                ));
            }
            for mutation in effect.mutations() {
                let Some(new) = mutation.replacement() else {
                    continue;
                };
                let kernel_model::CarrierOwner::Relation(relation) = new.owner() else {
                    continue;
                };
                if let Some(requested) = pending.remove(&(relation, new.occurrence())) {
                    if new.source_revision() != birth
                        || new.semantic_coordinates() != requested.coordinates.as_ref()
                        || later_rows
                            .get(&(relation, new.occurrence()))
                            .is_none_or(|row| new.relation_row() != Some(row.as_ref()))
                    {
                        return Err(reject(
                            "live Carrier birth differs from committed WAL payload",
                        ));
                    }
                }
            }
            if !pending.is_empty() {
                return Err(reject(
                    "live Carrier birth handle not present in durable Carrier effect",
                ));
            }
        }
        Ok(())
    }

    /// True only after the full checkpoint row payload has actually been
    /// destroyed. This is not a certificate of native disk replay support.
    #[must_use]
    pub fn has_rowless_checkpoint_authority(&self) -> bool {
        matches!(&self.checkpoint, CheckpointAuthority::Rowless { .. })
    }

    pub fn rowless_checkpoint_source_revision(&self) -> Option<RevisionId> {
        match &self.checkpoint {
            CheckpointAuthority::Rowless { physical, .. } => Some(physical.source_revision()),
            CheckpointAuthority::Full(_) => None,
        }
    }
}
