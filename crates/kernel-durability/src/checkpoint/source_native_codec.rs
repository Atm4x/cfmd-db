use std::collections::BTreeMap;
use std::io::Read;
use std::sync::Arc;

use kernel_model::{CarrierSemanticCoordinate, ModelNonRelationState};
use kernel_schema::SemanticContext;
use kernel_types::{RevisionId, SemanticId, StableRowHandle};

use crate::binary_codec::{BinarySource, ReadBinarySource};
use crate::runtime::DurabilityError;
use crate::store::{SourceIssuedCheckpointLineage457, SourceIssuedCheckpointRows};

use super::compact_native1074::{self, ReceiptIndex1074, VERSION1074};
use super::revision_codec::{CHECKPOINT_CODEC_VERSION, decode_context};
use super::semantic_codec::ordered_semantic_id;
use super::state_codec::{decode_non_relation_state, verify_non_relation_view1072};

fn reject(reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset: 0, reason }
}

/// The source-relative result of a checkpoint byte scan, not a self-issued
/// semantic revision or a durable COMMIT certificate. No relation rows are retained.
#[derive(Debug)]
pub struct SourceNativeCheckpointImage {
    pub revision: RevisionId,
    pub semantic_context: SemanticContext,
    pub non_relation_state: ModelNonRelationState,
    pub provenance: BTreeMap<SemanticId, Vec<SourceNativeOccurrence>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNativeOccurrence {
    pub source_revision: RevisionId,
    pub handle: StableRowHandle,
    pub coordinates: Arc<[CarrierSemanticCoordinate]>,
}

/// Verifies the canonical logical checkpoint against a separately pinned,
/// source-issued physical checkpoint. Values are consumed a cell at a time;
/// the maximum additional row-payload storage is one decoded cell, not N rows.
/// The caller must independently establish the physical source authority.

/// An independently scanned checkpoint whose complete Carrier lineage was
/// compared with the separately parsed bootstrap during the byte traversal.
/// A caller cannot construct this certificate from arbitrary birth vectors.
#[derive(Debug)]
pub struct SourceNativeBirthImage390 {
    revision: RevisionId,
    semantic_context: SemanticContext,
    non_relation_state: ModelNonRelationState,
    births: BTreeMap<SemanticId, Vec<RevisionId>>,
    /// Exact nonempty Carrier coordinates, reused from the independently
    /// parsed bootstrap after the second byte-for-byte lineage admission.
    /// Empty coordinates require no retained allocation.
    coordinates: BTreeMap<(SemanticId, StableRowHandle), Arc<[CarrierSemanticCoordinate]>>,
}

impl SourceNativeBirthImage390 {
    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.revision
    }
    pub fn into_parts(
        self,
    ) -> (
        RevisionId,
        SemanticContext,
        ModelNonRelationState,
        BTreeMap<SemanticId, Vec<RevisionId>>,
        BTreeMap<(SemanticId, StableRowHandle), Arc<[CarrierSemanticCoordinate]>>,
    ) {
        (
            self.revision,
            self.semantic_context,
            self.non_relation_state,
            self.births,
            self.coordinates,
        )
    }
}

/// Streaming admission without retaining checkpoint birth ranks; physical-only
/// uses this form when a separate origin index is not required.
#[derive(Debug)]
pub struct SourceNativeAdmissionImage390 {
    revision: RevisionId,
    semantic_context: SemanticContext,
}

impl SourceNativeAdmissionImage390 {
    pub fn into_binding(self) -> (RevisionId, SemanticContext) {
        (self.revision, self.semantic_context)
    }
    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.revision
    }
}

pub(super) struct SourceNativeScan390 {
    pub(super) revision: RevisionId,
    pub(super) semantic_context: SemanticContext,
    pub(super) non_relation_state: ModelNonRelationState,
    pub(super) provenance: BTreeMap<SemanticId, Vec<SourceNativeOccurrence>>,
    pub(super) births: BTreeMap<SemanticId, Vec<RevisionId>>,
}

pub fn decode_source_native_checkpoint(
    reader: &mut dyn Read,
    length: u64,
    source: &dyn SourceIssuedCheckpointRows,
) -> Result<SourceNativeCheckpointImage, DurabilityError> {
    decode_source_native_checkpoint1074(reader, length, source, None)
}

