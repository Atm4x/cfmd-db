//! Operation-local canonical encoding plan. Native Physical frames stay owned
//! by the admitted image; directory pack boundaries survive the unlocked pass.
use crate::binary_codec::{BinarySink, StreamingBinarySink};
use crate::metadata::{self, DurableStoreMetadata};
use crate::runtime::{CodecError, DurabilityError};
use crate::single_file::SingleFileSectionSource;
use cfmd_allocator::MetadataAllocation;

type Buffer = Vec<u8, MetadataAllocation>;
const BUFFER_CHUNK: usize = 64 * 1024;

enum Segment {
    Bytes(Buffer),
    Immutable(Buffer),
    Physical(usize),
    Causal(usize),
}

struct PlanBuilder<'a> {
    record: &'a DurableStoreMetadata,
    parts: Vec<Segment, MetadataAllocation>,
    total: u64,
    copied: u64,
    physical: usize,
    causal: usize,
    failure: Option<CodecError>,
}

impl PlanBuilder<'_> {
    fn charge(&mut self, n: usize, copied: bool) -> Result<(), CodecError> {
        let n = u64::try_from(n).map_err(|_| CodecError::LengthOverflow)?;
        self.total = self
            .total
            .checked_add(n)
            .ok_or(CodecError::LengthOverflow)?;
        if copied {
            self.copied = self
                .copied
                .checked_add(n)
                .ok_or(CodecError::LengthOverflow)?;
        }
        Ok(())
    }
    fn part(&mut self, p: Segment) -> Result<(), CodecError> {
        self.parts
            .try_reserve(1)
            .map_err(|_| CodecError::LengthOverflow)?;
        self.parts.push(p);
        Ok(())
    }
    fn append(&mut self, mut bytes: &[u8]) -> Result<(), CodecError> {
        self.charge(bytes.len(), true)?;
        while !bytes.is_empty() {
            if !matches!(self.parts.last(), Some(Segment::Bytes(b)) if b.len() < BUFFER_CHUNK) {
                self.part(Segment::Bytes(Buffer::new_in(MetadataAllocation)))?;
            }
            let Some(Segment::Bytes(buf)) = self.parts.last_mut() else {
                unreachable!()
            };
            let n = (BUFFER_CHUNK - buf.len()).min(bytes.len());
            buf.try_reserve(n).map_err(|_| CodecError::LengthOverflow)?;
            buf.extend_from_slice(&bytes[..n]);
            bytes = &bytes[n..];
        }
        Ok(())
    }
    fn immutable(&mut self, bytes: &[u8]) -> Result<(), CodecError> {
        self.charge(bytes.len(), true)?;
        let mut buf = Buffer::new_in(MetadataAllocation);
        buf.try_reserve_exact(bytes.len())
            .map_err(|_| CodecError::LengthOverflow)?;
        buf.extend_from_slice(bytes);
        self.part(Segment::Immutable(buf))
    }
}

impl BinarySink for PlanBuilder<'_> {
    fn push(&mut self, byte: u8) {
        self.extend_from_slice(&[byte]);
    }
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        if self.failure.is_none() {
            self.failure = self.append(bytes).err();
        }
    }
    fn immutable_frame1031(&mut self, bytes: &[u8]) {
        if self.failure.is_none() {
            self.failure = self.immutable(bytes).err();
        }
    }
    fn historical_frame1034(&mut self, _frame: &crate::history_frames1034::HistoryFrame1034) {
        // A certified full-prefix release must not have an archive in its new root.
        self.failure = Some(CodecError::CollectionTooLarge);
    }
    fn physical_frame1031(&mut self, bytes: &[u8]) {
        if self.failure.is_some() {
            return;
        }
        self.failure = (|| {
            let image = self
                .record
                .causal_checkpoint416
                .as_ref()
                .and_then(|c| c.images.get(self.causal))
                .ok_or(CodecError::LengthOverflow)?;
            if !std::ptr::eq(bytes, image.bytes.as_slice()) {
                return Err(CodecError::LengthOverflow);
            }
            self.charge(bytes.len(), false)?;
            self.part(Segment::Causal(self.causal))?;
            self.causal += 1;
            Ok(())
        })()
        .err();
    }
    fn physical_image1032(
        &mut self,
        image: &crate::PhysicalImageBytes1032,
    ) -> Result<(), CodecError> {
        if let Some(e) = self.failure {
            return Err(e);
        }
        let relation = self
            .record
            .physical_checkpoint
            .as_ref()
            .and_then(|p| p.relations.get(self.physical))
            .ok_or(CodecError::LengthOverflow)?;
        if !std::ptr::eq(image, &relation.bytes) {
            return Err(CodecError::LengthOverflow);
        }
        self.charge(image.len(), false)?;
        self.part(Segment::Physical(self.physical))?;
        self.physical += 1;
        Ok(())
    }
}

/// Private one-shot encoding, only constructed after exact replay. Bytes for
/// physical/causal frames are addressed in its own immutable metadata record,
/// not flattened or copied into a second representation.
enum PreparedMetadataBinding1167 {
    Verified(super::replay_cut_h0001::VerifiedReplayPayload1167),
    #[cfg(test)]
    CodecFixture,
}

