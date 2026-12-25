use kernel_revision::RowlessRevisionCandidate;
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticRevision};
use sha2::{Digest, Sha256};

use super::prepared_metadata_h0009::PreparedMetadataH0009;
use super::{
    DurableGenerationReceipt, DurableRevisionStore, HistoricalEpochMaterial,
    SourceIssuedCheckpointLineage457,
};
use crate::binary_codec::{BinarySink, BinarySource};
use crate::metadata::DurableStoreMetadata;
use crate::{
    DurabilityError, DurableCausalCheckpoint416, DurableMaterializationSpec,
    DurablePhysicalCheckpointImage,
};

/// An exact, independently replayed checkpoint boundary. The existing
/// generation publisher commits this record, not the query capsule issuer.
/// It is not a signature: replacing the trusted generation root itself is
/// outside the local plaintext storage threat model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplayCutAuthorityH0001 {
    partial: bool,
    source_generation: u64,
    source_revision: RevisionId,
    target_revision: RevisionId,
    schema: SchemaRevisionId,
    environment: SemanticEnvId,
    commits: u64,
    source_image: [u8; 32],
    source_tail: [u8; 32],
    parent: [u8; 32],
    frontier: [u8; 32],
    target_image: [u8; 32],
    pin_roster1166: [u8; 32],
}

/// Trusted executable replay adapter output, never a caller-provided proof
/// blob. The adapter receives only independently read storage material, not
/// the proposed head image. Q owns the query algebra and replay implementation.
pub struct ReplayCutResultH0001 {
    pub head: RowlessRevisionCandidate,
    pub physical: DurablePhysicalCheckpointImage,
    pub causal: DurableCausalCheckpoint416,
}

/// Independently replayed policy seam, including its exact B1 lineage owner.
pub struct PartialReplayBoundaryH0016 {
    pub result: ReplayCutResultH0001,
    pub source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
}

/// Independently replayed head and source-qualified live product coordinates.
pub type PartialProductReplay1166 = (
    PartialReplayBoundaryH0016,
    ReplayCutResultH0001,
    Option<ReplayCutResultH0001>,
    Vec<(RevisionId, super::NativeBoundaryPinRequest1156)>,
);

fn partial_frontier_commitment_h0016(
    revision: RevisionId,
    predecessor: kernel_change::RevisionEffectId,
) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"CFMD-H0016-RETAINED-FRONTIER-v1\0");
    digest.update(revision.raw().to_le_bytes());
    digest.update(predecessor.0.to_le_bytes());
    digest.finalize().into()
}

struct HashSink(Sha256);
impl BinarySink for HashSink {
    fn push(&mut self, byte: u8) {
        self.0.update([byte]);
    }
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }
}

fn image_commitment(
    image: &DurableCausalCheckpoint416,
    specs: &[DurableMaterializationSpec],
    semantic: SemanticRevision,
) -> Result<[u8; 32], &'static str> {
    if image.images.is_empty() || image.schema_revision != semantic.schema {
        return Err("replay cut has no exact causal image");
    }
    let mut sink = HashSink(Sha256::new());
    sink.extend_from_slice(b"CFMD-H0001-REPLAY-IMAGE-v1\0");
    sink.extend_from_slice(&image.revision.raw().to_le_bytes());
    sink.extend_from_slice(&semantic.schema.raw().to_le_bytes());
    sink.extend_from_slice(&semantic.environment.raw().to_le_bytes());
    sink.extend_from_slice(&image.physical_digest);
    sink.extend_from_slice(&(specs.len() as u64).to_le_bytes());
    for spec in specs {
        sink.extend_from_slice(&spec.id.raw().to_le_bytes());
        crate::metadata::query_codec::encode_rel_expr(&mut sink, &spec.query, 0)
            .map_err(|_| "replay cut query encoding failed")?;
    }
    sink.extend_from_slice(&(image.images.len() as u64).to_le_bytes());
    super::publication_io_h0009::replay_image_commitment1167();
    for entry in &image.images {
        super::publication_io_h0009::replay_image_payload1167(entry.bytes.len());
        sink.extend_from_slice(&entry.materialization.raw().to_le_bytes());
        sink.extend_from_slice(&(entry.bytes.len() as u64).to_le_bytes());
        sink.extend_from_slice(&entry.bytes);
    }
    Ok(sink.0.finalize().into())
}

fn protocol(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

impl ReplayCutAuthorityH0001 {
    pub const ENCODED_LEN: usize = 241;
    pub const fn source_generation(&self) -> u64 {
        self.source_generation
    }
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }
    pub const fn target_revision(&self) -> RevisionId {
        self.target_revision
    }
    pub const fn commits(&self) -> u64 {
        self.commits
    }
    pub const fn is_partial_h0016(&self) -> bool {
        self.partial
    }

    pub(crate) fn encode(&self, sink: &mut impl BinarySink) {
        sink.push(u8::from(self.partial));
        for word in [
            self.source_generation,
            self.source_revision.raw(),
            self.target_revision.raw(),
            self.schema.raw(),
            self.environment.raw(),
            self.commits,
        ] {
            sink.extend_from_slice(&word.to_le_bytes());
        }
        for hash in [
            self.source_image,
            self.source_tail,
            self.parent,
            self.frontier,
            self.target_image,
            self.pin_roster1166,
        ] {
            sink.extend_from_slice(&hash);
        }
    }

    pub(crate) fn decode(cursor: &mut impl BinarySource) -> Result<Self, &'static str> {
        let mut mode = [0u8; 1];
        cursor.read_exact_into(&mut mode)?;
        let partial = match mode[0] {
            0 => false,
            1 => true,
            _ => return Err("invalid replay cut mode"),
        };
        let result = Self {
            partial,
            source_generation: cursor.u64()?,
            source_revision: RevisionId::new(cursor.u64()?),
            target_revision: RevisionId::new(cursor.u64()?),
            schema: SchemaRevisionId::new(cursor.u64()?),
            environment: SemanticEnvId::new(cursor.u64()?),
            commits: cursor.u64()?,
            source_image: cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "replay source image")?,
            source_tail: cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "replay source tail")?,
            parent: cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "replay parent")?,
            frontier: cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "replay frontier")?,
            target_image: cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "replay target image")?,
            pin_roster1166: cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "replay pin roster")?,
        };
        if result.source_generation == 0
            || result.source_revision >= result.target_revision
            || result.commits == 0
        {
            return Err("invalid replay cut coordinates");
        }
        Ok(result)
    }

    fn commitment(&self) -> [u8; 32] {
        let mut sink = HashSink(Sha256::new());
        sink.extend_from_slice(b"CFMD-H0001-REPLAY-CUT-v2\0");
        self.encode(&mut sink);
        sink.0.finalize().into()
    }

    pub(crate) fn verify_image(
        &self,
        image: &DurableCausalCheckpoint416,
        specs: &[DurableMaterializationSpec],
        semantic: SemanticRevision,
    ) -> Result<(), &'static str> {
        if self.target_revision != image.revision
            || self.schema != semantic.schema
            || self.environment != semantic.environment
            || self.target_image != image_commitment(image, specs, semantic)?
        {
            return Err("causal image differs from independently replayed cut authority");
        }
        Ok(())
    }

    fn pin_roster_commitment1166(
        pins: &super::CarrierHistoryPinsH0018,
    ) -> Result<[u8; 32], &'static str> {
        let mut sink = HashSink(Sha256::new());
        sink.extend_from_slice(b"CFMD-1166-REPLAY-CUT-PIN-ROSTER-v1\0");
        sink.extend_from_slice(&(pins.len() as u64).to_le_bytes());
        for (id, pin) in pins.iter() {
            if *id != pin.id() {
                return Err("replay cut pin roster identity mismatch");
            }
            pin.encode(&mut sink)
                .map_err(|_| "replay cut invalid pin record")?;
        }
        Ok(sink.0.finalize().into())
    }

    pub(super) fn verify_pin_roster1166(
        &self,
        pins: &super::CarrierHistoryPinsH0018,
    ) -> Result<(), &'static str> {
        if self.pin_roster1166 != Self::pin_roster_commitment1166(pins)?
            || pins.values().any(|pin| {
                pin.is_boundary_replacement1164()
                    && (!self.partial
                        || self.parent == [0; 32]
                        || pin.boundary() > self.source_revision
                        || pin.generation() >= self.source_generation)
            })
        {
            return Err("replay cut differs from independently certified pin roster");
        }
        Ok(())
    }

    pub(crate) fn verify_metadata(
        &self,
        metadata: &DurableStoreMetadata,
    ) -> Result<(), &'static str> {
        self.verify_pin_roster1166(&metadata.carrier_history_pins_h0018)?;
        let image = metadata
            .causal_checkpoint416
            .as_ref()
            .ok_or("replay cut lacks causal image")?;
        let physical = metadata
            .physical_checkpoint
            .as_ref()
            .ok_or("replay cut lacks physical image")?;
        image.validate416(physical, &metadata.materializations)?;
        self.verify_image(
            image,
            &metadata.materializations,
            SemanticRevision::new(self.schema, self.environment),
        )?;
        if self.partial {
            if metadata.causal_coverage_root != Some(self.target_revision) {
                return Err("partial replay proof lacks its exact coverage root");
            }
            let ids = metadata
                .revision_effect_frontiers
                .get(&self.target_revision)
                .ok_or("partial replay proof lacks its retained frontier")?;
            if ids.len() != 1
                || !ids.iter().next().is_some_and(|id| {
                    self.frontier == partial_frontier_commitment_h0016(self.target_revision, *id)
                })
            {
                return Err("partial replay proof differs from retained predecessor frontier");
            }
        }
        Ok(())
    }

    pub(crate) fn verify_checkpoint(
        &self,
        revision: RevisionId,
        semantic: SemanticRevision,
        generation: u64,
    ) -> Result<(), &'static str> {
        if revision != self.target_revision
            || semantic.schema != self.schema
            || semantic.environment != self.environment
            || generation <= self.source_generation
        {
            return Err("replay cut is outside its published generation/semantic domain");
        }
        Ok(())
    }
}