pub(crate) fn decode_source_native_checkpoint1074(
    reader: &mut dyn Read,
    length: u64,
    source: &dyn SourceIssuedCheckpointRows,
    receipts: Option<&ReceiptIndex1074<'_>>,
) -> Result<SourceNativeCheckpointImage, DurabilityError> {
    let scan =
        decode_source_native_checkpoint_core390(reader, length, source, None, false, receipts)?;
    Ok(SourceNativeCheckpointImage {
        revision: scan.revision,
        semantic_context: scan.semantic_context,
        non_relation_state: scan.non_relation_state,
        provenance: scan.provenance,
    })
}

/// Independently validate physical rows and handles while comparing complete
/// Carrier provenance in the stream; retain only the checkpoint birth function.
pub(crate) fn decode_source_native_checkpoint_births390(
    reader: &mut dyn Read,
    length: u64,
    source: &dyn SourceIssuedCheckpointRows,
    proposal: &CheckpointBootstrapProposal,
) -> Result<SourceNativeBirthImage390, DurabilityError> {
    decode_source_native_checkpoint_births1074(reader, length, source, proposal, None)
}

pub(crate) fn decode_source_native_checkpoint_births1074(
    reader: &mut dyn Read,
    length: u64,
    source: &dyn SourceIssuedCheckpointRows,
    proposal: &CheckpointBootstrapProposal,
    receipts: Option<&ReceiptIndex1074<'_>>,
) -> Result<SourceNativeBirthImage390, DurabilityError> {
    let scan = decode_source_native_checkpoint_core390(
        reader,
        length,
        source,
        Some(proposal),
        true,
        receipts,
    )?;
    let mut coordinates = BTreeMap::new();
    // The streaming scan has just compared these exact fields and keys with
    // the persisted bytes. Retain only nonempty coordinates, never row values.
    for (&relation, occurrences) in &proposal.provenance {
        for occurrence in occurrences {
            if !occurrence.coordinates.is_empty() {
                coordinates.insert(
                    (relation, occurrence.handle),
                    Arc::clone(&occurrence.coordinates),
                );
            }
        }
    }
    Ok(SourceNativeBirthImage390 {
        revision: scan.revision,
        semantic_context: scan.semantic_context,
        non_relation_state: scan.non_relation_state,
        births: scan.births,
        coordinates,
    })
}

/// Verify an independently parsed proposal against the physical source
/// without constructing either a full provenance image or birth ranks.
pub(crate) fn decode_source_native_checkpoint_admission390(
    reader: &mut dyn Read,
    length: u64,
    source: &dyn SourceIssuedCheckpointRows,
    proposal: &CheckpointBootstrapProposal,
) -> Result<SourceNativeAdmissionImage390, DurabilityError> {
    let scan = decode_source_native_checkpoint_core390(
        reader,
        length,
        source,
        Some(proposal),
        false,
        None,
    )?;
    Ok(SourceNativeAdmissionImage390 {
        revision: scan.revision,
        semantic_context: scan.semantic_context,
    })
}

/// The final writable scan reuses the already authenticated bootstrap ranks.
/// Compare the final issuer's complete lineage to those ranks, without retaining
/// a second provenance map or treating the initial Physical as self-certified.
pub(crate) fn decode_source_native_checkpoint_writable1029(
    reader: &mut dyn Read,
    length: u64,
    source: &dyn SourceIssuedCheckpointLineage457,
    proposal: &CheckpointBootstrapProposal,
) -> Result<(RevisionId, SemanticContext, ModelNonRelationState), DurabilityError> {
    decode_source_native_checkpoint_writable1074(reader, length, source, proposal, None)
}

