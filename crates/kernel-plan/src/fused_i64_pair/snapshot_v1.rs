//! Portable, schema-independent image of the specialized fused I64 Bag owner.
//! This is an image codec, not yet a crash-atomic WAL or a durable commit protocol.

use super::{Fifo, FusedI64PairRoot, Relation};
use crate::rnd_cont62_chunk_authority::{
    ChunkAuthority62, ChunkCodec, ExternalI64ChunkImage, ExternalI64PhysicalImage,
    ExternalI64SlotImage,
};
use crate::{PhysicalExecutionError, PhysicalRowId};
use kernel_persistent::PersistentOrdMap;
use kernel_types::{RevisionId, SemanticId, StableRowHandle};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, sync::Arc};

const MAGIC: &[u8; 8] = b"CFMDI64S";
const FORMAT_VERSION: u32 = 1;
const HEADER: usize = 8 + 4 + 8 + 32;

fn invalid() -> PhysicalExecutionError {
    PhysicalExecutionError::UnsupportedPhysicalPlan
}

struct Encoder(Vec<u8>);
impl Encoder {
    fn u8(&mut self, n: u8) {
        self.0.push(n);
    }
    fn u32(&mut self, n: u32) {
        self.0.extend(n.to_le_bytes());
    }
    fn u64(&mut self, n: u64) {
        self.0.extend(n.to_le_bytes());
    }
    fn u128(&mut self, n: u128) {
        self.0.extend(n.to_le_bytes());
    }
    fn i64(&mut self, n: i64) {
        self.0.extend(n.to_le_bytes());
    }
    fn usize(&mut self, n: usize) -> Result<(), PhysicalExecutionError> {
        self.u64(u64::try_from(n).map_err(|_| invalid())?);
        Ok(())
    }
}

struct Decoder<'a> {
    data: &'a [u8],
    at: usize,
}
impl<'a> Decoder<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }
    fn remaining(&self) -> usize {
        self.data.len() - self.at
    }
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], PhysicalExecutionError> {
        let end = self.at.checked_add(n).ok_or_else(invalid)?;
        let result = self.data.get(self.at..end).ok_or_else(invalid)?;
        self.at = end;
        Ok(result)
    }
    fn u8(&mut self) -> Result<u8, PhysicalExecutionError> {
        Ok(self.bytes(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, PhysicalExecutionError> {
        Ok(u32::from_le_bytes(
            self.bytes(4)?.try_into().map_err(|_| invalid())?,
        ))
    }
    fn u64(&mut self) -> Result<u64, PhysicalExecutionError> {
        Ok(u64::from_le_bytes(
            self.bytes(8)?.try_into().map_err(|_| invalid())?,
        ))
    }
    fn u128(&mut self) -> Result<u128, PhysicalExecutionError> {
        Ok(u128::from_le_bytes(
            self.bytes(16)?.try_into().map_err(|_| invalid())?,
        ))
    }
    fn i64(&mut self) -> Result<i64, PhysicalExecutionError> {
        Ok(i64::from_le_bytes(
            self.bytes(8)?.try_into().map_err(|_| invalid())?,
        ))
    }
    fn usize(&mut self) -> Result<usize, PhysicalExecutionError> {
        usize::try_from(self.u64()?).map_err(|_| invalid())
    }
    fn count(&mut self, min_bytes: usize) -> Result<usize, PhysicalExecutionError> {
        let n = self.usize()?;
        if n > self.remaining() / min_bytes {
            return Err(invalid());
        }
        Ok(n)
    }
    fn flag(&mut self) -> Result<bool, PhysicalExecutionError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(invalid()),
        }
    }
    fn codec(&mut self) -> Result<ChunkCodec, PhysicalExecutionError> {
        match self.u8()? {
            1 => Ok(ChunkCodec::RowMajorV1),
            2 => Ok(ChunkCodec::ColumnMajorV2),
            3 => Ok(ChunkCodec::TypedColumnsV3),
            _ => Err(invalid()),
        }
    }
}