impl HistoricalEpochMaterial {
    /// The exact-image authority is distinct from mere persisted-image equality.
    pub fn certify_replay_cut_h0001(
        &self,
        candidate: &DurableCausalCheckpoint416,
    ) -> Result<usize, &'static str> {
        let proof = self
            .metadata()
            .replay_cut_h0001
            .as_ref()
            .ok_or("published checkpoint has no independent replay cut")?;
        proof.verify_checkpoint(
            self.checkpoint().id(),
            self.checkpoint().semantic_context().revision(),
            self.generation(),
        )?;
        proof.verify_image(
            candidate,
            self.materializations721(),
            self.checkpoint().semantic_context().revision(),
        )?;
        self.certify_cold_causal_checkpoint_prefix786(candidate)?;
        Ok(candidate.images.len())
    }

    pub fn replay_cut_authority_h0001(&self) -> Option<&ReplayCutAuthorityH0001> {
        self.metadata().replay_cut_h0001.as_ref()
    }
}

fn replay_origin_parent_h0002(
    archive: &HistoricalEpochMaterial,
) -> Result<[u8; 32], DurabilityError> {
    let original = archive.metadata();
    let old = archive
        .causal_output_checkpoint416()
        .ok_or_else(|| protocol("replay cut lacks original causal source"))?;
    if let Some(proof) = original.replay_cut_h0001.as_ref() {
        archive.certify_replay_cut_h0001(old).map_err(protocol)?;
        Ok(proof.commitment())
    } else {
        if original.causal_coverage_root != Some(archive.checkpoint().id())
            || !original.revision_effects.is_empty()
            || !original.committed_transactions.is_empty()
            || original.early_source687.is_some()
            || original.next_revision_effect_id > 1
        {
            return Err(protocol(
                "replay cut has neither genesis nor certified parent",
            ));
        }
        Ok([0; 32])
    }
}

impl DurableRevisionStore {
    /// The archived origin is inspected only when present. An accepted
    /// successor may replace the direct proof by the original proof-bearing
    /// base plus a contiguous committed transcript, never by its own hash.
    pub(super) fn retained_replay_origin_h0003(
        &self,
    ) -> Result<Option<ReplayCutAuthorityH0001>, DurabilityError> {
        if let Some(proof) = self.replay_cut_h0001 {
            return Ok(Some(proof));
        }
        let Some(archive) = &self.early_source687 else {
            return Ok(None);
        };
        archive.replay_origin_h0004()
    }

    pub(super) fn certify_replay_transfer_h0003(
        &self,
        proof: Option<ReplayCutAuthorityH0001>,
        archive: Option<&super::portable_history::EarlySourceArchive1028>,
    ) -> Result<(), DurabilityError> {
        let Some(original) = self.retained_replay_origin_h0003()? else {
            return Ok(());
        };
        if proof == Some(original) {
            return Ok(());
        }
        let origin = archive
            .ok_or_else(|| protocol("publication would discard independent replay authority"))?
            .replay_origin_h0004()?;
        if origin != Some(original) {
            return Err(protocol(
                "publication substituted the original replay authority",
            ));
        }
        Ok(())
    }

    /// Exact already-published replay-bearing cut for APIs accepting a full
    /// Revision. A generic stream has no producer-issued successor image; it
    /// cannot certify a new revision by carrying the predecessor's proof.
    pub(super) fn pinned_replay_transfer_h0003(
        &self,
        revision: &kernel_revision::Revision,
    ) -> Result<Option<HistoricalEpochMaterial>, DurabilityError> {
        let Some(_) = self.retained_replay_origin_h0003()? else {
            return Ok(None);
        };
        if revision.id() != self.checkpoint.id() || revision.id() != self.durable_head {
            return Err(protocol(
                "generic checkpoint transfer requires exact replay-bearing cut; issue native successor first",
            ));
        }
        let material = self.current_persisted_material1047()?;
        let meta = material.metadata();
        if material.checkpoint() != revision
            || meta.replay_cut_h0001 != self.replay_cut_h0001
            || meta.physical_checkpoint != self.physical_checkpoint
            || meta.causal_checkpoint416 != self.causal_checkpoint416
            || meta.early_source687.as_ref()
                != self
                    .early_source687
                    .as_ref()
                    .map(super::portable_history::EarlySourceArchive1028::frames)
        {
            return Err(protocol(
                "checkpoint transfer differs from pinned original authority",
            ));
        }
        self.certify_replay_transfer_h0003(meta.replay_cut_h0001, self.early_source687.as_ref())?;
        Ok(Some(material))
    }

    /// Exact admitted archived proof and its successor image. Q's trusted
    /// native replay adapter must independently reissue the seam before cold
    /// serving; storage cannot infer query order from causal receipts alone.
    pub fn replay_archive_import_h0003(
        &self,
    ) -> Result<Option<(HistoricalEpochMaterial, &DurableCausalCheckpoint416)>, DurabilityError>
    {
        let Some(archive) = &self.early_source687 else {
            return Ok(None);
        };
        if archive.replay_origin_h0004()?.is_none() {
            return Ok(None);
        }
        let closure = archive.composed_closure1034()?;
        self.certify_relation_archive1046(&closure, self.checkpoint.id())?;
        let material = closure.into_material()?;
        material
            .certify_replay_cut_h0001(
                material
                    .causal_output_checkpoint416()
                    .ok_or_else(|| protocol("archived proof lacks origin image"))?,
            )
            .map_err(protocol)?;
        let candidate = self
            .causal_checkpoint416
            .as_ref()
            .ok_or_else(|| protocol("archived proof lacks successor image"))?;
        if candidate.revision != self.checkpoint.id() {
            return Err(protocol("archived proof successor revision mismatch"));
        }
        Ok(Some((material, candidate)))
    }