pub(crate) fn decode_source_native_checkpoint_writable1074(
    reader: &mut dyn Read,
    length: u64,
    source: &dyn SourceIssuedCheckpointLineage457,
    proposal: &CheckpointBootstrapProposal,
    receipts: Option<&ReceiptIndex1074<'_>>,
) -> Result<(RevisionId, SemanticContext, ModelNonRelationState), DurabilityError> {
    let scan = decode_source_native_checkpoint_core390(
        reader,
        length,
        source,
        Some(proposal),
        false,
        receipts,
    )?;
    for definition in proposal.semantic_context.schema.relations() {
        let relation = definition.id;
        let count = proposal.cardinality(relation).unwrap_or(0);
        let ranks = proposal.provenance.get(&relation);
        let mut rank = 0usize;
        source.visit_carrier_lineage457(relation, &mut |handle, birth, coordinates| {
            if rank >= count {
                return Err(reject("writable native issuer has extra Carrier lineage"));
            }
            let matches = if let Some(ranks) = ranks {
                let expected = &ranks[rank];
                handle == expected.handle
                    && birth == expected.source_revision
                    && coordinates == expected.coordinates.as_ref()
            } else {
                handle
                    == (StableRowHandle {
                        slot: rank,
                        generation: 0,
                    })
                    && birth == proposal.revision
                    && coordinates.is_empty()
            };
            if !matches {
                return Err(reject(
                    "writable native issuer differs from admitted Carrier lineage",
                ));
            }
            rank += 1;
            Ok(())
        })?;
        if rank != count {
            return Err(reject(
                "writable native issuer lacks admitted Carrier lineage",
            ));
        }
    }
    Ok((
        scan.revision,
        scan.semantic_context,
        scan.non_relation_state,
    ))
}