fn codec(c: ChunkCodec) -> u8 {
    match c {
        ChunkCodec::RowMajorV1 => 1,
        ChunkCodec::ColumnMajorV2 => 2,
        ChunkCodec::TypedColumnsV3 => 3,
    }
}

fn physical_encode(
    out: &mut Encoder,
    physical: &ChunkAuthority62,
) -> Result<(), PhysicalExecutionError> {
    let image = physical.external_i64_image()?;
    out.usize(image.allocated)?;
    out.usize(image.live)?;
    out.u8(u8::from(image.append_order));
    out.u8(codec(image.default_codec));
    out.usize(image.chunks.len())?;
    for chunk in image.chunks {
        out.u8(codec(chunk.codec));
        out.usize(chunk.slots.len())?;
        for slot in chunk.slots {
            out.u64(slot.generation);
            out.u8(u8::from(slot.value.is_some()));
            if let Some(value) = slot.value {
                out.i64(value);
            }
        }
    }
    out.usize(image.free.len())?;
    for slot in image.free {
        out.usize(slot)?;
    }
    Ok(())
}

fn physical_decode(input: &mut Decoder<'_>) -> Result<ChunkAuthority62, PhysicalExecutionError> {
    let allocated = input.usize()?;
    let live = input.usize()?;
    let append_order = input.flag()?;
    let default_codec = input.codec()?;
    let count = input.count(10)?;
    let mut chunks = Vec::with_capacity(count);
    for _ in 0..count {
        let codec = input.codec()?;
        let slots_count = input.count(9)?;
        if slots_count > 32 {
            return Err(invalid());
        }
        let mut slots = Vec::with_capacity(slots_count);
        for _ in 0..slots_count {
            let generation = input.u64()?;
            let value = if input.flag()? {
                Some(input.i64()?)
            } else {
                None
            };
            slots.push(ExternalI64SlotImage { generation, value });
        }
        chunks.push(ExternalI64ChunkImage { codec, slots });
    }
    let free_count = input.count(8)?;
    let mut free = Vec::with_capacity(free_count);
    for _ in 0..free_count {
        free.push(input.usize()?);
    }
    ChunkAuthority62::recover_external_i64(ExternalI64PhysicalImage {
        chunks,
        free,
        allocated,
        live,
        append_order,
        default_codec,
    })
}

fn relation_encode(out: &mut Encoder, relation: &Relation) -> Result<(), PhysicalExecutionError> {
    out.u128(relation.relation.raw());
    out.usize(relation.next_slot)?;
    out.u8(u8::from(relation.compact_fifo));
    out.usize(relation.classes.len())?;
    for (key, fifo) in &relation.classes {
        out.i64(*key);
        out.usize(fifo.len())?;
        for handle in fifo.iter() {
            out.usize(handle.slot)?;
            out.u64(handle.generation);
        }
    }
    out.usize(relation.locations.len())?;
    for (handle, physical) in &relation.locations {
        out.usize(handle.slot)?;
        out.u64(handle.generation);
        out.usize(physical.slot)?;
        out.u64(physical.generation);
    }
    physical_encode(out, &relation.physical)
}