pub(super) struct PreparedMetadataH0009 {
    record: Option<DurableStoreMetadata>,
    binding1167: PreparedMetadataBinding1167,
    parts: Vec<Segment, MetadataAllocation>,
    total: u64,
    copied: u64,
    pub(super) checkpoint_len: Option<u64>,
    pub(super) directory_stage_h0010: Option<super::directory_stage_h0010::DirectoryStageH0010>,
    pub(super) single_file_stage_h0011:
        Option<super::single_file_backend::PinnedSingleFileStageH0011>,
}

impl PreparedMetadataH0009 {
    pub(super) fn prepare(
        record: DurableStoreMetadata,
        verified_payload1167: super::replay_cut_h0001::VerifiedReplayPayload1167,
    ) -> Result<Self, DurabilityError> {
        Self::prepare_bound1167(
            record,
            PreparedMetadataBinding1167::Verified(verified_payload1167),
        )
    }
    #[cfg(test)]
    pub(super) fn test_prepare_codec1167(
        record: DurableStoreMetadata,
    ) -> Result<Self, DurabilityError> {
        Self::prepare_bound1167(record, PreparedMetadataBinding1167::CodecFixture)
    }
    fn prepare_bound1167(
        record: DurableStoreMetadata,
        binding1167: PreparedMetadataBinding1167,
    ) -> Result<Self, DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0009_metadata_encode_unlocked");
        if record.early_source687.is_some()
            || record.historical_generation_capsule660.is_some()
            || record.retained_portable_checkpoint817.is_some()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "prepared replay metadata cannot retain historical source",
            });
        }
        let mut builder = PlanBuilder {
            record: &record,
            parts: Vec::new_in(MetadataAllocation),
            total: 0,
            copied: 0,
            physical: 0,
            causal: 0,
            failure: None,
        };
        metadata::encode_into(&mut builder, &record)?;
        if let Some(e) = builder.failure {
            return Err(e.into());
        }
        if builder.physical
            != record
                .physical_checkpoint
                .as_ref()
                .map_or(0, |p| p.relations.len())
            || builder.causal
                != record
                    .causal_checkpoint416
                    .as_ref()
                    .map_or(0, |c| c.images.len())
        {
            return Err(CodecError::LengthOverflow.into());
        }
        let PlanBuilder {
            parts,
            total,
            copied,
            ..
        } = builder;
        Ok(Self {
            record: Some(record),
            binding1167,
            parts,
            total,
            copied,
            checkpoint_len: None,
            directory_stage_h0010: None,
            single_file_stage_h0011: None,
        })
    }
    pub(super) fn verified_payload1167(
        &self,
    ) -> Result<&super::replay_cut_h0001::VerifiedReplayPayload1167, DurabilityError> {
        match &self.binding1167 {
            PreparedMetadataBinding1167::Verified(witness) => Ok(witness),
            #[cfg(test)]
            PreparedMetadataBinding1167::CodecFixture => Err(DurabilityError::Protocol {
                offset: 0,
                reason: "codec fixture cannot publish a verified replay cut",
            }),
        }
    }
    pub(super) fn record(&self) -> &DurableStoreMetadata {
        self.record.as_ref().expect("unconsumed metadata plan")
    }
    pub(super) fn take_record(&mut self) -> DurableStoreMetadata {
        self.record.take().expect("unconsumed metadata plan")
    }
    pub(super) fn work(&self) -> (u64, u64, usize) {
        (self.total, self.copied, self.parts.len())
    }
    pub(super) fn emit_into(&self, sink: &mut impl BinarySink) -> Result<(), CodecError> {
        let record = self.record();
        for part in &self.parts {
            match part {
                Segment::Bytes(bytes) => sink.extend_from_slice(bytes),
                Segment::Immutable(bytes) => sink.immutable_frame1031(bytes),
                Segment::Physical(index) => sink.physical_image1032(
                    &record
                        .physical_checkpoint
                        .as_ref()
                        .expect("physical plan")
                        .relations[*index]
                        .bytes,
                )?,
                Segment::Causal(index) => sink.physical_frame1031(
                    &record
                        .causal_checkpoint416
                        .as_ref()
                        .expect("causal plan")
                        .images[*index]
                        .bytes,
                ),
            }
        }
        Ok(())
    }
}

impl SingleFileSectionSource for PreparedMetadataH0009 {
    fn plaintext_len(&self) -> Result<u64, DurabilityError> {
        Ok(self.total)
    }
    fn write_to(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        let mut sink = StreamingBinarySink::new(emit);
        self.emit_into(&mut sink)?;
        sink.finish()
    }
}

/// Cached size for a source-native section whose immutable source is pinned.
/// Avoids the second complete canonical encoding just to calculate layout.
pub(super) struct KnownLengthSectionH0009<'a> {
    pub(super) source: &'a dyn SingleFileSectionSource,
    pub(super) len: u64,
}
impl SingleFileSectionSource for KnownLengthSectionH0009<'_> {
    fn plaintext_len(&self) -> Result<u64, DurabilityError> {
        Ok(self.len)
    }
    fn write_to(
        &self,
        emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        self.source.write_to(emit)
    }
}