fn decode_source_native_checkpoint_core390(
    reader: &mut dyn Read,
    length: u64,
    source: &dyn SourceIssuedCheckpointRows,
    proposal: Option<&CheckpointBootstrapProposal>,
    collect_births: bool,
    receipts: Option<&ReceiptIndex1074<'_>>,
) -> Result<SourceNativeScan390, DurabilityError> {
    let mut cursor = ReadBinarySource::new(reader, length);
    let version = cursor.u16().map_err(reject)?;
    if version != CHECKPOINT_CODEC_VERSION && version != VERSION1074 {
        return Err(reject("unsupported checkpoint codec version"));
    }
    let revision = RevisionId::new(cursor.u64().map_err(reject)?);
    let semantic_context = decode_context(&mut cursor, version.min(CHECKPOINT_CODEC_VERSION))?;
    if revision != source.source_revision() || &semantic_context != source.semantic_context() {
        return Err(reject("source-native checkpoint epoch/context mismatch"));
    }

    if let Some(proposal) = proposal {
        if proposal.revision != revision || proposal.semantic_context != semantic_context {
            return Err(reject("native checkpoint bootstrap epoch/context mismatch"));
        }
    }
    let state = match proposal.and_then(|proposal| proposal.non_relation_state.as_ref()) {
        Some(state) => {
            verify_non_relation_view1072(&mut cursor, state.view())?;
            state.clone()
        }
        None => decode_non_relation_state(&mut cursor)?.into_non_relation_state(),
    };
    if version == VERSION1074 {
        return compact_native1074::scan1074(
            &mut cursor,
            revision,
            semantic_context,
            state,
            source,
            proposal,
            collect_births,
            receipts.ok_or_else(|| {
                reject("compact native checkpoint requires pinned causal metadata")
            })?,
        );
    }
    let count = cursor.len().map_err(reject)?;
    let mut previous = None;
    let mut cardinalities = BTreeMap::<SemanticId, usize>::new();
    for _ in 0..count {
        let relation = ordered_semantic_id(
            &mut cursor,
            &mut previous,
            "model relations not strictly sorted",
        )?;
        if semantic_context.schema.relation(relation).is_none() {
            return Err(reject("source-native checkpoint has an undefined relation"));
        }
        let row_count = cursor.len().map_err(reject)?;
        let mut observed = 0usize;

        source.visit_occurrences(relation, &mut |_handle, physical_row| {
            if observed == row_count {
                return Err(reject(
                    "source-native checkpoint has extra physical occurrence",
                ));
            }
            cursor.validate_borrowed_row(physical_row).map_err(reject)?;
            observed += 1;
            Ok(())
        })?;
        if observed != row_count {
            return Err(reject(
                "source-native checkpoint missing physical occurrences",
            ));
        }
        cardinalities.insert(relation, observed);
    }

    if let Some(proposal) = proposal {
        if proposal.cardinalities != cardinalities {
            return Err(reject(
                "native checkpoint bootstrap relation cardinalities mismatch",
            ));
        }
    }
    let mut provenance = BTreeMap::new();
    let mut births = BTreeMap::new();
    let mut key_scratch = [0u8; 1024];
    let count = cursor.len().map_err(reject)?;
    let mut previous = None;
    for _ in 0..count {
        let relation = ordered_semantic_id(
            &mut cursor,
            &mut previous,
            "Carrier checkpoint relations not strictly sorted",
        )?;
        let expected = *cardinalities
            .get(&relation)
            .ok_or_else(|| reject("Carrier checkpoint relation lacks logical rows"))?;
        let rows = cursor.len().map_err(reject)?;
        if rows != expected {
            return Err(reject("Carrier checkpoint cardinality mismatch"));
        }
        let proposed_entries = if let Some(proposal) = proposal {
            let entries = proposal
                .provenance
                .get(&relation)
                .ok_or_else(|| reject("native checkpoint bootstrap missing Carrier relation"))?;
            if entries.len() != rows {
                return Err(reject(
                    "native checkpoint bootstrap Carrier cardinality mismatch",
                ));
            }
            Some(entries.as_slice())
        } else {
            None
        };
        let mut occurrences = Vec::with_capacity(if proposal.is_some() {
            0
        } else {
            rows.min(1024)
        });
        let mut rank_births = Vec::with_capacity(if collect_births { rows } else { 0 });
        let mut observed = 0usize;
        source.visit_handles(relation, &mut |handle| {
            if observed == rows {
                return Err(reject("Carrier checkpoint has extra physical handle"));
            }
            let source_revision = RevisionId::new(cursor.u64().map_err(reject)?);
            let slot = usize::try_from(cursor.u64().map_err(reject)?)
                .map_err(|_| reject("Carrier checkpoint slot overflow"))?;
            let generation = cursor.u64().map_err(reject)?;
            if (StableRowHandle { slot, generation }) != handle {
                return Err(reject("Carrier checkpoint source handle mismatch"));
            }
            if source_revision > revision && proposal.is_some() {
                return Err(reject(
                    "native checkpoint Carrier birth exceeds checkpoint epoch",
                ));
            }
            let comparison = proposed_entries.map(|entries| &entries[observed]);
            if let Some(expected) = comparison {
                if expected.source_revision != source_revision || expected.handle != handle {
                    return Err(reject(
                        "native checkpoint bootstrap Carrier identity mismatch",
                    ));
                }
            }
            let count = cursor.len().map_err(reject)?;
            if comparison.is_some_and(|expected| expected.coordinates.len() != count) {
                return Err(reject(
                    "native checkpoint bootstrap Gamma coordinate count mismatch",
                ));
            }
            let mut coordinates = Vec::with_capacity(if proposal.is_some() {
                0
            } else {
                count.min(1024)
            });
            let mut coordinates_seen = 0usize;
            for _ in 0..count {
                let coordinate = SemanticId::new(cursor.u128().map_err(reject)?);
                let equivalence = SemanticId::new(cursor.u128().map_err(reject)?);
                let key_len = cursor.len().map_err(reject)?;
                if let Some(expected) = comparison {
                    let reference = &expected.coordinates[coordinates_seen];
                    if reference.coordinate() != coordinate
                        || reference.equivalence() != equivalence
                        || reference.key().len() != key_len
                    {
                        return Err(reject(
                            "native checkpoint bootstrap Gamma coordinate mismatch",
                        ));
                    }
                    cursor
                        .validate_borrowed_bytes1072(reference.key(), &mut key_scratch)
                        .map_err(reject)?;
                } else {
                    let key = cursor.take_owned(key_len).map_err(reject)?;
                    coordinates.push(CarrierSemanticCoordinate::new(coordinate, equivalence, key));
                }
                coordinates_seen += 1;
            }
            if proposal.is_some() {
                if collect_births {
                    rank_births.push(source_revision);
                }
            } else {
                occurrences.push(SourceNativeOccurrence {
                    source_revision,
                    handle,
                    coordinates: Arc::from(coordinates),
                });
            }
            observed += 1;
            Ok(())
        })?;
        if observed != rows {
            return Err(reject("Carrier checkpoint missing physical handles"));
        }
        if proposal.is_some() {
            births.insert(relation, rank_births);
        } else {
            provenance.insert(relation, occurrences);
        }
    }
    if let Some(proposal) = proposal {
        if proposal.provenance.len() != births.len() {
            return Err(reject(
                "native checkpoint bootstrap Carrier relation set mismatch",
            ));
        }
    }
    for (relation, expected) in cardinalities {
        if provenance.contains_key(&relation) || births.contains_key(&relation) {
            continue;
        }
        let mut observed = 0usize;
        source.visit_handles(relation, &mut |handle| {
            if observed >= expected || handle.slot != observed || handle.generation != 0 {
                return Err(reject(
                    "unbound checkpoint source occurrence identity mismatch",
                ));
            }
            observed += 1;
            Ok(())
        })?;
        if observed != expected {
            return Err(reject(
                "unbound checkpoint physical handle cardinality mismatch",
            ));
        }
    }
    cursor.finish().map_err(reject)?;
    Ok(SourceNativeScan390 {
        revision,
        semantic_context,
        non_relation_state: state,
        provenance,
        births,
    })
}