fn relation_decode(input: &mut Decoder<'_>) -> Result<Relation, PhysicalExecutionError> {
    let relation = SemanticId::new(input.u128()?);
    let next_slot = input.usize()?;
    let compact_fifo = input.flag()?;
    let class_count = input.count(16)?;
    let mut classes = Vec::with_capacity(class_count);
    let mut seen = BTreeSet::new();
    for _ in 0..class_count {
        let key = input.i64()?;
        if classes
            .last()
            .is_some_and(|(prev, _): &(i64, Fifo)| *prev >= key)
        {
            return Err(invalid());
        }
        let count = input.count(16)?;
        if count == 0 {
            return Err(invalid());
        }
        let mut handles = Vec::with_capacity(count);
        for _ in 0..count {
            let handle = StableRowHandle {
                slot: input.usize()?,
                generation: input.u64()?,
            };
            if handle.slot >= next_slot || !seen.insert(handle) {
                return Err(invalid());
            }
            handles.push(handle);
        }
        classes.push((key, Fifo::from_vec_with_policy(handles, compact_fifo)));
    }
    let count = input.count(32)?;
    if count != seen.len() {
        return Err(invalid());
    }
    let mut locations = Vec::with_capacity(count);
    let mut physical_ids = BTreeSet::new();
    for _ in 0..count {
        let handle = StableRowHandle {
            slot: input.usize()?,
            generation: input.u64()?,
        };
        let physical = PhysicalRowId {
            slot: input.usize()?,
            generation: input.u64()?,
        };
        if !seen.contains(&handle)
            || !physical_ids.insert(physical)
            || locations
                .last()
                .is_some_and(|(prev, _): &(StableRowHandle, PhysicalRowId)| *prev >= handle)
        {
            return Err(invalid());
        }
        locations.push((handle, physical));
    }
    let physical = physical_decode(input)?;
    if physical.live_count_for_snapshot() != count {
        return Err(invalid());
    }
    let locations = PersistentOrdMap::from_sorted_unique_owned(locations).ok_or_else(invalid)?;
    let classes = PersistentOrdMap::from_sorted_unique_owned(classes).ok_or_else(invalid)?;
    let recovered = Relation {
        relation,
        classes,
        locations,
        physical,
        next_slot,
        compact_fifo,
    };
    for (key, fifo) in &recovered.classes {
        for handle in fifo.iter() {
            if recovered.key(handle) != Some(*key) {
                return Err(invalid());
            }
        }
    }
    Ok(recovered)
}

impl FusedI64PairRoot {
    /// Encode an exact compact fused-root snapshot. `source_token` must be
    /// unique to a durable branch and issued by the caller's commit protocol;
    /// this codec does not perform fsync or durable compare-and-swap.
    pub fn encode_snapshot_v1(
        &self,
        source_token: u128,
    ) -> Result<Vec<u8>, PhysicalExecutionError> {
        let mut payload = Encoder(Vec::new());
        payload.u128(source_token);
        payload.u64(self.revision.raw());
        for relation in &self.relations {
            relation_encode(&mut payload, relation)?;
        }
        let digest = Sha256::digest(&payload.0);
        let mut frame = Encoder(Vec::with_capacity(HEADER + payload.0.len()));
        frame.0.extend_from_slice(MAGIC);
        frame.u32(FORMAT_VERSION);
        frame.usize(payload.0.len())?;
        frame.0.extend_from_slice(&digest);
        frame.0.extend_from_slice(&payload.0);
        Ok(frame.0)
    }

