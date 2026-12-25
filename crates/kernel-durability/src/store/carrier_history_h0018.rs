use kernel_change::RevisionEffectId;
use kernel_model::{Carrier, CarrierOwner};
use kernel_revision::Revision;
use kernel_types::{
    MaterializationId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId, StableRowHandle,
};
use sha2::{Digest, Sha256};

use super::publication_protocol::{NoStoreFault, StoreFaultHook};
use super::{
    CarrierHistoryPinsH0018, DurableGenerationReceipt, DurableRevisionStore,
    HistoricalEpochMaterial,
};
use crate::binary_codec::{BinarySink, BinarySource, push_u64, push_u128};
use crate::runtime::{CodecError, DurabilityError};

/// A source-issued durable reference to a live Carrier at a verified retention
/// boundary. The declared consumer/role is not proof of query liveness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoricalCarrierPinH0018 {
    id: [u8; 32],
    generation: u64,
    checkpoint: RevisionId,
    head: RevisionId,
    canonical_boundary1164: bool,
    boundary: RevisionId,
    predecessor: RevisionEffectId,
    schema: SchemaRevisionId,
    environment: SemanticEnvId,
    relation: SemanticId,
    handle: StableRowHandle,
    birth: RevisionId,
    carrier_digest: [u8; 32],
    consumer: MaterializationId,
    role: u64,
    query_managed1161: bool,
}

pub struct HistoricalCarrierPinRequestH0018<'a> {
    pub carrier: &'a Carrier,
    pub consumer: MaterializationId,
    pub role: u64,
}

/// A selection in an independently replayed native boundary. No caller Carrier payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeBoundaryPinRequest1156 {
    pub relation: SemanticId,
    pub handle: StableRowHandle,
    pub consumer: MaterializationId,
    pub role: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeCarrierPinEdit1156 {
    Copy {
        source: HistoricalCarrierPinH0018,
        consumer: MaterializationId,
        role: u64,
    },
    Transfer {
        source: HistoricalCarrierPinH0018,
        consumer: MaterializationId,
        role: u64,
    },
    Release(HistoricalCarrierPinH0018),
}