/// CONT378: checkpoint-side *proposal*, not an independently certified root.
/// This parser is deliberately unable to issue a durable admission: callers
/// must verify the same authenticated checkpoint stream against the separately
/// recovered physical candidate before publishing it.
///
/// Retains relation cardinalities and exact Carrier provenance, never a
/// FiniteModel relation payload or an N-row handle array for explicit
/// relations. A pinned session may also retain its unadmitted non-relation model.
#[derive(Debug)]
pub struct CheckpointBootstrapProposal {
    pub(super) revision: RevisionId,
    pub(super) semantic_context: SemanticContext,
    pub(super) cardinalities: BTreeMap<SemanticId, usize>,
    pub(super) provenance: BTreeMap<SemanticId, Vec<SourceNativeOccurrence>>,
    // Only a pinned single-file session retains this unadmitted payload.
    // All subsequent scans compare exact canonical bytes before sharing it.
    pub(super) non_relation_state: Option<ModelNonRelationState>,
}

impl CheckpointBootstrapProposal {
    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.revision
    }
    #[must_use]
    pub fn semantic_context(&self) -> &SemanticContext {
        &self.semantic_context
    }
    #[must_use]
    pub fn relation_count(&self) -> usize {
        self.cardinalities.len()
    }
    #[must_use]
    pub fn cardinality(&self, relation: SemanticId) -> Option<usize> {
        self.cardinalities.get(&relation).copied()
    }
    #[must_use]
    pub fn provenance(&self) -> &BTreeMap<SemanticId, Vec<SourceNativeOccurrence>> {
        &self.provenance
    }
    /// Consume independently parsed lineage only after the caller has
    /// verified the same published checkpoint against its physical source.
    #[must_use]
    pub fn into_provenance389(self) -> BTreeMap<SemanticId, Vec<SourceNativeOccurrence>> {
        self.provenance
    }
    #[must_use]
    pub fn handle_at(&self, relation: SemanticId, position: usize) -> Option<StableRowHandle> {
        if position >= self.cardinality(relation)? {
            return None;
        }
        match self.provenance.get(&relation) {
            Some(entries) => entries.get(position).map(|entry| entry.handle),
            None => Some(StableRowHandle {
                slot: position,
                generation: 0,
            }),
        }
    }
}

/// First phase of a non-circular cold bootstrap. Reads and discards each
/// checkpoint cell after canonical decoding; only exact occurrence lineage is
/// retained. Must be called through the verified checkpoint-chunk framing.
/// The second phase re-scans against a *different* physical byte authority.
pub fn parse_unadmitted_checkpoint_bootstrap(
    reader: &mut dyn Read,
    length: u64,
) -> Result<CheckpointBootstrapProposal, DurabilityError> {
    parse_checkpoint_bootstrap1072(reader, length, false)
}

pub(crate) fn parse_checkpoint_bootstrap1072(
    reader: &mut dyn Read,
    length: u64,
    retain_model: bool,
) -> Result<CheckpointBootstrapProposal, DurabilityError> {
    parse_checkpoint_bootstrap1074(reader, length, retain_model, None)
}