    /// Validate and reconstruct the *single* fused semantic/physical authority.
    /// Registered Gamma/AntiJoin are recomputed, never loaded as parallel state.
    pub fn decode_snapshot_v1(bytes: &[u8]) -> Result<(Arc<Self>, u128), PhysicalExecutionError> {
        if bytes.len() < HEADER {
            return Err(invalid());
        }
        let mut frame = Decoder::new(bytes);
        if frame.bytes(8)? != MAGIC || frame.u32()? != FORMAT_VERSION {
            return Err(invalid());
        }
        let length = frame.usize()?;
        let digest = frame.bytes(32)?;
        if length != frame.remaining() || Sha256::digest(frame.bytes(length)?).as_slice() != digest
        {
            return Err(invalid());
        }
        let mut payload = Decoder::new(&bytes[HEADER..]);
        let source_token = payload.u128()?;
        let revision = RevisionId::new(payload.u64()?);
        let left = relation_decode(&mut payload)?;
        let right = relation_decode(&mut payload)?;
        if payload.remaining() != 0 || left.relation == right.relation {
            return Err(invalid());
        }
        Ok((Self::from_installed(revision, left, right)?, source_token))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DirectChunkEncoding, FusedI64PairCell};
    use kernel_model::Value;
    use kernel_query::{RelType, RelationDelta, Row};
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};

    fn ty() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }
    fn rows(values: &[i64]) -> Vec<Row> {
        values.iter().map(|x| vec![Value::I64(*x)]).collect()
    }
    fn delta(removed: &[i64], inserted: &[i64]) -> RelationDelta {
        RelationDelta {
            removed: rows(removed),
            inserted: rows(inserted),
            result_type: ty(),
        }
    }
    fn initial() -> Arc<FusedI64PairRoot> {
        FusedI64PairRoot::install(
            RevisionId::new(0),
            [SemanticId::new(880), SemanticId::new(881)],
            [rows(&[0, 0, 0, 1, 2, 3, 4, 5, 6]), rows(&[0, 2, 2, 4, 6])],
        )
        .unwrap()
    }

    #[test]
    fn roundtrip_fifo_generations_freelist_mixed_codecs_and_exact_output() {
        let mut original = initial();
        let retained = Arc::clone(&original);
        let first = original
            .prepare(0, RevisionId::new(1), &delta(&[0, 1, 3], &[10]))
            .unwrap();
        original = first.successor;
        let next = original
            .prepare(1, RevisionId::new(2), &delta(&[2, 0], &[10, 12]))
            .unwrap();
        original = next.successor;
        let codecs = [
            DirectChunkEncoding::ColumnMajor,
            DirectChunkEncoding::RowMajor,
        ];
        for (side, codec) in codecs.into_iter().enumerate() {
            original = original
                .prepare_reencoding(side, 0, codec)
                .unwrap()
                .successor;
        }
        let snapshot = original.encode_snapshot_v1(0x0123_4567_89ab_cdef).unwrap();
        let (mut recovered, token) = FusedI64PairRoot::decode_snapshot_v1(&snapshot).unwrap();
        assert_eq!(token, 0x0123_4567_89ab_cdef);
        assert_eq!(recovered.encode_snapshot_v1(token).unwrap(), snapshot);
        assert_eq!(recovered.revision(), original.revision());
        assert_eq!(recovered.gamma_count(), original.gamma_count());
        assert_eq!(
            recovered.anti_rows().unwrap(),
            original.anti_rows().unwrap()
        );
        assert_eq!(retained.revision(), RevisionId::new(0));
        for i in 0..65 {
            let side = i % 2;
            let (removed, inserted) = if side == 0 {
                (vec![0], vec![0])
            } else {
                (vec![2], vec![2])
            };
            let d = delta(&removed, &inserted);
            let target = RevisionId::new(3 + i as u64);
            let a = original.prepare(side, target, &d).unwrap();
            let b = recovered.prepare(side, target, &d).unwrap();
            assert_eq!(
                a.project_registered_deltas(ty(), ty()).unwrap(),
                b.project_registered_deltas(ty(), ty()).unwrap()
            );
            original = a.successor;
            recovered = b.successor;
            assert_eq!(
                original.encode_snapshot_v1(token).unwrap(),
                recovered.encode_snapshot_v1(token).unwrap()
            );
        }
        let cell = FusedI64PairCell::new(Arc::clone(&recovered));
        let first = recovered
            .prepare(0, RevisionId::new(69), &delta(&[], &[77]))
            .unwrap();
        let sibling = recovered
            .prepare(0, RevisionId::new(69), &delta(&[], &[78]))
            .unwrap();
        cell.publish_registered(first, ty(), ty()).unwrap();
        assert!(cell.publish_registered(sibling, ty(), ty()).is_err());
    }

    #[test]
    fn rejects_truncated_corrupted_unknown_version_and_trailing_bytes() {
        let bytes = initial().encode_snapshot_v1(1).unwrap();
        for cut in [0, 1, 8, HEADER - 1, HEADER, bytes.len() - 1] {
            assert!(FusedI64PairRoot::decode_snapshot_v1(&bytes[..cut]).is_err());
        }
        for offset in [0, 8, 12, 20, HEADER, bytes.len() / 2, bytes.len() - 1] {
            let mut corrupt = bytes.clone();
            corrupt[offset] ^= 0x80;
            assert!(FusedI64PairRoot::decode_snapshot_v1(&corrupt).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(FusedI64PairRoot::decode_snapshot_v1(&trailing).is_err());
    }

    #[test]
    fn rejects_valid_checksum_but_inconsistent_physical_generation() {
        let mut bytes = initial().encode_snapshot_v1(777).unwrap();
        let idx = bytes.len() - 20;
        bytes[idx] ^= 0x01;
        let checksum = Sha256::digest(&bytes[HEADER..]);
        bytes[20..HEADER].copy_from_slice(&checksum);
        assert!(FusedI64PairRoot::decode_snapshot_v1(&bytes).is_err());
    }
}

#[cfg(test)]
mod benchmark {
    use super::*;
    use crate::FusedI64PairCell;
    use kernel_model::Value;
    use kernel_query::{RelType, RelationDelta, Row};
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use std::{hint::black_box, io::Write, time::Instant};

    fn ty() -> RelType {
        RelType {
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        }
    }
    fn row(k: i64) -> Row {
        vec![Value::I64(k)]
    }
    fn measured(
        source: &Arc<FusedI64PairRoot>,
        side: usize,
        change: &RelationDelta,
        persisted: bool,
    ) -> (u128, usize, usize) {
        let cell = FusedI64PairCell::new(Arc::clone(source));
        let began = Instant::now();
        let candidate = source.prepare(side, RevisionId::new(1), change).unwrap();
        let expected = candidate.project_registered_deltas(ty(), ty()).unwrap();
        let (successor, actual) = cell.publish_registered(candidate, ty(), ty()).unwrap();
        assert_eq!(expected, actual);
        let final_root = if persisted {
            let bytes = successor.encode_snapshot_v1(0xa11ce).unwrap();
            let (recovered, token) = FusedI64PairRoot::decode_snapshot_v1(&bytes).unwrap();
            assert_eq!(token, 0xa11ce);
            recovered
        } else {
            successor
        };
        let elapsed = began.elapsed().as_nanos();
        let gamma = final_root.gamma_count();
        let anti = final_root.anti_count();
        black_box(&final_root);
        (elapsed, usize::try_from(gamma).unwrap(), anti)
    }

    #[test]
    #[ignore = "CONT101 44 AB/BA complete in-memory prepare/output/CAS vs same prefix + image/recovery; release CPU0"]
    fn full_prefix_image_overhead_abba() {
        let path = std::env::var("CONT101_CSV").expect("CONT101_CSV must specify raw CSV path");
        let mut file = std::fs::File::create(path).unwrap();
        writeln!(file, "source,side,change,pair,order,base_ns,image_ns").unwrap();
        for n in [1000usize, 10000, 20000] {
            let root = FusedI64PairRoot::install(
                RevisionId::new(0),
                [SemanticId::new(42), SemanticId::new(43)],
                [
                    (0..n).map(|i| row(i as i64)).collect(),
                    (1..=n).map(|i| row(i as i64)).collect(),
                ],
            )
            .unwrap();
            for side in [0, 1] {
                for key_count in [0usize, 1, 8, 32, 128, 512] {
                    let inserted = if key_count == 0 { 1 } else { key_count };
                    let delta = RelationDelta {
                        removed: (1..=key_count).map(|i| row(i as i64)).collect(),
                        inserted: (0..inserted).map(|i| row(40000 + i as i64)).collect(),
                        result_type: ty(),
                    };
                    for pair in 0..44 {
                        let order = if pair % 2 == 0 { "AB" } else { "BA" };
                        let (base, image) = if pair % 2 == 0 {
                            (
                                measured(&root, side, &delta, false),
                                measured(&root, side, &delta, true),
                            )
                        } else {
                            let b = measured(&root, side, &delta, true);
                            (measured(&root, side, &delta, false), b)
                        };
                        assert_eq!(base.1, image.1);
                        assert_eq!(base.2, image.2);
                        writeln!(
                            file,
                            "{n},{side},{key_count},{pair},{order},{},{}",
                            base.0, image.0
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
}