fn fresh_pin_id1156(pins: &CarrierHistoryPinsH0018) -> Result<[u8; 32], DurabilityError> {
    let mut id = [0; 32];
    getrandom::fill(&mut id).map_err(|_| invalid("Carrier reference entropy unavailable"))?;
    if id == [0; 32] || pins.contains_key(&id) {
        return Err(invalid("Carrier reference identity collision"));
    }
    Ok(id)
}

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}
struct CarrierDigestSink(Sha256);
impl BinarySink for CarrierDigestSink {
    fn push(&mut self, byte: u8) {
        self.0.update([byte]);
    }
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }
}
fn carrier_digest(carrier: &Carrier) -> Result<[u8; 32], DurabilityError> {
    let mut sink = CarrierDigestSink(Sha256::new());
    sink.extend_from_slice(b"CFMD-H0018-HISTORICAL-CARRIER-v1\0");
    crate::metadata::encode_carrier(&mut sink, carrier)?;
    Ok(sink.0.finalize().into())
}
impl HistoricalCarrierPinH0018 {
    pub const fn id(&self) -> [u8; 32] {
        self.id
    }
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    pub const fn boundary(&self) -> RevisionId {
        self.boundary
    }
    pub const fn relation(&self) -> SemanticId {
        self.relation
    }
    pub const fn handle(&self) -> StableRowHandle {
        self.handle
    }
    pub const fn birth(&self) -> RevisionId {
        self.birth
    }
    pub const fn consumer(&self) -> MaterializationId {
        self.consumer
    }
    pub const fn role(&self) -> u64 {
        self.role
    }
    pub const fn query_managed1161(&self) -> bool {
        self.query_managed1161
    }
    pub const fn origin_generation1164(&self) -> u64 {
        self.generation
    }
    pub const fn origin_checkpoint1164(&self) -> RevisionId {
        self.checkpoint
    }
    pub const fn origin_head1164(&self) -> RevisionId {
        self.head
    }
    pub const fn is_boundary_replacement1164(&self) -> bool {
        self.canonical_boundary1164
    }
    pub const fn retained_generation1164(&self) -> Option<u64> {
        if self.canonical_boundary1164 {
            None
        } else {
            Some(self.generation)
        }
    }
    fn valid(&self) -> bool {
        self.id != [0; 32]
            && self.generation != 0
            && self.predecessor.0 != 0
            && self.checkpoint < self.boundary
            && self.boundary < self.head
            && self.birth <= self.boundary
            && (!self.canonical_boundary1164 || self.query_managed1161)
    }
    pub(crate) fn encode(&self, out: &mut impl BinarySink) -> Result<(), CodecError> {
        if !self.valid() {
            return Err(CodecError::CollectionTooLarge);
        }
        out.extend_from_slice(&self.id);
        for n in [
            self.generation,
            self.checkpoint.raw(),
            self.head.raw(),
            self.boundary.raw(),
        ] {
            push_u64(out, n);
        }
        out.push(u8::from(self.canonical_boundary1164));
        push_u128(out, self.predecessor.0);
        push_u64(out, self.schema.raw());
        push_u64(out, self.environment.raw());
        push_u128(out, self.relation.raw());
        push_u64(
            out,
            u64::try_from(self.handle.slot).map_err(|_| CodecError::LengthOverflow)?,
        );
        push_u64(out, self.handle.generation);
        push_u64(out, self.birth.raw());
        out.extend_from_slice(&self.carrier_digest);
        push_u128(out, self.consumer.raw());
        push_u64(out, self.role);
        out.push(u8::from(self.query_managed1161));
        Ok(())
    }
    pub(crate) fn decode(cursor: &mut impl BinarySource) -> Result<Self, &'static str> {
        let result = Self {
            id: cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "Carrier pin id")?,
            generation: cursor.u64()?,
            checkpoint: RevisionId::new(cursor.u64()?),
            head: RevisionId::new(cursor.u64()?),
            boundary: RevisionId::new(cursor.u64()?),
            canonical_boundary1164: match cursor.u8()? {
                0 => false,
                1 => true,
                _ => return Err("invalid Carrier owner flag"),
            },
            predecessor: RevisionEffectId(cursor.u128()?),
            schema: SchemaRevisionId::new(cursor.u64()?),
            environment: SemanticEnvId::new(cursor.u64()?),
            relation: SemanticId::new(cursor.u128()?),
            handle: StableRowHandle {
                slot: usize::try_from(cursor.u64()?).map_err(|_| "Carrier pin slot")?,
                generation: cursor.u64()?,
            },
            birth: RevisionId::new(cursor.u64()?),
            carrier_digest: cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "Carrier pin digest")?,
            consumer: MaterializationId::new(cursor.u128()?),
            role: cursor.u64()?,
            query_managed1161: match cursor.u8()? {
                0 => false,
                1 => true,
                _ => return Err("invalid query-managed Carrier pin flag"),
            },
        };
        if !result.valid() {
            return Err("invalid historical Carrier reference");
        }
        Ok(result)
    }
    fn verify_canonical_boundary_group1164(
        pins: &[Self],
        source: &HistoricalEpochMaterial,
    ) -> Result<(), DurabilityError> {
        let reject =
            || invalid("historical Carrier reference differs from canonical boundary owner");
        let checkpoint = source.checkpoint();
        let scan = source.recovery_scan();
        if pins.is_empty()
            || pins.iter().any(|pin| {
                !pin.valid()
                    || !pin.canonical_boundary1164
                    || pin.boundary > checkpoint.id()
                    || pin.generation >= source.generation()
                    || pin.head > scan.durable_revision()
                    || pin.schema != checkpoint.semantic_revision().schema
                    || pin.environment != checkpoint.semantic_revision().environment
            })
            || scan.base_revision() != checkpoint.id()
        {
            return Err(reject());
        }
        let metadata = source.metadata();
        let proof = metadata.replay_cut_h0001.as_ref().ok_or_else(reject)?;
        proof
            .verify_metadata(metadata)
            .and_then(|_| {
                proof.verify_checkpoint(
                    checkpoint.id(),
                    checkpoint.semantic_context().revision(),
                    source.generation(),
                )
            })
            .map_err(|_| reject())?;
        if !proof.is_partial_h0016() || proof.target_revision() != checkpoint.id() {
            return Err(reject());
        }
        for pin in pins {
            // An earlier canonical reference was independently verified before
            // publishing this successor cut. Its complete record is committed
            // by the new proof and linked to the verified parent proof.
            if pin.boundary < checkpoint.id() {
                if metadata.carrier_history_pins_h0018.get(&pin.id) != Some(pin) {
                    return Err(reject());
                }
                continue;
            }
            if scan.tail_status() != &crate::runtime::TailStatus::Clean
                || !scan.unresolved_prepares().is_empty()
                || metadata
                    .revision_effect_frontiers
                    .get(&pin.boundary)
                    .is_none_or(|ids| ids.len() != 1 || !ids.contains(&pin.predecessor))
            {
                return Err(reject());
            }
            let mut original = *pin;
            original.canonical_boundary1164 = false;
            if metadata.carrier_history_pins_h0018.get(&pin.id) != Some(&original) {
                return Err(reject());
            }
            if proof.source_generation() != pin.generation
                || proof.source_revision() != pin.checkpoint
            {
                return Err(reject());
            }
            let rows = checkpoint
                .state()
                .model
                .relations
                .get_shared(&pin.relation)
                .ok_or_else(reject)?;
            let rank = rows.carrier_rank_in_order(pin.handle).ok_or_else(reject)?;
            let owner = rows.carrier_at(rank).ok_or_else(reject)?;
            if owner.owner() != CarrierOwner::Relation(pin.relation)
                || owner.occurrence() != pin.handle
                || owner.source_revision() != pin.birth
                || carrier_digest(owner)? != pin.carrier_digest
            {
                return Err(reject());
            }
        }
        Ok(())
    }
    /// Reissue the original live owner, not an equal row or later slot occupant.
    fn verify_source_group1156(
        pins: &[Self],
        source: &HistoricalEpochMaterial,
    ) -> Result<(), DurabilityError> {
        let reject =
            || invalid("historical Carrier reference differs from retained source generation");
        let first = pins.first().ok_or_else(reject)?;
        let checkpoint = source.checkpoint();
        let scan = source.recovery_scan();
        if source.generation() != first.generation
            || checkpoint.id() != first.checkpoint
            || checkpoint.semantic_revision().schema != first.schema
            || checkpoint.semantic_revision().environment != first.environment
            || scan.durable_revision() != first.head
            || scan.base_revision() != first.checkpoint
            || scan.tail_status() != &crate::runtime::TailStatus::Clean
            || !scan.unresolved_prepares().is_empty()
            || pins.iter().any(|pin| {
                !pin.valid()
                    || pin.generation != first.generation
                    || pin.checkpoint != first.checkpoint
                    || pin.head != first.head
                    || pin.schema != first.schema
                    || pin.environment != first.environment
                    || pin.boundary != first.boundary
                    || pin.predecessor != first.predecessor
            })
        {
            return Err(reject());
        }
        if pins.iter().any(Self::is_boundary_replacement1164) {
            return Err(reject());
        }
        // One selected-owner table and one source traversal for every consumer
        // of the same boundary. No duplicate Carrier payloads or full roster.
        let mut owners = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        owners.try_reserve_exact(pins.len()).map_err(|_| reject())?;
        for pin in pins {
            owners.push((
                (CarrierOwner::Relation(pin.relation), pin.handle),
                None::<&std::sync::Arc<Carrier>>,
                false,
            ));
        }
        owners.sort_unstable_by_key(|entry| entry.0);
        owners.dedup_by_key(|entry| entry.0);
        for group in owners.chunk_by_mut(|a, b| a.0.0 == b.0.0) {
            let CarrierOwner::Relation(relation) = group[0].0.0 else {
                return Err(reject());
            };
            if let Some(rows) = checkpoint.state().model.relations.get_shared(&relation) {
                if rows.is_carrier_owned() {
                    for rank in 0..rows.len() {
                        let owner = rows.carrier_at(rank).ok_or_else(reject)?;
                        let key = (owner.owner(), owner.occurrence());
                        if let Ok(index) = group.binary_search_by_key(&key, |entry| entry.0) {
                            let entry = &mut group[index];
                            if entry.2 {
                                return Err(reject());
                            }
                            entry.1 = Some(owner);
                            entry.2 = true;
                        }
                    }
                }
            }
        }
        let mut cursor = checkpoint.id();
        for entry in scan.committed() {
            let descriptor = &entry.descriptor;
            let crate::DurableRevisionChange::RelationData {
                carrier_effect: Some(effect),
                ..
            } = &descriptor.change
            else {
                return Err(reject());
            };
            if descriptor.source_revision != cursor
                || effect.source_revision() != cursor
                || effect.target_revision() != descriptor.target_revision
                || effect.inverse_requirements640().is_err()
            {
                return Err(reject());
            }
            for mutation in effect.mutations() {
                if let Some(owner) = mutation.source() {
                    let key = (owner.owner, owner.occurrence);
                    if let Ok(index) = owners.binary_search_by_key(&key, |entry| entry.0) {
                        let entry = &mut owners[index];
                        if entry
                            .1
                            .is_none_or(|owner| mutation.previous() != Some(owner))
                        {
                            return Err(reject());
                        }
                        entry.1 = None;
                    }
                }
                if let Some(owner) = mutation.replacement() {
                    let key = (owner.owner(), owner.occurrence());
                    if let Ok(index) = owners.binary_search_by_key(&key, |entry| entry.0) {
                        let entry = &mut owners[index];
                        if entry.2 || owner.source_revision() != descriptor.target_revision {
                            return Err(reject());
                        }
                        entry.2 = true;
                        entry.1 = Some(owner);
                    }
                }
            }
            cursor = descriptor.target_revision;
            if cursor == first.boundary {
                if descriptor.revision_effect_id != Some(first.predecessor) {
                    return Err(reject());
                }
                let mut commitments = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
                commitments
                    .try_reserve_exact(owners.len())
                    .map_err(|_| reject())?;
                for (_, live, _) in &owners {
                    let owner = live.ok_or_else(reject)?;
                    commitments.push((owner.source_revision(), carrier_digest(owner)?));
                }
                for pin in pins {
                    let key = (CarrierOwner::Relation(pin.relation), pin.handle);
                    let index = owners
                        .binary_search_by_key(&key, |entry| entry.0)
                        .map_err(|_| reject())?;
                    if commitments[index] != (pin.birth, pin.carrier_digest) {
                        return Err(reject());
                    }
                }
                return Ok(());
            }
            if cursor > first.boundary {
                break;
            }
        }
        Err(reject())
    }
}
impl DurableRevisionStore {
    pub fn historical_carrier_pins_h0018(
        &self,
    ) -> impl Iterator<Item = &HistoricalCarrierPinH0018> {
        self.carrier_history_pins_h0018.values()
    }
    pub(super) fn require_no_carrier_history_pins_h0018(&self) -> Result<(), DurabilityError> {
        if !self.carrier_history_pins_h0018.is_empty() {
            return Err(invalid(
                "operation requires certified transfer or release of durable Carrier references",
            ));
        }
        Ok(())
    }
    pub(super) fn certify_canonical_boundary_pins1164(
        &self,
        archive: Option<&super::portable_history::EarlySourceArchive1028>,
    ) -> Result<(), DurabilityError> {
        let mut pins = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        for pin in self
            .carrier_history_pins_h0018
            .values()
            .filter(|pin| pin.canonical_boundary1164)
        {
            pins.push(*pin);
        }
        if pins.is_empty() {
            return Ok(());
        }
        let base = if let Some(archive) = archive {
            archive.replay_origin_h0004()?;
            archive.base_material1034()?
        } else {
            self.current_persisted_material1047()?
        };
        HistoricalCarrierPinH0018::verify_canonical_boundary_group1164(&pins, &base)
    }
    pub(super) fn verify_carrier_history_pins_h0018(&mut self) -> Result<(), DurabilityError> {
        self.verify_carrier_history_pins_for_boundary1164(None)
    }
    fn verify_carrier_history_pins_for_boundary1164(
        &mut self,
        replacement: Option<(u64, RevisionId, [u8; 32])>,
    ) -> Result<(), DurabilityError> {
        let mut certified = false;
        let mut references = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        references
            .try_reserve_exact(self.carrier_history_pins_h0018.len())
            .map_err(|_| invalid("Carrier reference verification allocation failed"))?;
        self.certify_canonical_boundary_pins1164(self.early_source687.as_ref())?;
        references.extend(
            self.carrier_history_pins_h0018
                .values()
                .filter(|pin| !pin.canonical_boundary1164)
                .copied(),
        );
        references.sort_unstable_by_key(|reference| {
            (
                reference.generation,
                reference.checkpoint,
                reference.boundary,
            )
        });
        for group in references.chunk_by(|a, b| a.generation == b.generation) {
            let generation = group[0].generation;
            if generation >= self.generation {
                return Err(invalid(
                    "Carrier pin must refer to an earlier published generation",
                ));
            }
            let source = self.read_historical_generation_h0018(generation)?;
            // Read the archived chain from the pinned published generation,
            // never from the live archive or a later HEAD.
            let composed = if group
                .iter()
                .any(|pin| pin.checkpoint != source.checkpoint().id())
            {
                let archive = source.metadata().early_source687.clone().ok_or_else(|| {
                    invalid("historical Carrier reference lacks its original archived chain")
                })?;
                let archive =
                    super::portable_history::EarlySourceArchive1028::from_persisted(archive);
                archive.replay_origin_h0004()?;
                let composed = archive
                    .merge_before(generation, source.checkpoint(), source.recovery_scan())?
                    .ok_or_else(|| {
                        invalid("historical Carrier reference archive seam is discontinuous")
                    })?;
                let recovered = super::causal_ledger::recover_revision_effect_state(
                    source.metadata().causal_coverage_root,
                    source.metadata().revision_effects.clone(),
                    source.metadata().revision_effect_frontiers.clone(),
                    source.recovery_scan(),
                )?;
                let original = super::causal_ledger::recover_revision_effect_state(
                    composed.metadata().causal_coverage_root,
                    composed.metadata().revision_effects.clone(),
                    composed.metadata().revision_effect_frontiers.clone(),
                    composed.recovery_scan(),
                )?;
                if recovered != original {
                    return Err(invalid(
                        "historical Carrier archive ledger differs from published seam",
                    ));
                }
                Some(composed)
            } else {
                None
            };
            for boundary in
                group.chunk_by(|a, b| a.checkpoint == b.checkpoint && a.boundary == b.boundary)
            {
                let material = if boundary[0].checkpoint == source.checkpoint().id() {
                    &source
                } else {
                    composed.as_ref().ok_or_else(|| {
                        invalid("historical Carrier reference archive unavailable")
                    })?
                };
                HistoricalCarrierPinH0018::verify_source_group1156(boundary, material)?;
                if let Some((origin, revision, digest)) = replacement
                    && origin == generation
                    && revision == boundary[0].boundary
                {
                    let entry = material
                        .recovery_scan()
                        .committed()
                        .iter()
                        .find(|entry| {
                            entry.descriptor.target_revision == revision
                                && entry.descriptor.revision_effect_id
                                    == Some(boundary[0].predecessor)
                        })
                        .ok_or_else(|| {
                            invalid("replacement boundary lacks original physical commitment")
                        })?;
                    if entry
                        .descriptor
                        .physical_transition
                        .as_ref()
                        .and_then(|image| image.original_target_physical_digest819)
                        != Some(digest)
                    {
                        return Err(invalid(
                            "replacement boundary differs from original B1 physical commitment",
                        ));
                    }
                    certified = true;
                }
            }
        }
        if replacement.is_some() && !certified {
            return Err(invalid("replacement boundary source was not certified"));
        }
        Ok(())
    }
    /// Match original committed Carrier bytes to the independent native B1
    /// replay. Scan each selected relation once per borrowed traversal.
    pub(super) fn issue_native_boundary_pins1156(
        &self,
        original: &super::OriginalRelationBoundarySource813,
        boundary: &dyn super::SourceIssuedCheckpointLineage457,
        requests: &[(NativeBoundaryPinRequest1156, bool)],
    ) -> Result<(CarrierHistoryPinsH0018, Vec<HistoricalCarrierPinH0018>), DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h06e_native_boundary_pins1156");
        let mut next = self.carrier_history_pins_h0018.clone();
        if requests.is_empty() {
            return Ok((next, Vec::new()));
        }
        let reject = || invalid("native boundary pin lacks exact source-issued B1 Carrier");
        let material = original.material1048();
        let partition = &original.retained().dependencies.partition;
        if material.generation() != self.generation
            || boundary.source_revision() != partition.boundary_revision
            || boundary.semantic_context() != material.checkpoint().semantic_context()
        {
            return Err(reject());
        }
        let roster = original.retained().dependencies.boundary_carriers_h0015();
        let mut claims = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        claims
            .try_reserve_exact(requests.len())
            .map_err(|_| reject())?;
        for (index, (request, _)) in requests.iter().enumerate() {
            let key = (CarrierOwner::Relation(request.relation), request.handle);
            let owner = roster
                .binary_search_by_key(&key, |owner| (owner.owner(), owner.occurrence()))
                .ok()
                .map(|rank| roster[rank].as_ref())
                .ok_or_else(reject)?;
            claims.push((request.relation, request.handle, index, owner));
        }
        claims.sort_unstable_by_key(|claim| (claim.0, claim.1, claim.2));
        for group in claims.chunk_by(|a, b| a.0 == b.0) {
            let mut rows = 0usize;
            boundary.visit_occurrences(group[0].0, &mut |handle, row| {
                let lo = group.partition_point(|claim| claim.1 < handle);
                let hi = group.partition_point(|claim| claim.1 <= handle);
                for claim in &group[lo..hi] {
                    if claim.3.relation_row().map(|r| r.as_slice()) != Some(row) {
                        return Err(reject());
                    }
                    rows += 1;
                }
                Ok(())
            })?;
            let mut lineage = 0usize;
            boundary.visit_carrier_lineage457(group[0].0, &mut |handle, birth, coordinates| {
                let lo = group.partition_point(|claim| claim.1 < handle);
                let hi = group.partition_point(|claim| claim.1 <= handle);
                for claim in &group[lo..hi] {
                    if claim.3.source_revision() != birth
                        || claim.3.semantic_coordinates() != coordinates
                    {
                        return Err(reject());
                    }
                    lineage += 1;
                }
                Ok(())
            })?;
            if rows != group.len() || lineage != group.len() {
                return Err(reject());
            }
        }
        claims.sort_unstable_by_key(|claim| claim.2);
        let mut result = Vec::with_capacity(requests.len());
        for (relation, handle, index, owner) in claims {
            let (request, query_managed1161) = requests[index];
            let id = fresh_pin_id1156(&next)?;
            let reference = HistoricalCarrierPinH0018 {
                id,
                generation: material.generation(),
                checkpoint: material.checkpoint().id(),
                head: material.recovery_scan().durable_revision(),
                canonical_boundary1164: false,
                boundary: partition.boundary_revision,
                predecessor: partition.predecessor_effect,
                schema: material.checkpoint().semantic_revision().schema,
                environment: material.checkpoint().semantic_revision().environment,
                relation,
                handle,
                birth: owner.source_revision(),
                carrier_digest: carrier_digest(owner)?,
                consumer: request.consumer,
                role: request.role,
                query_managed1161,
            };
            if !reference.valid() {
                return Err(reject());
            }
            next.insert(id, reference);
            result.push(reference);
        }
        Ok((next, result))
    }

    /// Atomically publish reference-only edits through the native checkpoint
    /// publisher, without causal release or a new historical payload.
    pub fn publish_native_carrier_pin_edits1156(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        edits: &[NativeCarrierPinEdit1156],
    ) -> Result<(DurableGenerationReceipt, Vec<HistoricalCarrierPinH0018>), DurabilityError> {
        self.publish_native_carrier_pin_edits_with_hook1156(
            head,
            source,
            physical,
            causal,
            edits,
            false,
            &mut NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_publish_native_carrier_pin_edits_crash1156(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        edits: &[NativeCarrierPinEdit1156],
        point: u8,
        marker: &std::path::Path,
    ) -> Result<(DurableGenerationReceipt, Vec<HistoricalCarrierPinH0018>), DurabilityError> {
        if point > 6 {
            return Err(invalid("native Carrier pin edit crash point out of range"));
        }
        self.publish_native_carrier_pin_edits_with_hook1156(
            head,
            source,
            physical,
            causal,
            edits,
            false,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    pub(super) fn publish_native_carrier_pin_edits_with_hook1156(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        edits: &[NativeCarrierPinEdit1156],
        managed_retirement: bool,
        hook: &mut impl StoreFaultHook,
    ) -> Result<(DurableGenerationReceipt, Vec<HistoricalCarrierPinH0018>), DurabilityError> {
        if edits.is_empty() {
            return Err(invalid("empty native Carrier reference edit"));
        }
        self.require_native_pin_publication1164(head)?;
        self.verify_carrier_history_pins_h0018()?;
        let mut next = self.carrier_history_pins_h0018.clone();
        let mut seen = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        let mut issued = Vec::new();
        for edit in edits {
            let (old, replacement, remove) = match *edit {
                NativeCarrierPinEdit1156::Copy {
                    source,
                    consumer,
                    role,
                } => (source, Some((consumer, role)), false),
                NativeCarrierPinEdit1156::Transfer {
                    source,
                    consumer,
                    role,
                } => (source, Some((consumer, role)), true),
                NativeCarrierPinEdit1156::Release(source) => (source, None, true),
            };
            if self.carrier_history_pins_h0018.get(&old.id) != Some(&old) {
                return Err(invalid(
                    "native Carrier reference edit differs from published reference",
                ));
            }
            if old.query_managed1161 != managed_retirement
                || (managed_retirement && (replacement.is_some() || !remove))
            {
                return Err(invalid(
                    "query-managed Carrier references require independently replayed retirement",
                ));
            }
            seen.push(old.id);
            if let Some((consumer, role)) = replacement {
                let mut new = old;
                new.id = fresh_pin_id1156(&next)?;
                new.consumer = consumer;
                new.role = role;
                next.insert(new.id, new);
                issued.push(new);
            }
            if remove {
                next.remove(&old.id);
            }
        }
        seen.sort_unstable();
        if seen.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid("duplicate native Carrier reference edit"));
        }
        self.publish_native_pin_roster1164(head, source, physical, causal, next, hook)
            .map(|receipt| (receipt, issued))
    }

    fn require_native_pin_publication1164(
        &self,
        head: &kernel_revision::RowlessRevisionCandidate,
    ) -> Result<(), DurabilityError> {
        self.require_no_causal_reservation1156()?;
        if self.poisoned
            || self.backend.is_volatile()
            || head.id() != self.durable_head
            || !self.prepared_transactions.is_empty()
            || self.streaming_checkpoint.is_some()
            || self.external_freshness.is_some()
            || self.replication.has_retention_dependents734()
            || !self.historical_epoch_anchors.is_empty()
            || !self.portable_historical_epochs.is_empty()
            || !self.migration_complements.is_empty()
            || !self.checkpoint_adoptions568.is_empty()
            || self.checkpoint_realization.is_some()
            || self.retained_portable_checkpoint817.is_some()
        {
            return Err(invalid(
                "native Carrier reference edit requires exact stable local head",
            ));
        }
        Ok(())
    }

    fn publish_native_pin_roster1164(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        next: CarrierHistoryPinsH0018,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let previous = std::mem::replace(&mut self.carrier_history_pins_h0018, next);
        let result = if self.is_single_file() {
            self.rotate_single_file_source_native_inner572(
                head, source, physical, causal, None, None, hook,
            )
        } else {
            self.rotate_checkpoint_source_native_inner460(
                head, source, physical, causal, true, None, None, hook,
            )
        };
        if result.is_err() && !self.poisoned {
            self.carrier_history_pins_h0018 = previous;
        }
        result
    }

    /// Replace managed pins by the independently issued checkpoint at the exact
    /// original retention boundary. Never substitute the current HEAD.
    pub fn replace_query_boundary_pins1164(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        origin_generation: u64,
    ) -> Result<Option<(DurableGenerationReceipt, Vec<HistoricalCarrierPinH0018>)>, DurabilityError>
    {
        self.replace_query_boundary_pins_with_hook1164(
            head,
            source,
            physical,
            causal,
            origin_generation,
            &mut NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_replace_query_boundary_pins_crash1164(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        origin_generation: u64,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<Option<(DurableGenerationReceipt, Vec<HistoricalCarrierPinH0018>)>, DurabilityError>
    {
        if point > 6 {
            return Err(invalid("query pin replacement crash point out of range"));
        }
        self.replace_query_boundary_pins_with_hook1164(
            head,
            source,
            physical,
            causal,
            origin_generation,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn replace_query_boundary_pins_with_hook1164(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        origin_generation: u64,
        hook: &mut impl StoreFaultHook,
    ) -> Result<Option<(DurableGenerationReceipt, Vec<HistoricalCarrierPinH0018>)>, DurabilityError>
    {
        self.require_native_pin_publication1164(head)?;
        let mut replacements = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        for pin in self.carrier_history_pins_h0018.values() {
            if pin.query_managed1161
                && pin.generation == origin_generation
                && !pin.is_boundary_replacement1164()
            {
                replacements.push(*pin);
            }
        }
        if replacements.is_empty() {
            return Ok(None);
        }
        let candidate = if let Some(archive) = &self.early_source687 {
            archive.base_material1034()?
        } else {
            self.current_persisted_material1047()?
        };
        let reject =
            || invalid("query pin replacement requires its exact published partial boundary");
        let proof = candidate
            .metadata()
            .replay_cut_h0001
            .as_ref()
            .ok_or_else(reject)?;
        if !proof.is_partial_h0016()
            || proof.source_generation() != origin_generation
            || proof.target_revision() != candidate.checkpoint().id()
            || candidate.generation() > self.generation
        {
            return Err(reject());
        }
        let replacement_physical = candidate
            .exact_physical_checkpoint721()
            .ok_or_else(reject)?;
        self.verify_carrier_history_pins_for_boundary1164(Some((
            origin_generation,
            candidate.checkpoint().id(),
            crate::DurableCausalCheckpoint416::physical_digest416(replacement_physical),
        )))?;
        for pin in &mut replacements {
            if pin.boundary != candidate.checkpoint().id()
                || pin.checkpoint != proof.source_revision()
            {
                return Err(reject());
            }
            pin.canonical_boundary1164 = true;
        }
        HistoricalCarrierPinH0018::verify_canonical_boundary_group1164(&replacements, &candidate)?;
        let mut next = self.carrier_history_pins_h0018.clone();
        for pin in &replacements {
            next.insert(pin.id, *pin);
        }
        drop(candidate);
        let receipt =
            self.publish_native_pin_roster1164(head, source, physical, causal, next, hook)?;
        self.verify_carrier_history_pins_h0018()
            .inspect_err(|_| self.poisoned = true)?;
        Ok(Some((receipt, replacements.into_iter().collect())))
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_replacement_proof_negatives1164(
        &self,
        old: HistoricalCarrierPinH0018,
    ) -> Result<(), DurabilityError> {
        let source = self.current_persisted_material1047()?;
        let mut pin = old;
        pin.canonical_boundary1164 = true;
        HistoricalCarrierPinH0018::verify_canonical_boundary_group1164(&[pin], &source)?;
        for case in 0..10 {
            let mut bad = pin;
            match case {
                0 => bad.carrier_digest[0] ^= 1,
                1 => bad.birth = RevisionId::new(bad.birth.raw().saturating_sub(1)),
                2 => bad.handle.generation = bad.handle.generation.wrapping_add(1),
                3 => bad.predecessor.0 ^= 1,
                4 => bad.generation = bad.generation.wrapping_add(1),
                5 => bad.checkpoint = RevisionId::new(bad.checkpoint.raw().saturating_sub(1)),
                6 => bad.query_managed1161 = false,
                7 => bad.id[0] ^= 1,
                8 => bad.consumer = MaterializationId::new(bad.consumer.raw().wrapping_add(1)),
                _ => bad.role = bad.role.wrapping_add(1),
            }
            if HistoricalCarrierPinH0018::verify_canonical_boundary_group1164(&[bad], &source)
                .is_ok()
            {
                return Err(invalid("forged replacement proof admitted"));
            }
        }
        Ok(())
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_carried_pin_proof_negatives1166(&self) -> Result<(), DurabilityError> {
        let base = if let Some(archive) = &self.early_source687 {
            archive.base_material1034()?
        } else {
            self.current_persisted_material1047()?
        };
        let pin = *self
            .carrier_history_pins_h0018
            .values()
            .find(|p| p.canonical_boundary1164 && p.boundary < base.checkpoint().id())
            .ok_or_else(|| invalid("missing carried test pin"))?;
        HistoricalCarrierPinH0018::verify_canonical_boundary_group1164(&[pin], &base)?;
        let proof = base
            .metadata()
            .replay_cut_h0001
            .as_ref()
            .ok_or_else(|| invalid("missing carried test proof"))?;
        for case in 0..10 {
            let mut bad = pin;
            match case {
                0 => bad.carrier_digest[0] ^= 1,
                1 => bad.birth = RevisionId::new(bad.birth.raw().saturating_sub(1)),
                2 => bad.handle.generation = bad.handle.generation.wrapping_add(1),
                3 => bad.predecessor.0 ^= 1,
                4 => bad.generation = bad.generation.wrapping_add(1),
                5 => bad.checkpoint = RevisionId::new(bad.checkpoint.raw().saturating_sub(1)),
                6 => bad.id[0] ^= 1,
                7 => bad.consumer = MaterializationId::new(bad.consumer.raw() + 1),
                8 => bad.role = bad.role.wrapping_add(1),
                _ => bad.boundary = RevisionId::new(bad.boundary.raw().saturating_sub(1)),
            }
            if HistoricalCarrierPinH0018::verify_canonical_boundary_group1164(&[bad], &base).is_ok()
            {
                return Err(invalid("forged carried reference admitted"));
            }
            let mut metadata = base.metadata().clone();
            metadata.carrier_history_pins_h0018.remove(&pin.id);
            metadata.carrier_history_pins_h0018.insert(bad.id, bad);
            if proof.verify_metadata(&metadata).is_ok() {
                return Err(invalid("forged carried proof roster admitted"));
            }
        }
        let mut missing = base.metadata().clone();
        missing.carrier_history_pins_h0018.remove(&pin.id);
        if proof.verify_metadata(&missing).is_ok() {
            return Err(invalid("missing carried record admitted"));
        }
        Ok(())
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_historical_carrier_generation_exists1164(
        &mut self,
        generation: u64,
    ) -> Result<bool, DurabilityError> {
        if self.is_single_file() {
            self.backend
                .single_file_container()?
                .has_historical_epoch_archive(generation)
        } else {
            let directory = self.backend.historical_directory_root()?;
            Ok(super::generation_layout::native_causal_path(directory, generation).is_file())
        }
    }

    /// Issue several references in one existing atomic generation publication.
    /// H0018 scope is direct relation-data with a supplied admitted full head.
    pub fn pin_boundary_carriers_h0018(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        requests: &[HistoricalCarrierPinRequestH0018<'_>],
    ) -> Result<Vec<HistoricalCarrierPinH0018>, DurabilityError> {
        self.pin_boundary_carriers_with_hook_h0018(
            head,
            retention_epoch,
            requests,
            &mut NoStoreFault,
        )
    }
    pub(super) fn pin_boundary_carriers_with_hook_h0018(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        requests: &[HistoricalCarrierPinRequestH0018<'_>],
        hook: &mut impl StoreFaultHook,
    ) -> Result<Vec<HistoricalCarrierPinH0018>, DurabilityError> {
        if requests.is_empty()
            || self.early_source687.is_some()
            || self.checkpoint.id() != self.causal_coverage_root
            || self.replay_cut_h0001.is_some()
            || self.external_freshness.is_some()
            || !self.historical_epoch_anchors.is_empty()
            || !self.portable_historical_epochs.is_empty()
            || self.checkpoint_realization.is_some()
            || self.physical_checkpoint.is_some()
            || self.causal_checkpoint416.is_some()
        {
            return Err(invalid(
                "Carrier pin acquisition requires direct original relation-data authority",
            ));
        }
        let source = self.issue_original_relation_boundary_source813(head.id(), retention_epoch)?;
        let material = source.material1048();
        let partition = &source.retained().dependencies.partition;
        let mut next = self.carrier_history_pins_h0018.clone();
        let mut result = Vec::with_capacity(requests.len());
        for request in requests {
            source
                .retained()
                .dependencies
                .certify_boundary_carrier_h0015(request.carrier)?;
            let CarrierOwner::Relation(relation) = request.carrier.owner() else {
                return Err(invalid("Carrier pin requires relation owner"));
            };
            let mut id = [0; 32];
            getrandom::fill(&mut id)
                .map_err(|_| invalid("Carrier reference entropy unavailable"))?;
            if id == [0; 32] || next.contains_key(&id) {
                return Err(invalid("Carrier reference identity collision"));
            }
            let reference = HistoricalCarrierPinH0018 {
                id,
                generation: material.generation(),
                checkpoint: material.checkpoint().id(),
                head: head.id(),
                canonical_boundary1164: false,
                boundary: partition.boundary_revision,
                predecessor: partition.predecessor_effect,
                schema: material.checkpoint().semantic_revision().schema,
                environment: material.checkpoint().semantic_revision().environment,
                relation,
                handle: request.carrier.occurrence(),
                birth: request.carrier.source_revision(),
                carrier_digest: carrier_digest(request.carrier)?,
                consumer: request.consumer,
                role: request.role,
                query_managed1161: false,
            };
            next.insert(id, reference);
            result.push(reference);
        }
        HistoricalCarrierPinH0018::verify_source_group1156(&result, material)?;
        self.publish_carrier_pins_h0018(head, next, hook)?;
        Ok(result)
    }
    /// An independent acquisition has a new nonce even for the same owner.
    pub fn duplicate_historical_carrier_pin_h0018(
        &mut self,
        head: &Revision,
        source: &HistoricalCarrierPinH0018,
    ) -> Result<HistoricalCarrierPinH0018, DurabilityError> {
        if source.query_managed1161
            || self.carrier_history_pins_h0018.get(&source.id) != Some(source)
        {
            return Err(invalid("unknown historical Carrier reference"));
        }
        self.verify_carrier_history_pins_h0018()?;
        let mut next = self.carrier_history_pins_h0018.clone();
        let mut copy = *source;
        getrandom::fill(&mut copy.id)
            .map_err(|_| invalid("Carrier reference entropy unavailable"))?;
        if copy.id == [0; 32] || next.contains_key(&copy.id) {
            return Err(invalid("Carrier reference identity collision"));
        }
        next.insert(copy.id, copy);
        self.publish_carrier_pins_h0018(head, next, &mut NoStoreFault)?;
        Ok(copy)
    }
    pub fn release_historical_carrier_pin_h0018(
        &mut self,
        head: &Revision,
        reference: &HistoricalCarrierPinH0018,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        self.release_historical_carrier_pin_with_hook_h0018(head, reference, &mut NoStoreFault)
    }
    pub(super) fn release_historical_carrier_pin_with_hook_h0018(
        &mut self,
        head: &Revision,
        reference: &HistoricalCarrierPinH0018,
        hook: &mut impl StoreFaultHook,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        let Some(current) = self.carrier_history_pins_h0018.get(&reference.id) else {
            return Ok(None);
        };
        if current.query_managed1161 || current != reference {
            return Err(invalid(
                "Carrier release witness differs from committed reference",
            ));
        }
        let mut next = self.carrier_history_pins_h0018.clone();
        next.remove(&reference.id);
        self.publish_carrier_pins_h0018(head, next, hook).map(Some)
    }
    fn publish_carrier_pins_h0018(
        &mut self,
        head: &Revision,
        next: CarrierHistoryPinsH0018,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.poisoned
            || self.backend.is_volatile()
            || head.id() != self.durable_head
            || !self.prepared_transactions.is_empty()
            || self.streaming_checkpoint.is_some()
            || self.external_freshness.is_some()
            || self.replication.has_retention_dependents734()
        {
            return Err(invalid(
                "Carrier reference publication requires stable local head",
            ));
        }
        let previous = std::mem::replace(&mut self.carrier_history_pins_h0018, next);
        let result = self.rotate_checkpoint_current_specs_with_hook(head, hook);
        if result.is_err() && !self.poisoned {
            self.carrier_history_pins_h0018 = previous;
        }
        result
    }
}