pub(crate) fn parse_checkpoint_bootstrap1074(
    reader: &mut dyn Read,
    length: u64,
    retain_model: bool,
    receipts: Option<&ReceiptIndex1074<'_>>,
) -> Result<CheckpointBootstrapProposal, DurabilityError> {
    let mut cursor = ReadBinarySource::new(reader, length);
    let version = cursor.u16().map_err(reject)?;
    if version != CHECKPOINT_CODEC_VERSION && version != VERSION1074 {
        return Err(reject("unsupported checkpoint codec version"));
    }
    let revision = RevisionId::new(cursor.u64().map_err(reject)?);
    let semantic_context = decode_context(&mut cursor, version.min(CHECKPOINT_CODEC_VERSION))?;
    let non_relation_state = decode_non_relation_state(&mut cursor)?.into_non_relation_state();
    if version == VERSION1074 {
        return compact_native1074::bootstrap1074(
            &mut cursor,
            revision,
            semantic_context,
            non_relation_state,
            retain_model,
            receipts.ok_or_else(|| {
                reject("compact native checkpoint requires pinned causal metadata")
            })?,
        );
    }
    let relation_count = cursor.len().map_err(reject)?;
    let mut cardinalities = BTreeMap::new();
    let mut previous = None;
    for _ in 0..relation_count {
        let relation = ordered_semantic_id(
            &mut cursor,
            &mut previous,
            "model relations not strictly sorted",
        )?;
        if semantic_context.schema.relation(relation).is_none() {
            return Err(reject("checkpoint bootstrap has undefined relation"));
        }
        let rows = cursor.len().map_err(reject)?;
        for _ in 0..rows {
            let width = cursor.len().map_err(reject)?;
            for _ in 0..width {
                let _ = cursor.value(0).map_err(reject)?;
            }
        }
        cardinalities.insert(relation, rows);
    }
    let mut provenance = BTreeMap::new();
    let mut empty_coordinates: Option<Arc<[CarrierSemanticCoordinate]>> = None;
    let carrier_relations = cursor.len().map_err(reject)?;
    let mut previous = None;
    for _ in 0..carrier_relations {
        let relation = ordered_semantic_id(
            &mut cursor,
            &mut previous,
            "Carrier checkpoint relations not strictly sorted",
        )?;
        let expected = cardinalities
            .get(&relation)
            .copied()
            .ok_or_else(|| reject("Carrier checkpoint relation lacks logical rows"))?;
        let count = cursor.len().map_err(reject)?;
        if count != expected {
            return Err(reject("Carrier checkpoint cardinality mismatch"));
        }
        let mut occurrences = Vec::with_capacity(count.min(1024));
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..count {
            let source_revision = RevisionId::new(cursor.u64().map_err(reject)?);
            let slot = usize::try_from(cursor.u64().map_err(reject)?)
                .map_err(|_| reject("Carrier checkpoint slot overflow"))?;
            let generation = cursor.u64().map_err(reject)?;
            let handle = StableRowHandle { slot, generation };
            if source_revision > revision || !seen.insert(handle) {
                return Err(reject("checkpoint bootstrap invalid Carrier lineage"));
            }
            let coordinate_count = cursor.len().map_err(reject)?;
            let mut coordinates = Vec::with_capacity(coordinate_count.min(1024));
            for _ in 0..coordinate_count {
                let coordinate = SemanticId::new(cursor.u128().map_err(reject)?);
                let equivalence = SemanticId::new(cursor.u128().map_err(reject)?);
                let key_len = cursor.len().map_err(reject)?;
                let key = cursor.take_owned(key_len).map_err(reject)?;
                coordinates.push(CarrierSemanticCoordinate::new(coordinate, equivalence, key));
            }
            occurrences.push(SourceNativeOccurrence {
                source_revision,
                handle,
                coordinates: if coordinates.is_empty() {
                    Arc::clone(empty_coordinates.get_or_insert_with(|| Arc::from([])))
                } else {
                    Arc::from(coordinates)
                },
            });
        }
        provenance.insert(relation, occurrences);
    }
    cursor.finish().map_err(reject)?;
    Ok(CheckpointBootstrapProposal {
        revision,
        semantic_context,
        cardinalities,
        provenance,
        non_relation_state: retain_model.then_some(non_relation_state),
    })
}