    /// Publish a native boundary while preserving its entire causal image and
    /// the original retained suffix. No query-specific pin release is inferred.
    pub fn publish_partial_replay_cut_h0016(
        &mut self,
        head: &ReplayCutResultH0001,
        retention_epoch: u64,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            RevisionId,
            Option<RevisionId>,
        ) -> Result<
            (
                PartialReplayBoundaryH0016,
                ReplayCutResultH0001,
                Option<ReplayCutResultH0001>,
            ),
            DurabilityError,
        >,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.publish_partial_replay_cut_with_hook_h0017(
            head,
            retention_epoch,
            &[],
            None,
            |a, b, c, d| {
                replay(a, b, c, d).map(|(seam, head, active)| (seam, head, active, Vec::new()))
            },
            &mut super::publication_protocol::NoStoreFault,
        )
        .map(|(receipt, _)| receipt)
    }

    pub fn publish_partial_replay_cut_with_pins1156(
        &mut self,
        head: &ReplayCutResultH0001,
        retention_epoch: u64,
        requests: &[super::NativeBoundaryPinRequest1156],
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            RevisionId,
            Option<RevisionId>,
        ) -> Result<
            (
                PartialReplayBoundaryH0016,
                ReplayCutResultH0001,
                Option<ReplayCutResultH0001>,
            ),
            DurabilityError,
        >,
    ) -> Result<
        (
            DurableGenerationReceipt,
            Vec<super::HistoricalCarrierPinH0018>,
        ),
        DurabilityError,
    > {
        self.publish_partial_replay_cut_with_hook_h0017(
            head,
            retention_epoch,
            requests,
            None,
            |a, b, c, d| {
                replay(a, b, c, d).map(|(seam, head, active)| (seam, head, active, Vec::new()))
            },
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    pub fn retire_dead_query_pins1161(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &DurablePhysicalCheckpointImage,
        causal: Option<&DurableCausalCheckpoint416>,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            Option<RevisionId>,
            &mut dyn FnMut(ReplayCutResultH0001) -> Result<(), DurabilityError>,
            &[kernel_types::MaterializationId],
        ) -> Result<
            (
                ReplayCutResultH0001,
                Vec<(RevisionId, super::NativeBoundaryPinRequest1156)>,
            ),
            DurabilityError,
        >,
    ) -> Result<
        Option<(
            DurableGenerationReceipt,
            Vec<super::HistoricalCarrierPinH0018>,
        )>,
        DurabilityError,
    > {
        self.retire_dead_query_pins_with_hook1161(
            head,
            source,
            physical,
            causal,
            replay,
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_retire_dead_query_pins_crash1161(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &DurablePhysicalCheckpointImage,
        causal: Option<&DurableCausalCheckpoint416>,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            Option<RevisionId>,
            &mut dyn FnMut(ReplayCutResultH0001) -> Result<(), DurabilityError>,
            &[kernel_types::MaterializationId],
        ) -> Result<
            (
                ReplayCutResultH0001,
                Vec<(RevisionId, super::NativeBoundaryPinRequest1156)>,
            ),
            DurabilityError,
        >,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<
        Option<(
            DurableGenerationReceipt,
            Vec<super::HistoricalCarrierPinH0018>,
        )>,
        DurabilityError,
    > {
        if point > 6 {
            return Err(protocol("query pin retirement crash point out of range"));
        }
        self.retire_dead_query_pins_with_hook1161(
            head,
            source,
            physical,
            causal,
            replay,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn retire_dead_query_pins_with_hook1161(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &DurablePhysicalCheckpointImage,
        causal: Option<&DurableCausalCheckpoint416>,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            Option<RevisionId>,
            &mut dyn FnMut(ReplayCutResultH0001) -> Result<(), DurabilityError>,
            &[kernel_types::MaterializationId],
        ) -> Result<
            (
                ReplayCutResultH0001,
                Vec<(RevisionId, super::NativeBoundaryPinRequest1156)>,
            ),
            DurabilityError,
        >,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<
        Option<(
            DurableGenerationReceipt,
            Vec<super::HistoricalCarrierPinH0018>,
        )>,
        DurabilityError,
    > {
        self.require_no_causal_reservation1156()?;
        let managed = self
            .carrier_history_pins_h0018
            .values()
            .filter(|pin| pin.query_managed1161())
            .copied()
            .collect::<Vec<_>>();
        if managed.is_empty() {
            return Ok(None);
        }
        let consumers = managed
            .iter()
            .map(|pin| pin.consumer())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let (material, _) = self.original_relation_material1048()?;
        let meta = material.metadata();
        let ledger = super::causal_ledger::recover_revision_effect_state(
            meta.causal_coverage_root,
            meta.revision_effects.clone(),
            meta.revision_effect_frontiers.clone(),
            material.recovery_scan(),
        )?;
        PinnedCausalLedgerH0007::capture(self).certify_exact(&ledger)?;
        let evidence =
            material.replay_evidence_from_ledger_h0005(material.recovery_scan(), &ledger.1)?;
        let (active, _) = self.read_current_persisted_material1047()?;
        let seam =
            (active.checkpoint().id() != material.checkpoint().id()).then(|| ReplayCutSeamH0005 {
                checkpoint: active.checkpoint().clone(),
                physical: active.exact_physical_checkpoint721().cloned(),
                causal: active.causal_output_checkpoint416().cloned(),
            });
        let mut seen = false;
        let (actual, roster) = replay(
            &material,
            &evidence,
            seam.as_ref().map(|s| s.checkpoint.id()),
            &mut |observed| {
                if seen {
                    return Err(protocol("duplicate retirement replay seam"));
                }
                seam.as_ref()
                    .ok_or_else(|| protocol("invented retirement replay seam"))?
                    .verify(&observed)?;
                seen = true;
                Ok(())
            },
            &consumers,
        )?;
        if seen != seam.is_some()
            || actual.head.id() != head.id()
            || actual.head.semantic_context() != head.semantic_context()
            || actual.head.clone_non_relation_state() != head.clone_non_relation_state()
            || &actual.physical != physical
            || Some(&actual.causal) != causal
            || meta.materializations != self.materialization_specs
        {
            return Err(protocol("query pin retirement replay differs from head"));
        }
        let live = roster
            .into_iter()
            .map(|(origin, r)| (origin, r.consumer, r.role, r.relation, r.handle))
            .collect::<std::collections::BTreeSet<_>>();
        let retired = managed
            .into_iter()
            .filter(|p| {
                !live.contains(&(
                    p.boundary(),
                    p.consumer(),
                    p.role(),
                    p.relation(),
                    p.handle(),
                ))
            })
            .collect::<Vec<_>>();
        if retired.is_empty() {
            return Ok(None);
        }
        let edits = retired
            .iter()
            .copied()
            .map(super::NativeCarrierPinEdit1156::Release)
            .collect::<Vec<_>>();
        let (receipt, _) = self.publish_native_carrier_pin_edits_with_hook1156(
            head, source, physical, causal, &edits, true, hook,
        )?;
        Ok(Some((receipt, retired)))
    }

    pub fn publish_partial_replay_cut_with_query_roster1160(
        &mut self,
        head: &ReplayCutResultH0001,
        retention_epoch: u64,
        requests: &[super::NativeBoundaryPinRequest1156],
        consumers: &[kernel_types::MaterializationId],
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            RevisionId,
            Option<RevisionId>,
        ) -> Result<PartialProductReplay1166, DurabilityError>,
    ) -> Result<
        (
            DurableGenerationReceipt,
            Vec<super::HistoricalCarrierPinH0018>,
        ),
        DurabilityError,
    > {
        self.publish_partial_replay_cut_with_hook_h0017(
            head,
            retention_epoch,
            requests,
            Some(consumers),
            replay,
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_publish_partial_product_recut_crash1166(
        &mut self,
        head: &ReplayCutResultH0001,
        retention_epoch: u64,
        consumers: &[kernel_types::MaterializationId],
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            RevisionId,
            Option<RevisionId>,
        ) -> Result<PartialProductReplay1166, DurabilityError>,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<
        (
            DurableGenerationReceipt,
            Vec<super::HistoricalCarrierPinH0018>,
        ),
        DurabilityError,
    > {
        if point > 6 {
            return Err(protocol("product re-cut crash point out of range"));
        }
        self.publish_partial_replay_cut_with_hook_h0017(
            head,
            retention_epoch,
            &[],
            Some(consumers),
            replay,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_publish_partial_replay_cut_crash_h0017(
        &mut self,
        head: &ReplayCutResultH0001,
        retention_epoch: u64,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            RevisionId,
            Option<RevisionId>,
        ) -> Result<
            (
                PartialReplayBoundaryH0016,
                ReplayCutResultH0001,
                Option<ReplayCutResultH0001>,
            ),
            DurabilityError,
        >,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if point > 6 {
            return Err(protocol("partial publication crash point out of range"));
        }
        self.publish_partial_replay_cut_with_hook_h0017(
            head,
            retention_epoch,
            &[],
            None,
            |a, b, c, d| {
                replay(a, b, c, d).map(|(seam, head, active)| (seam, head, active, Vec::new()))
            },
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
        .map(|(receipt, _)| receipt)
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_publish_partial_replay_cut_with_pins_crash1156(
        &mut self,
        head: &ReplayCutResultH0001,
        retention_epoch: u64,
        requests: &[super::NativeBoundaryPinRequest1156],
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            RevisionId,
            Option<RevisionId>,
        ) -> Result<
            (
                PartialReplayBoundaryH0016,
                ReplayCutResultH0001,
                Option<ReplayCutResultH0001>,
            ),
            DurabilityError,
        >,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<
        (
            DurableGenerationReceipt,
            Vec<super::HistoricalCarrierPinH0018>,
        ),
        DurabilityError,
    > {
        if point > 6 {
            return Err(protocol("partial publication crash point out of range"));
        }
        self.publish_partial_replay_cut_with_hook_h0017(
            head,
            retention_epoch,
            requests,
            None,
            |a, b, c, d| {
                replay(a, b, c, d).map(|(seam, head, active)| (seam, head, active, Vec::new()))
            },
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn publish_partial_replay_cut_with_hook_h0017(
        &mut self,
        head: &ReplayCutResultH0001,
        retention_epoch: u64,
        requests: &[super::NativeBoundaryPinRequest1156],
        query_consumers: Option<&[kernel_types::MaterializationId]>,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn crate::PublishedNativeReplayEvidence557,
            RevisionId,
            Option<RevisionId>,
        ) -> Result<PartialProductReplay1166, DurabilityError>,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<
        (
            DurableGenerationReceipt,
            Vec<super::HistoricalCarrierPinH0018>,
        ),
        DurabilityError,
    > {
        if let Some(consumers) = query_consumers {
            self.require_no_causal_reservation1156()?;
            self.require_replayed_release_state1166(head.head.id())?;
            let unique = consumers
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>();
            if unique.is_empty()
                || unique.len() != consumers.len()
                || self
                    .carrier_history_pins_h0018
                    .values()
                    .any(|pin| pin.query_managed1161() && !unique.contains(&pin.consumer()))
            {
                return Err(protocol(
                    "product re-cut requires all existing managed pin consumers",
                ));
            }
            self.verify_carrier_history_pins_h0018()?;
        } else {
            self.require_replayed_release_h0005(head.head.id())?;
        }
        let archived = self.early_source687.is_some();
        if archived != (self.checkpoint.id() > self.causal_coverage_root) {
            return Err(protocol(
                "partial replay cut requires one exact native source chain",
            ));
        }
        let active_seam = if let Some(archive) = &self.early_source687 {
            // Verify the original frame in its own publication generation,
            // before assigning virtual scan LSNs to the composed chain.
            archive.replay_origin_h0004()?;
            let (active, _) = self.read_current_persisted_material1047()?;
            Some(ReplayCutSeamH0005 {
                checkpoint: active.checkpoint().clone(),
                physical: active.exact_physical_checkpoint721().cloned(),
                causal: active.causal_output_checkpoint416().cloned(),
            })
        } else {
            None
        };
        let _phase = cfmd_allocator::AllocationPhase::start("h0016_partial_replay_cut");
        let source =
            self.issue_original_relation_boundary_source813(head.head.id(), retention_epoch)?;
        let partition = &source.retained().dependencies.partition;
        let material = source.material1048();
        let boundary = partition.boundary_revision;
        let semantic = material.checkpoint().semantic_context().revision();
        let meta = material.metadata();
        let original = material
            .causal_output_checkpoint416()
            .ok_or_else(|| protocol("partial replay cut lacks original causal image"))?;
        let parent = replay_origin_parent_h0002(material)?;
        let ledger = super::causal_ledger::recover_revision_effect_state(
            meta.causal_coverage_root,
            meta.revision_effects.clone(),
            meta.revision_effect_frontiers.clone(),
            material.recovery_scan(),
        )?;
        PinnedCausalLedgerH0007::capture(self).certify_exact(&ledger)?;
        let evidence =
            material.replay_evidence_from_ledger_h0005(material.recovery_scan(), &ledger.1)?;
        let (seam, actual_head, observed_active, query_roster) = replay(
            material,
            &evidence,
            boundary,
            active_seam.as_ref().map(|seam| seam.checkpoint.id()),
        )?;
        match (active_seam.as_ref(), observed_active.as_ref()) {
            (Some(expected), Some(observed)) => expected.verify(observed)?,
            (None, None) => (),
            _ => {
                return Err(protocol(
                    "partial replay omitted or invented active checkpoint seam",
                ));
            }
        }
        let actual = &seam.result;
        if actual_head.head.id() != head.head.id()
            || actual_head.head.semantic_context() != head.head.semantic_context()
            || actual_head.head.clone_non_relation_state() != head.head.clone_non_relation_state()
            || actual_head.physical != head.physical
            || actual_head.causal != head.causal
            || actual.head.id() != boundary
            || actual.head.semantic_context() != material.checkpoint().semantic_context()
            || seam.source.source_revision() != boundary
            || seam.source.semantic_context() != actual.head.semantic_context()
            || meta.materializations != self.materialization_specs
        {
            return Err(protocol(
                "partial replay differs from live head or source seam",
            ));
        }
        source.certify_boundary_physical_h0015(&actual.physical)?;
        actual
            .causal
            .certify_required_coverage416(
                &actual.physical,
                &meta.materializations,
                actual.head.semantic_context(),
            )
            .map_err(protocol)?;
        seam.source.certify_physical_image457(&actual.physical)?;
        seam.source.certify_lineage457()?;
        seam.source
            .certify_artifact_cut458(&self.physical_artifact_specs, &self.artifact_cores)?;
        let mut selected = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        selected.extend(requests.iter().copied().map(|request| (request, false)));
        let mut live = std::collections::BTreeSet::new();
        if let Some(consumers) = query_consumers {
            let old_live = self
                .carrier_history_pins_h0018
                .values()
                .filter(|pin| pin.query_managed1161())
                .map(|pin| {
                    (
                        (
                            pin.boundary(),
                            pin.consumer(),
                            pin.role(),
                            pin.relation(),
                            pin.handle(),
                        ),
                        pin,
                    )
                })
                .collect::<std::collections::BTreeMap<_, _>>();
            for (origin, request) in query_roster {
                let key = (
                    origin,
                    request.consumer,
                    request.role,
                    request.relation,
                    request.handle,
                );
                if !consumers.contains(&request.consumer)
                    || origin > head.head.id()
                    || !live.insert(key)
                {
                    return Err(protocol("invalid independent product coordinate roster"));
                }
                if origin < boundary {
                    old_live.get(&key).ok_or_else(|| {
                        protocol("product re-cut lacks earlier live source reference")
                    })?;
                } else if origin == boundary {
                    selected.push((request, true));
                }
            }
        } else if !query_roster.is_empty() {
            return Err(protocol("unrequested product coordinate roster"));
        }
        let (mut next_pins, issued_pins) =
            self.issue_native_boundary_pins1156(&source, seam.source.as_ref(), &selected)?;
        if query_consumers.is_some() {
            next_pins.retain(|_, pin| {
                !pin.query_managed1161()
                    || live.contains(&(
                        pin.boundary(),
                        pin.consumer(),
                        pin.role(),
                        pin.relation(),
                        pin.handle(),
                    ))
            });
        }
        let mut digest = Sha256::new();
        digest.update(b"CFMD-H0016-PARTIAL-SOURCE-v1\0");
        digest.update(partition.original_wal_sha256);
        digest.update(retention_epoch.to_le_bytes());
        digest.update((partition.expired_prefix.len() as u64).to_le_bytes());
        for id in &partition.expired_prefix {
            digest.update(id.0.to_le_bytes());
        }
        digest.update((partition.retained_suffix.len() as u64).to_le_bytes());
        for id in &partition.retained_suffix {
            digest.update(id.0.to_le_bytes());
        }
        let proof = ReplayCutAuthorityH0001 {
            partial: true,
            source_generation: self.generation,
            source_revision: material.checkpoint().id(),
            target_revision: boundary,
            schema: semantic.schema,
            environment: semantic.environment,
            commits: partition.expired_prefix.len() as u64,
            source_image: image_commitment(original, &meta.materializations, semantic)
                .map_err(protocol)?,
            source_tail: digest.finalize().into(),
            parent,
            frontier: partial_frontier_commitment_h0016(boundary, partition.predecessor_effect),
            target_image: image_commitment(&actual.causal, &meta.materializations, semantic)
                .map_err(protocol)?,
            pin_roster1166: ReplayCutAuthorityH0001::pin_roster_commitment1166(&next_pins)
                .map_err(protocol)?,
        };
        proof.verify_pin_roster1166(&next_pins).map_err(protocol)?;
        if self.issue_original_relation_boundary_source813(head.head.id(), retention_epoch)?
            != source
        {
            return Err(protocol("partial replay source changed before publication"));
        }
        let keep = partition
            .retained_suffix
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let mut effects = self.revision_effects.clone();
        effects.retain(|id, _| keep.contains(id));
        let mut frontiers = self.revision_effect_frontiers.clone();
        frontiers.retain(|revision, _| *revision >= boundary);
        let mut retries = self.committed_transactions.clone();
        retries.retain(|_, entry| {
            entry
                .shared_effect()
                .is_some_and(|effect| keep.contains(&effect.id))
        });
        let mut retired = self.retired_retry_keys744.clone();
        retired.extend(
            self.revision_effects
                .values()
                .filter(|effect| !keep.contains(&effect.id))
                .map(|effect| {
                    crate::DurableTransactionKey::new(
                        effect.transaction_epoch,
                        effect.transaction_id,
                    )
                }),
        );
        let suffix = &source.retained().retained_scan;
        if !retries.iter().eq(suffix.committed_transactions().iter()) {
            return Err(protocol("partial replay retained retry identities differ"));
        }
        super::causal_ledger::validate_revision_effect_state(boundary, &effects, &frontiers)?;
        let previous = (
            std::mem::replace(&mut self.committed_transactions, retries),
            std::mem::replace(&mut self.retired_retry_keys744, retired),
            std::mem::replace(&mut self.revision_effects, effects),
            std::mem::replace(&mut self.revision_effect_frontiers, frontiers),
            std::mem::replace(&mut self.causal_coverage_root, boundary),
            self.physical_checkpoint.replace(actual.physical.clone()),
            self.causal_checkpoint416.replace(actual.causal.clone()),
            self.replay_cut_h0001.replace(proof),
            self.early_source687.take(),
            std::mem::replace(&mut self.carrier_history_pins_h0018, next_pins),
        );
        let specs = self.materialization_specs.clone();
        let rows: std::sync::Arc<dyn crate::SourceIssuedCheckpointRows> = seam.source.clone();
        let mut publication = super::publication_protocol::PublicationAttempt::default();
        let recipes = self.physical_artifact_specs.clone();
        let cores = self.artifact_cores.clone();
        let result = if self.is_single_file() {
            self.publish_partial_single_file_h0017(&actual.head, seam.source.clone(), suffix, hook)
        } else {
            self.publish_checkpoint_generation457(
                boundary,
                &specs,
                &recipes,
                &cores,
                None,
                hook,
                &mut publication,
                super::CheckpointAuthority::Rowless {
                    semantic: actual.head.clone(),
                    physical: rows,
                },
                None,
                Some(suffix),
                true,
                None,
                None,
                |directory, generation| {
                    super::checkpoint_storage::write_checkpoint_generation_source457(
                        directory,
                        generation,
                        &actual.head,
                        seam.source.as_ref(),
                    )
                },
            )
        };
        if result.is_err() {
            if self.poisoned || publication.requires_recovery_after_error() {
                self.poisoned = true;
            } else {
                (
                    self.committed_transactions,
                    self.retired_retry_keys744,
                    self.revision_effects,
                    self.revision_effect_frontiers,
                    self.causal_coverage_root,
                    self.physical_checkpoint,
                    self.causal_checkpoint416,
                    self.replay_cut_h0001,
                    self.early_source687,
                    self.carrier_history_pins_h0018,
                ) = previous;
            }
        }
        result.map(|receipt| (receipt, issued_pins))
    }

    pub(super) fn certified_partial_root_h0016(&self) -> bool {
        let Some(proof) = self.replay_cut_h0001 else {
            return false;
        };
        let root = self.causal_coverage_root;
        let Some(frontier) = self.revision_effect_frontiers.get(&root) else {
            return false;
        };
        proof.partial
            && proof.target_revision == root
            && frontier.len() == 1
            && frontier
                .iter()
                .next()
                .is_some_and(|id| proof.frontier == partial_frontier_commitment_h0016(root, *id))
    }

    /// Return the current exact proof only for the same checkpoint cut. A
    /// successor cannot inherit this assertion without independently replaying
    /// its new committed prefix. A changed same-revision image is rejected.
    pub(super) fn replay_cut_for_publication_h0001(
        &self,
        revision: RevisionId,
        semantic: SemanticRevision,
        image: Option<&DurableCausalCheckpoint416>,
        specs: &[DurableMaterializationSpec],
    ) -> Result<Option<ReplayCutAuthorityH0001>, DurabilityError> {
        let Some(proof) = self
            .replay_cut_h0001
            .filter(|p| p.target_revision == revision)
        else {
            return Ok(None);
        };
        proof
            .verify_image(
                image.ok_or_else(|| protocol("replay cut image was omitted"))?,
                specs,
                semantic,
            )
            .map_err(protocol)?;
        Ok(Some(proof))
    }

    pub(super) fn replay_cut_for_publication_with_plan1167(
        &self,
        revision: RevisionId,
        semantic: SemanticRevision,
        image: Option<&DurableCausalCheckpoint416>,
        specs: &[DurableMaterializationSpec],
        plan: Option<&PreparedMetadataH0009>,
    ) -> Result<Option<ReplayCutAuthorityH0001>, DurabilityError> {
        let Some(plan) = plan else {
            return self.replay_cut_for_publication_h0001(revision, semantic, image, specs);
        };
        let proof = plan.verified_payload1167()?.proof;
        if proof.partial
            || proof.source_generation != self.generation
            || proof.target_revision != revision
            || proof.schema != semantic.schema
            || proof.environment != semantic.environment
            || self.replay_cut_h0001 != Some(proof)
            || plan.record().replay_cut_h0001 != Some(proof)
            || !self.replay_cut_releases_source_h0001(revision)
            || image.is_none()
        {
            return Err(protocol(
                "prepared replay publication differs from certified cut",
            ));
        }
        Ok(Some(proof))
    }

    fn require_replayed_release_h0005(&self, head: RevisionId) -> Result<(), DurabilityError> {
        self.require_unreserved_causal_cut1089()?;
        self.require_replayed_release_state1166(head)
    }

    fn require_replayed_release_state1166(&self, head: RevisionId) -> Result<(), DurabilityError> {
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || self.backend.is_volatile()
            || head != self.durable_head
            || !self.prepared_transactions.is_empty()
            || !self.historical_epoch_anchors.is_empty()
            || !self.portable_historical_epochs.is_empty()
            || !self.migration_complements.is_empty()
            || !self.checkpoint_adoptions568.is_empty()
            || self.replication.has_retention_dependents734()
            || self.retained_portable_checkpoint817.is_some()
            || self.external_freshness.is_some()
            || self.checkpoint_realization.is_some()
        {
            return Err(protocol(
                "replayed release requires an unencumbered native source cut",
            ));
        }
        Ok(())
    }

    /// Capture a physical read lease and exact CFNA endpoint under the store
    /// lock; payload reads, hashing, decoding and replay occur after unlock.
    pub fn capture_replay_cut_h0005(
        &self,
        head: RowlessRevisionCandidate,
        source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: DurablePhysicalCheckpointImage,
        causal: DurableCausalCheckpoint416,
        recipes: Vec<crate::DurablePhysicalArtifactSpec>,
        cores: Vec<crate::DurableArtifactCore>,
    ) -> Result<Option<ReplayCutInputH0005>, DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0005_replay_capture");
        self.require_replayed_release_h0005(head.id())?;
        if self.causal_coverage_root == self.durable_head && self.revision_effects.is_empty() {
            return Ok(None);
        }
        let stamp = ReplayCutStampH0005::capture(self)?;
        let current = self.pin_replay_read_source_h0006()?;
        let archive = self.early_source687.clone();
        let directory_stage = if self.is_single_file() {
            None
        } else {
            Some(super::directory_stage_h0010::DirectoryStageReservationH0010::reserve(self)?)
        };
        Ok(Some(ReplayCutInputH0005 {
            stamp,
            current,
            archive,
            directory_stage,
            candidate: ReplayCutCandidateH0005 {
                head,
                source,
                physical,
                causal,
                recipes,
                cores,
            },
        }))
    }

    /// Exact physical scratch debt in the active CFNA only, reconstructed
    /// from authenticated reservations on cold recovery. Not a filesystem
    /// allocation counter or a bound on older generations awaiting GC.
    pub fn replay_cut_scratch_debt_h0012(&self) -> Option<ReplayCutScratchDebtH0012> {
        if !self.is_single_file() {
            return None;
        }
        self.wal
            .native_ref()
            .map(|wal| wal.checkpoint_stage_debt_h0012())
    }

    /// The reservation advances the physical CFNA chain without semantic
    /// effect. Rebind only the exact physical coordinates after all original
    /// stamp components were checked, then unlock for stage writing.
    pub fn reserve_verified_replay_stage_h0011(
        &mut self,
        verified: &mut VerifiedReplayCutH0005,
    ) -> Result<(), DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0011_single_file_reserve_locked");
        if !self.is_single_file()
            || verified.used
            || verified.prepared_metadata.single_file_stage_h0011.is_some()
        {
            return Err(protocol(
                "invalid or repeated single-file stage reservation",
            ));
        }
        self.require_replayed_release_h0005(verified.candidate.head.id())?;
        verified.stamp.certify_current(self)?;
        if verified.specs != self.materialization_specs {
            return Err(protocol(
                "verified replay cut differs from current causal authority",
            ));
        }
        let pin = self.backend.pin_replay_generation_h0006(self.generation)?;
        let io = super::publication_io_h0009::PublicationIoScopeH0009::start();
        let container = self.backend.single_file_container()?;
        let wal = self
            .wal
            .native_mut()
            .ok_or_else(|| protocol("native replay WAL absent"))?;
        let debt_before = wal.checkpoint_stage_debt_h0012();
        let result = super::single_file_backend::with_replay_stage_sections_h0011(
            &verified.candidate.head,
            verified.candidate.source.as_ref(),
            &verified.prepared_metadata,
            |sections| container.reserve_checkpoint_stage_h0011(wal, sections),
        );
        if wal.poisoned1092() {
            self.poisoned = true;
        }
        let reservation_io = io.finish();
        #[cfg(feature = "test-crash697")]
        if std::env::var_os("CFMD_ALLOC_PHASES").is_some() {
            eprintln!(
                "H0011_RESERVE_IO ok={} {:?}",
                result.is_ok(),
                reservation_io
            );
        }
        let stage = result?;
        verified.stamp.wal_root = wal.state().root;
        verified.stamp.next_lsn = wal.state().next_lsn;
        verified.work.single_file_staged_bytes_h0011 = stage.bytes();
        verified.work.single_file_reused_stage_h0012 = stage.reused_h0012();
        verified.work.scratch_before_h0012 = debt_before;
        verified.work.scratch_after_h0012 = wal.checkpoint_stage_debt_h0012();
        verified.prepared_metadata.single_file_stage_h0011 =
            Some(super::single_file_backend::PinnedSingleFileStageH0011 {
                stage,
                io: None,
                _pin: pin,
            });
        Ok(())
    }

    /// Consumes the publication attempt, not the caller's pinned ownership.
    /// Keep `verified` alive until all writer/lineage guards are released;
    /// the final drop may reclaim the retired retry and causal tree pages.
    pub fn publish_verified_replay_cut_h0005(
        &mut self,
        verified: &mut VerifiedReplayCutH0005,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        self.publish_verified_replay_cut_with_hook_h0005(
            verified,
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_publish_verified_replay_cut_crash_h0005(
        &mut self,
        verified: &mut VerifiedReplayCutH0005,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        if point > 6 {
            return Err(protocol("invalid replay-cut crash point"));
        }
        self.publish_verified_replay_cut_with_hook_h0005(
            verified,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn publish_verified_replay_cut_with_hook_h0005(
        &mut self,
        verified: &mut VerifiedReplayCutH0005,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0005_replay_publish");
        if verified.used {
            return Err(protocol("verified replay cut already consumed"));
        }
        verified.used = true;
        let io_scope = super::publication_io_h0009::PublicationIoScopeH0009::start();
        let result = (|| {
            let VerifiedReplayCutH0005 {
                stamp,
                proof,
                specs,
                candidate,
                prepared_retry,
                prepared_metadata,
                retired_artifacts_h0010,
                ..
            } = verified;
            self.require_replayed_release_h0005(candidate.head.id())?;
            stamp.certify_current(self)?;
            if *specs != self.materialization_specs {
                return Err(protocol(
                    "verified replay cut differs from current causal authority",
                ));
            }
            if self.is_single_file() {
                let stage = prepared_metadata
                    .single_file_stage_h0011
                    .as_ref()
                    .ok_or_else(|| protocol("single-file replay cut has no stage"))?;
                let wal = self
                    .wal
                    .native_ref()
                    .ok_or_else(|| protocol("native replay WAL absent"))?;
                self.backend
                    .single_file_container()?
                    .validate_checkpoint_stage_h0011(wal, &stage.stage)?;
            }
            let ReplayCutCandidateH0005 {
                head,
                source,
                physical,
                causal,
                recipes,
                cores,
            } = candidate.as_ref();
            // The source issuer was checked on this exact immutable candidate before
            // preparing its encoding plan. All live inputs were rechecked above.
            let previous_recipes =
                std::mem::replace(&mut self.physical_artifact_specs, recipes.clone());
            let previous_cores = std::mem::replace(&mut self.artifact_cores, cores.clone());
            let previous = self.replay_cut_h0001.replace(*proof);
            let result = self.release_causal_history_source_native_with_hook_h0002(
                head,
                source.clone(),
                physical,
                Some(causal),
                Some(prepared_retry.root().clone()),
                Some(prepared_metadata),
                hook,
            );
            if result.is_err() && !self.poisoned {
                self.replay_cut_h0001 = previous;
                *retired_artifacts_h0010 = Some((
                    std::mem::replace(&mut self.physical_artifact_specs, previous_recipes),
                    std::mem::replace(&mut self.artifact_cores, previous_cores),
                ));
            } else {
                *retired_artifacts_h0010 = Some((previous_recipes, previous_cores));
            }
            result
        })();
        verified.publication_io = Some(io_scope.finish());
        #[cfg(feature = "test-crash697")]
        if std::env::var_os("CFMD_ALLOC_PHASES").is_some() {
            eprintln!(
                "H0009_PUBLISH_IO ok={} {:?}",
                result.is_ok(),
                verified.publication_io.expect("recorded")
            );
        }
        result
    }

    /// Only a newly verified exact cut may suppress source archive issuance.
    /// The proof is pending until the existing manifest/root commit succeeds.
    pub(super) fn replay_cut_releases_source_h0001(&self, revision: RevisionId) -> bool {
        self.replay_cut_h0001.is_some_and(|p| {
            p.target_revision == revision
                && p.source_generation == self.generation
                && self.causal_coverage_root == revision
                && self.revision_effects.is_empty()
        })
    }
}

/// A lease on the live ledger itself. The independently decoded replay is
/// compared by exact value outside the lock. Holding both immutable COW roots
/// prevents pointer ABA; only the same roots can publish that checked result.
#[derive(Clone)]
pub struct PinnedCausalLedgerH0007 {
    floor: RevisionId,
    effects: crate::store::CausalEffectsH0007,
    frontiers: crate::store::CausalFrontiersH0007,
}

impl PinnedCausalLedgerH0007 {
    /// Read-only view of the captured causal cut. It cannot certify current publication.
    pub fn read1239(&self) -> super::CausalHistoryRead1237<'_> {
        super::CausalHistoryRead1237 {
            effects: &self.effects,
            frontiers: &self.frontiers,
            coverage_root: self.floor,
        }
    }

    pub(super) fn capture(store: &DurableRevisionStore) -> Self {
        Self {
            floor: store.causal_coverage_root,
            effects: store.revision_effects.clone(),
            frontiers: store.revision_effect_frontiers.clone(),
        }
    }

    pub(super) fn certify_exact(
        &self,
        replayed: &super::causal_ledger::RecoveredRevisionEffectState,
    ) -> Result<(), DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0007_replay_ledger_exact_unlocked");
        if self.floor != replayed.0
            || !self.effects.iter().eq(replayed.1.iter())
            || !self.frontiers.iter().eq(replayed.2.iter())
        {
            return Err(protocol(
                "verified replay cut differs from captured causal authority",
            ));
        }
        Ok(())
    }

    pub(super) fn certify_current(
        &self,
        store: &DurableRevisionStore,
    ) -> Result<(), DurabilityError> {
        if self.floor != store.causal_coverage_root
            || !self.effects.shares_root_with(&store.revision_effects)
            || !self
                .frontiers
                .shares_root_with(&store.revision_effect_frontiers)
        {
            return Err(protocol(
                "verified replay cut differs from current causal authority",
            ));
        }
        Ok(())
    }
}

struct ReplayCutStampH0005 {
    ledger: PinnedCausalLedgerH0007,
    owner: std::sync::Weak<()>,
    generation: u64,
    base: RevisionId,
    head: RevisionId,
    wal_root: [u8; 32],
    next_lsn: u64,
    next_effect: u128,
    retry: super::retry_history::PinnedRetryH0008,
    checkpoint_rows: Option<std::sync::Weak<dyn super::SourceIssuedCheckpointRows>>,
    registry: kernel_semantics::SemanticRegistry,
    compiler_policy: crate::DurableSemanticCompilerPolicy,
    single_file: bool,
    archive_owner: Option<super::portable_history::EarlySourceArchive1028>,
    previous_proof: Option<ReplayCutAuthorityH0001>,
    carrier_pins: super::CarrierHistoryPinsH0018,
    fork_parent: Option<crate::ForkBirthParent845>,
    recipes: Vec<crate::DurablePhysicalArtifactSpec>,
    cores: Vec<crate::DurableArtifactCore>,
}

impl ReplayCutStampH0005 {
    fn capture(store: &DurableRevisionStore) -> Result<Self, DurabilityError> {
        let wal = store
            .wal
            .native_ref()
            .ok_or_else(|| protocol("native replay WAL absent"))?;
        Ok(Self {
            ledger: PinnedCausalLedgerH0007::capture(store),
            owner: std::sync::Arc::downgrade(&store.causal_history_reservations1089),
            generation: store.generation,
            base: store.checkpoint.id(),
            head: store.durable_head,
            wal_root: wal.state().root,
            next_lsn: wal.state().next_lsn,
            next_effect: store.next_revision_effect_id,
            retry: super::retry_history::PinnedRetryH0008::capture(store),
            checkpoint_rows: match &store.checkpoint {
                super::CheckpointAuthority::Rowless { physical, .. } => {
                    Some(std::sync::Arc::downgrade(physical))
                }
                super::CheckpointAuthority::Full(_) => None,
            },
            registry: store.semantic_registry.clone(),
            compiler_policy: store.semantic_compiler_policy,
            single_file: store.is_single_file(),
            archive_owner: store.early_source687.clone(),
            previous_proof: store.replay_cut_h0001,
            carrier_pins: store.carrier_history_pins_h0018.clone(),
            fork_parent: store.fork_birth_parent845.clone(),
            recipes: store.physical_artifact_specs.clone(),
            cores: store.artifact_cores.clone(),
        })
    }

    fn certify_current(&self, store: &DurableRevisionStore) -> Result<(), DurabilityError> {
        self.ledger.certify_current(store)?;
        self.retry.certify_current(store)?;
        let wal = store
            .wal
            .native_ref()
            .ok_or_else(|| protocol("native replay WAL absent"))?;
        let same_rows = match (&self.checkpoint_rows, &store.checkpoint) {
            (Some(old), super::CheckpointAuthority::Rowless { physical, .. }) => {
                old.ptr_eq(&std::sync::Arc::downgrade(physical))
            }
            (None, super::CheckpointAuthority::Full(_)) => true,
            _ => false,
        };
        let same_archive = match (&self.archive_owner, &store.early_source687) {
            (Some(old), Some(current)) => old.shares_owner_h0009(current),
            (None, None) => true,
            _ => false,
        };
        if !self.owner.ptr_eq(&std::sync::Arc::downgrade(
            &store.causal_history_reservations1089,
        )) || self.generation != store.generation
            || self.base != store.checkpoint.id()
            || self.head != store.durable_head
            || self.wal_root != wal.state().root
            || self.next_lsn != wal.state().next_lsn
            || self.next_effect != store.next_revision_effect_id
            || !same_rows
            || !same_archive
            || self.previous_proof != store.replay_cut_h0001
            || !self
                .carrier_pins
                .shares_root_with(&store.carrier_history_pins_h0018)
            || self.fork_parent != store.fork_birth_parent845
            || self.compiler_policy != store.semantic_compiler_policy
            || self.single_file != store.is_single_file()
            || !store
                .semantic_registry
                .shares_validation_epoch(&self.registry.validation_epoch())
            || self.recipes != store.physical_artifact_specs
            || self.cores != store.artifact_cores
        {
            return Err(protocol(
                "verified replay cut is stale or belongs to another store",
            ));
        }
        Ok(())
    }
}

struct ReplayCutCandidateH0005 {
    head: RowlessRevisionCandidate,
    source: std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
    physical: DurablePhysicalCheckpointImage,
    causal: DurableCausalCheckpoint416,
    recipes: Vec<crate::DurablePhysicalArtifactSpec>,
    cores: Vec<crate::DurableArtifactCore>,
}

/// Private capability created only after independent replay and exact candidate comparison.
pub(super) struct VerifiedReplayPayload1167 {
    candidate: std::sync::Arc<ReplayCutCandidateH0005>,
    proof: ReplayCutAuthorityH0001,
}
impl VerifiedReplayPayload1167 {
    pub(super) fn certify_candidate(
        &self,
        head: &RowlessRevisionCandidate,
        source: &std::sync::Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: &DurablePhysicalCheckpointImage,
        causal: Option<&DurableCausalCheckpoint416>,
    ) -> Result<(), DurabilityError> {
        let candidate = self.candidate.as_ref();
        if !std::ptr::eq(head, &candidate.head)
            || !std::sync::Arc::ptr_eq(source, &candidate.source)
            || !std::ptr::eq(physical, &candidate.physical)
            || !causal.is_some_and(|image| std::ptr::eq(image, &candidate.causal))
        {
            return Err(protocol(
                "prepared replay payload is not the independently verified candidate",
            ));
        }
        super::publication_io_h0009::verified_payload_check1167();
        Ok(())
    }
}

/// One-shot process-local input. It owns a pin on the immutable source, not
/// a second persisted history owner or a reservation blocking writers.
#[must_use]
pub struct ReplayCutInputH0005 {
    stamp: ReplayCutStampH0005,
    current: super::recovery::ReplayReadSourceH0006,
    archive: Option<super::portable_history::EarlySourceArchive1028>,
    directory_stage: Option<super::directory_stage_h0010::DirectoryStageReservationH0010>,
    candidate: ReplayCutCandidateH0005,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReplayCutScratchDebtH0012 {
    pub active_reservations: u64,
    pub active_reserved_bytes: u64,
    pub reusable_tail_bytes: u64,
}

impl ReplayCutScratchDebtH0012 {
    /// One fresh stage may exceed the prior scratch allowance, up to the
    /// existing maximum generation size. Once it ceases to be reusable,
    /// rotate the checkpoint before making another fresh reservation.
    pub const MAX_PRIOR_RESERVED_BYTES1155: u64 = 256 * 1024 * 1024;
    pub const MAX_RESERVATIONS1155: u64 = 64;

    pub fn allows_fresh_reservation1155(&self) -> bool {
        self.active_reservations < Self::MAX_RESERVATIONS1155
            && self.active_reserved_bytes <= Self::MAX_PRIOR_RESERVED_BYTES1155
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplayCutWorkH0005 {
    pub archived_commits: u64,
    pub active_commits: u64,
    pub archive_frame_bytes_hashed: u64,
    pub active_wal_region_bytes: u64,
    pub native_replay_passes: u64,
    pub wal_read_bytes_h0006: u64,
    pub wal_read_calls_h0006: u64,
    pub single_file_section_read_bytes_h0006: u64,
    pub single_file_section_read_calls_h0006: u64,
    pub retry_entries_examined_h0008: u64,
    pub retry_effects_sealed_h0008: u64,
    pub metadata_logical_bytes_h0009: u64,
    pub metadata_plan_owned_bytes_h0009: u64,
    pub metadata_plan_segments_h0009: usize,
    pub single_file_checkpoint_preflight_bytes_h0009: u64,
    pub directory_staged_files_h0010: usize,
    pub single_file_staged_bytes_h0011: u64,
    pub single_file_reused_stage_h0012: bool,
    pub scratch_before_h0012: ReplayCutScratchDebtH0012,
    pub scratch_after_h0012: ReplayCutScratchDebtH0012,
}

/// An exact verified candidate bound to the original live store and WAL root.
/// Only successful independent replay constructs it; publication consumes it.
#[must_use]
pub struct VerifiedReplayCutH0005 {
    stamp: ReplayCutStampH0005,
    candidate: std::sync::Arc<ReplayCutCandidateH0005>,
    proof: ReplayCutAuthorityH0001,
    specs: Vec<DurableMaterializationSpec>,
    work: ReplayCutWorkH0005,
    prepared_retry: super::retry_history::PreparedRetryRetirementH0008,
    prepared_metadata: PreparedMetadataH0009,
    publication_io: Option<super::ReplayCutPublicationIoH0009>,
    retired_artifacts_h0010: Option<(
        Vec<crate::DurablePhysicalArtifactSpec>,
        Vec<crate::DurableArtifactCore>,
    )>,
    used: bool,
}

struct ReplayCutSeamH0005 {
    checkpoint: kernel_revision::Revision,
    physical: Option<DurablePhysicalCheckpointImage>,
    causal: Option<DurableCausalCheckpoint416>,
}

impl ReplayCutSeamH0005 {
    fn verify(&self, seam: &ReplayCutResultH0001) -> Result<(), DurabilityError> {
        if seam.head.id() != self.checkpoint.id()
            || seam.head.semantic_context() != self.checkpoint.semantic_context()
            || seam.head.clone_non_relation_state()
                != self.checkpoint.state().clone_non_relation_state()
            || Some(&seam.physical) != self.physical.as_ref()
            || Some(&seam.causal) != self.causal.as_ref()
        {
            return Err(protocol(
                "archived replay differs from the current checkpoint seam",
            ));
        }
        Ok(())
    }
}

impl VerifiedReplayCutH0005 {
    #[cfg(feature = "test-crash697")]
    pub fn test_verify_payload_binding1167(&self) {
        let c = self.candidate.as_ref();
        let w = self.prepared_metadata.verified_payload1167().unwrap();
        assert!(
            w.certify_candidate(&c.head, &c.source, &c.physical, Some(&c.causal))
                .is_ok()
        );
        assert!(
            w.certify_candidate(&c.head.clone(), &c.source, &c.physical, Some(&c.causal))
                .is_err()
        );
        assert!(
            w.certify_candidate(&c.head, &c.source, &c.physical.clone(), Some(&c.causal))
                .is_err()
        );
        assert!(
            w.certify_candidate(&c.head, &c.source, &c.physical, Some(&c.causal.clone()))
                .is_err()
        );
        assert!(
            w.certify_candidate(&c.head, &c.source, &c.physical, None)
                .is_err()
        );
    }
    pub fn work(&self) -> ReplayCutWorkH0005 {
        self.work
    }
    pub fn publication_io_h0009(&self) -> Option<super::ReplayCutPublicationIoH0009> {
        self.publication_io
    }
    pub fn stage_io_h0010(&self) -> Option<super::ReplayCutPublicationIoH0009> {
        self.prepared_metadata
            .directory_stage_h0010
            .as_ref()
            .map(|stage| stage.stage_io)
            .or_else(|| {
                self.prepared_metadata
                    .single_file_stage_h0011
                    .as_ref()
                    .and_then(|stage| stage.io)
            })
    }
    pub fn requires_single_file_stage_h0011(&self) -> bool {
        self.stamp.single_file
    }

    pub fn stage_single_file_h0011(&mut self) -> Result<(), DurabilityError> {
        self.stage_single_file_with_hook_h0011(&mut super::publication_protocol::NoStoreFault)
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_stage_single_file_crash_h0011(
        &mut self,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<(), DurabilityError> {
        self.stage_single_file_with_hook_h0011(
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn stage_single_file_with_hook_h0011(
        &mut self,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<(), DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0011_single_file_stage_unlocked");
        let io = super::publication_io_h0009::PublicationIoScopeH0009::start();
        let mut stage = self
            .prepared_metadata
            .single_file_stage_h0011
            .take()
            .ok_or_else(|| protocol("single-file stage not reserved"))?;
        if stage.io.is_some() {
            return Err(protocol("single-file stage already synchronized"));
        }
        super::single_file_backend::with_replay_stage_sections_h0011(
            &self.candidate.head,
            self.candidate.source.as_ref(),
            &self.prepared_metadata,
            |sections| {
                stage.stage.write(sections, &mut |point| {
                    hook.hit(
                        super::publication_protocol::StoreFaultPoint::SingleFileCheckpoint(point),
                    )
                })
            },
        )?;
        stage.io = Some(io.finish());
        #[cfg(feature = "test-crash697")]
        if std::env::var_os("CFMD_ALLOC_PHASES").is_some() {
            eprintln!("H0011_STAGE_IO {:?}", stage.io.expect("stage measured"));
        }
        self.prepared_metadata.single_file_stage_h0011 = Some(stage);
        Ok(())
    }
}

impl ReplayCutInputH0005 {
    /// Run a single trusted native replay over the admitted chain, observing the
    /// archived/active seam without resetting or replaying the prefix again.
    pub fn certify(
        self,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn super::recovery::PublishedNativeReplayEvidence557,
            Option<RevisionId>,
            &mut dyn FnMut(ReplayCutResultH0001) -> Result<(), DurabilityError>,
        ) -> Result<ReplayCutResultH0001, DurabilityError>,
    ) -> Result<VerifiedReplayCutH0005, DurabilityError> {
        self.certify_with_hook_h0010(replay, &mut super::publication_protocol::NoStoreFault)
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_certify_crash_h0010(
        self,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn super::recovery::PublishedNativeReplayEvidence557,
            Option<RevisionId>,
            &mut dyn FnMut(ReplayCutResultH0001) -> Result<(), DurabilityError>,
        ) -> Result<ReplayCutResultH0001, DurabilityError>,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<VerifiedReplayCutH0005, DurabilityError> {
        self.certify_with_hook_h0010(
            replay,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn certify_with_hook_h0010(
        self,
        replay: impl FnOnce(
            &HistoricalEpochMaterial,
            &dyn super::recovery::PublishedNativeReplayEvidence557,
            Option<RevisionId>,
            &mut dyn FnMut(ReplayCutResultH0001) -> Result<(), DurabilityError>,
        ) -> Result<ReplayCutResultH0001, DurabilityError>,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<VerifiedReplayCutH0005, DurabilityError> {
        let Self {
            stamp,
            current,
            archive,
            candidate,
            directory_stage,
        } = self;
        if archive.is_some()
            && !stamp.ledger.effects.values().all(|effect| {
                matches!(
                    effect.intent,
                    crate::domain::DurableTransactionIntent::RelationData { .. }
                )
            })
        {
            return Err(protocol(
                "replayed release requires an unencumbered native source cut",
            ));
        }
        let active_wal_bytes = current.wal_bytes();
        let (current, active_tail, wal_stats, section_stats) = current.read()?;
        let _phase = cfmd_allocator::AllocationPhase::start("h0005_replay_verify_unlocked");
        if archive
            .as_ref()
            .map(super::portable_history::EarlySourceArchive1028::frames)
            != current.metadata().early_source687.as_ref()
        {
            return Err(protocol(
                "published C687 differs from captured source owner",
            ));
        }
        let source_generation = current.generation();
        let active_commits = u64::try_from(current.recovery_scan().committed().len())
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        let mut work = ReplayCutWorkH0005 {
            archived_commits: 0,
            active_commits,
            archive_frame_bytes_hashed: 0,
            active_wal_region_bytes: active_wal_bytes,
            native_replay_passes: 1,
            wal_read_bytes_h0006: wal_stats.bytes,
            wal_read_calls_h0006: wal_stats.calls,
            single_file_section_read_bytes_h0006: section_stats.bytes,
            single_file_section_read_calls_h0006: section_stats.calls,
            retry_entries_examined_h0008: 0,
            retry_effects_sealed_h0008: 0,
            metadata_logical_bytes_h0009: 0,
            metadata_plan_owned_bytes_h0009: 0,
            metadata_plan_segments_h0009: 0,
            single_file_checkpoint_preflight_bytes_h0009: 0,
            directory_staged_files_h0010: 0,
            single_file_staged_bytes_h0011: 0,
            single_file_reused_stage_h0012: false,
            scratch_before_h0012: Default::default(),
            scratch_after_h0012: Default::default(),
        };
        let specs = current.materializations721().to_vec();
        let (archive, parent, source_tail, seam, ledger) = if let Some(archived) = archive {
            if archived.last_generation_h0003()? >= source_generation {
                return Err(protocol(
                    "archived replay generations do not join the current CFNA base",
                ));
            }
            let prefix = archived.composed_closure1034()?.into_material()?;
            if prefix.recovery_scan().durable_revision() != current.checkpoint().id()
                || prefix.materializations721() != current.materializations721()
            {
                return Err(protocol(
                    "archived replay generations do not join the current CFNA base",
                ));
            }
            let parent = replay_origin_parent_h0002(&prefix)?;
            let prefix_meta = prefix.metadata();
            let (floor, effects, frontiers) = super::causal_ledger::recover_revision_effect_state(
                prefix_meta.causal_coverage_root,
                prefix_meta.revision_effects.clone(),
                prefix_meta.revision_effect_frontiers.clone(),
                prefix.recovery_scan(),
            )?;
            let current_meta = current.metadata();
            if current_meta.causal_coverage_root != Some(floor)
                || effects != current_meta.revision_effects
                || frontiers != current_meta.revision_effect_frontiers
            {
                return Err(protocol(
                    "archived causal receipts differ from the published checkpoint seam",
                ));
            }
            // Extend the independently checked prefix ledger, not a second
            // reconstruction from its genesis. The live ledger is compared at publish.
            let ledger = super::causal_ledger::recover_revision_effect_state(
                Some(floor),
                effects,
                frontiers,
                current.recovery_scan(),
            )?;
            let mut digest = Sha256::new();
            digest.update(b"CFMD-H0002-C687-CFNA-CHAIN-v1\0");
            digest.update(source_generation.to_le_bytes());
            let frames = archived.frames().frames();
            digest.update((frames.len() as u64).to_le_bytes());
            for frame in frames {
                let len = frame.bytes().len() as u64;
                work.archive_frame_bytes_hashed = work
                    .archive_frame_bytes_hashed
                    .checked_add(len)
                    .ok_or(DurabilityError::PayloadTooLarge)?;
                digest.update(len.to_le_bytes());
                digest.update(frame.bytes());
            }
            digest.update(active_tail);
            work.archived_commits = u64::try_from(prefix.recovery_scan().committed().len())
                .map_err(|_| DurabilityError::PayloadTooLarge)?;
            let (combined, checkpoint, physical, causal) =
                prefix.append_replay_seam_h0005(current)?;
            (
                combined,
                parent,
                digest.finalize().into(),
                Some(ReplayCutSeamH0005 {
                    checkpoint,
                    physical,
                    causal,
                }),
                ledger,
            )
        } else {
            let parent = replay_origin_parent_h0002(&current)?;
            let original = current.metadata();
            let ledger = super::causal_ledger::recover_revision_effect_state(
                original.causal_coverage_root,
                original.revision_effects.clone(),
                original.revision_effect_frontiers.clone(),
                current.recovery_scan(),
            )?;
            (current, parent, active_tail, None, ledger)
        };
        let head = &candidate.head;
        let old = archive
            .causal_output_checkpoint416()
            .ok_or_else(|| protocol("replay cut lacks original causal source"))?;
        let base = archive.checkpoint().id();
        let semantic = archive.checkpoint().semantic_context().revision();
        let original = archive.metadata();
        let scan = archive.recovery_scan();
        let commits =
            u64::try_from(scan.committed().len()).map_err(|_| DurabilityError::PayloadTooLarge)?;
        if commits == 0
            || scan.durable_revision() != head.id()
            || base >= head.id()
            || !scan.unresolved_prepares().is_empty()
            || !scan.replication_authority_frames().is_empty()
            || original.materializations != specs
            || archive.checkpoint().semantic_context() != head.semantic_context()
            || work.archived_commits.checked_add(work.active_commits) != Some(commits)
        {
            return Err(protocol(
                "replay cut requires a contiguous unchanged-schema committed tail",
            ));
        }
        stamp.ledger.certify_exact(&ledger)?;
        let (floor, effects, frontiers) = &ledger;
        super::causal_ledger::validate_revision_effect_state(*floor, effects, frontiers)?;
        let receipts = archive.replay_evidence_from_ledger_h0005(scan, effects)?;
        let mut frontier = Sha256::new();
        frontier.update(b"CFMD-H0001-REPLAY-FRONTIER-v1\0");
        for revision in [base, head.id()] {
            let ids = frontiers
                .get(&revision)
                .ok_or_else(|| protocol("replay cut lacks source frontier"))?;
            frontier.update(revision.raw().to_le_bytes());
            frontier.update((ids.len() as u64).to_le_bytes());
            for id in ids {
                frontier.update(id.0.to_le_bytes());
            }
        }
        let mut seam = seam;
        let seam_revision = seam
            .as_ref()
            .map(|s| s.checkpoint.id())
            .filter(|r| *r != head.id());
        let replayed = replay(&archive, &receipts, seam_revision, &mut |observed| {
            seam.take()
                .ok_or_else(|| protocol("duplicate or unexpected replay seam"))?
                .verify(&observed)
        })?;
        if let Some(seam) = seam {
            if seam.checkpoint.id() != head.id() {
                return Err(protocol("independent replay omitted the checkpoint seam"));
            }
            seam.verify(&replayed)?;
        }
        if replayed.head.id() != head.id()
            || replayed.head.semantic_context() != head.semantic_context()
            || replayed.head.clone_non_relation_state() != head.clone_non_relation_state()
            || replayed.physical != candidate.physical
            || replayed.causal != candidate.causal
        {
            return Err(protocol(
                "proposed cut differs from independent committed replay",
            ));
        }
        replayed
            .causal
            .certify_required_coverage416(&candidate.physical, &specs, head.semantic_context())
            .map_err(protocol)?;
        let proof = ReplayCutAuthorityH0001 {
            partial: false,
            source_generation,
            source_revision: base,
            target_revision: head.id(),
            schema: semantic.schema,
            environment: semantic.environment,
            commits,
            source_image: image_commitment(old, &original.materializations, semantic)
                .map_err(protocol)?,
            source_tail,
            parent,
            frontier: frontier.finalize().into(),
            target_image: image_commitment(&replayed.causal, &specs, semantic).map_err(protocol)?,
            pin_roster1166: ReplayCutAuthorityH0001::pin_roster_commitment1166(&stamp.carrier_pins)
                .map_err(protocol)?,
        };
        let prepared_retry = stamp.retry.prepare_retirement(effects, *floor)?;
        work.retry_entries_examined_h0008 = prepared_retry.examined;
        work.retry_effects_sealed_h0008 = prepared_retry.sealed;
        let candidate = std::sync::Arc::new(candidate);
        let mut prepared_metadata =
            prepare_publication_h0009(&stamp, &candidate, &specs, proof, prepared_retry.root())?;
        if let Some(reservation) = directory_stage {
            let stage = reservation.stage(
                &candidate.head,
                candidate.source.as_ref(),
                &prepared_metadata,
                hook,
            )?;
            work.directory_staged_files_h0010 = stage.file_count();
            prepared_metadata.directory_stage_h0010 = Some(stage);
        }
        (
            work.metadata_logical_bytes_h0009,
            work.metadata_plan_owned_bytes_h0009,
            work.metadata_plan_segments_h0009,
        ) = prepared_metadata.work();
        work.single_file_checkpoint_preflight_bytes_h0009 =
            prepared_metadata.checkpoint_len.unwrap_or(0);
        Ok(VerifiedReplayCutH0005 {
            stamp,
            candidate,
            proof,
            specs,
            work,
            prepared_retry,
            prepared_metadata,
            publication_io: None,
            retired_artifacts_h0010: None,
            used: false,
        })
    }
}

fn prepare_publication_h0009(
    stamp: &ReplayCutStampH0005,
    candidate: &std::sync::Arc<ReplayCutCandidateH0005>,
    specs: &[DurableMaterializationSpec],
    proof: ReplayCutAuthorityH0001,
    retry_root: &crate::store::RetryTransactionsH0008,
) -> Result<PreparedMetadataH0009, DurabilityError> {
    let _phase = cfmd_allocator::AllocationPhase::start("h0009_publication_prepare_unlocked");
    let ReplayCutCandidateH0005 {
        head,
        source,
        physical,
        causal,
        recipes,
        cores,
    } = candidate.as_ref();
    if source.source_revision() != head.id()
        || source.semantic_context() != head.semantic_context()
        || physical.revision != head.id()
        || physical.schema_revision != head.semantic_context().schema.revision
    {
        return Err(protocol(
            "verified publication source does not bind exact head",
        ));
    }
    physical.validate().map_err(protocol)?;
    source.certify_lineage457()?;
    source.certify_physical_image457(physical)?;
    source.certify_artifact_cut458(recipes, cores)?;
    let (epoch, floor, retired) = stamp.retry.metadata_epoch_h0009();
    // The admitted unencumbered release contract excludes every optional
    // retention/freshness/migration owner. All nonempty fields are pinned by
    // the stamp or the independently verified candidate.
    let record = DurableStoreMetadata {
        external_freshness: None,
        current_idempotency_epoch: epoch,
        minimum_retry_epoch: floor,
        materializations: specs.to_vec(),
        semantic_compiler_policy: stamp.compiler_policy,
        physical_artifacts: if stamp.single_file {
            recipes.clone()
        } else {
            crate::descriptor::canonical_physical_artifact_specs(recipes)
        },
        artifact_cores: cores.clone(),
        migration_complements: Vec::new(),
        historical_epoch_anchors: Default::default(),
        carrier_history_pins_h0018: stamp.carrier_pins.clone(),
        committed_transactions: retry_root.clone(),
        retired_retry_keys744: retired,
        semantic_modules: stamp.registry.builtin_module_specs(),
        next_revision_effect_id: stamp.next_effect,
        causal_coverage_root: Some(head.id()),
        revision_effects: Default::default(),
        revision_effect_frontiers: [(head.id(), Default::default())].into_iter().collect(),
        checkpoint_realization: None,
        physical_checkpoint: Some(physical.clone()),
        causal_checkpoint416: Some(causal.clone()),
        checkpoint_adoptions568: Default::default(),
        historical_generation_capsule660: None,
        early_source687: None,
        retained_portable_checkpoint817: None,
        fork_birth_parent845: stamp.fork_parent.clone(),
        replay_cut_h0001: Some(proof),
    };
    let mut prepared = PreparedMetadataH0009::prepare(
        record,
        VerifiedReplayPayload1167 {
            candidate: candidate.clone(),
            proof,
        },
    )?;
    if stamp.single_file {
        RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            head.id(),
            head.semantic_context(),
            &stamp.registry,
            head.clone_non_relation_state(),
            &super::bootstrap::PinnedNativeRuleRows(source.as_ref()),
        )
        .map_err(|_| {
            protocol("native single-file rotation semantic checkpoint validation failed")
        })?;
        let receipts =
            crate::checkpoint::ReceiptIndex1074::new(&prepared.record().revision_effects)?;
        let mut len = 0u64;
        crate::checkpoint::stream_compact_native1074(
            head.id(),
            head.semantic_context(),
            head.non_relation_view(),
            source.as_ref(),
            &receipts,
            &mut |bytes| {
                len = len
                    .checked_add(bytes.len() as u64)
                    .ok_or(DurabilityError::PayloadTooLarge)?;
                Ok(())
            },
        )?;
        prepared.checkpoint_len = Some(len);
    }
    Ok(prepared)
}

impl DurableRevisionStore {
    /// Capture the existing immutable COW roots while the caller owns the store.
    pub fn pin_causal_history1239(&self) -> PinnedCausalLedgerH0007 {
        PinnedCausalLedgerH0007::capture(self)
    }

    /// Check that detached archive validation still belongs to the exact
    /// active COW ledger, not merely a coincidentally equal semantic HEAD.
    pub fn certify_pinned_causal_history1435(
        &self,
        pin: &PinnedCausalLedgerH0007,
    ) -> Result<(), DurabilityError> {
        pin.certify_current(self)
    }
}
