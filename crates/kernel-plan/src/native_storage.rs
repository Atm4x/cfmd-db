include!("native_storage/layout.rs");
include!("native_storage/column.rs");
include!("native_storage/relation.rs");
include!("native_storage/installed_relation.rs");
include!("native_storage/physical_cursor.rs");
include!("native_storage/derived_artifact.rs");

#[cfg(test)]
mod rnd_cont26_segmented_native {
    include!("native_storage/segmented_native_rnd.rs");
}

// CONT27 R&D only: physical-ID owned typed slot payload + direct typed scans.
// No Γ/canonical encoding. Test-only until all production native types and durability are proved.
#[cfg(test)]
mod rnd_cont27_slot_typed {
    include!("native_storage/direct_id_typed_rnd.rs");
}

// CONT29 isolated single-COW-page physical row authority; test-only.
#[cfg(test)]
mod rnd_cont29_unified_page {
    include!("native_storage/unified_page_rnd.rs");
}

mod physical_page_directory121 {
    include!("native_storage/physical_page_directory121.rs");
}

mod physical_row_reader125 {
    include!("native_storage/physical_row_reader125.rs");
}

// Source-native immutable physical owner; old test oracles remain behind cfg(test).
mod rnd_cont62_chunk_authority {
    include!("native_storage/chunk_authority_cont62_rnd.rs");
}

#[cfg(test)]
mod rnd125_authenticated_lazy_row_tests {
    use super::*;
    use super::rnd_cont62_chunk_authority::{ChunkAuthority62, ChunkCodec, PhysicalShape63};
    use super::physical_row_reader125::read_pinned_physical_row125;

    #[test]
    fn persisted_cow_root_resolves_exact_generation_without_full_hydration() {
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64],
            (0..8192).map(|x| vec![Value::I64(x)]),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let mut file = std::io::Cursor::new(Vec::new());
        let old_root = source.persist_authenticated_physical_pages124(None, &mut file).unwrap();
        let old_id = PhysicalRowId { slot: 7, generation: 0 };
        let next = source.apply(source.plan(&[old_id], &[vec![Value::I64(99_999)]]).unwrap()).unwrap();
        let new_root = next.persist_authenticated_physical_pages124(Some((&source, old_root)), &mut file).unwrap();
        let new_id = PhysicalRowId { slot: 7, generation: 1 };
        assert_eq!(read_pinned_physical_row125(&mut file, old_root, old_id).unwrap(), Some(vec![Value::I64(7)]));
        assert_eq!(read_pinned_physical_row125(&mut file, new_root, old_id).unwrap(), None);
        assert_eq!(read_pinned_physical_row125(&mut file, new_root, new_id).unwrap(), Some(vec![Value::I64(99_999)]));
        assert_eq!(read_pinned_physical_row125(&mut file, new_root, PhysicalRowId { slot: 4096, generation: 0 }).unwrap(), Some(vec![Value::I64(4096)]));
        assert_eq!(read_pinned_physical_row125(&mut file, new_root, PhysicalRowId { slot: 90_000, generation: 0 }).unwrap(), None);
    }
}

#[cfg(test)]
mod rnd125_hostile_lazy_physical_read_tests {
    use super::*;
    use super::physical_row_reader125::PinnedPhysicalPageView125;
    use super::rnd_cont62_chunk_authority::{ChunkAuthority62, ChunkCodec, PhysicalShape63};

    #[test]
    fn lazy_reader_rejects_corrupted_payload_and_never_rolls_back() {
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64, PhysicalShape63::Text],
            (0..130).map(|n| vec![Value::I64(n), Value::Text(format!("row-{n}").into())]),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let mut disk = std::io::Cursor::new(Vec::new());
        let old = source.persist_authenticated_physical_pages124(None, &mut disk).unwrap();
        let stale = PhysicalRowId { slot: 80, generation: 0 };
        let next = source.apply(source.plan(&[stale], &[vec![Value::I64(999), Value::Text("changed".into())]]).unwrap()).unwrap();
        let head = next.persist_authenticated_physical_pages124(Some((&source, old)), &mut disk).unwrap();
        let updated = PhysicalRowId { slot: 80, generation: 1 };
        let mut view = PinnedPhysicalPageView125::open(&mut disk, head).unwrap();
        assert_eq!(view.live_count(), 130);
        assert_eq!(view.row(stale).unwrap(), None);
        assert_eq!(view.row(updated).unwrap(), Some(vec![Value::I64(999), Value::Text("changed".into())]));
        assert_eq!(view.row(PhysicalRowId { slot: 0, generation: 0 }).unwrap(), Some(vec![Value::I64(0), Value::Text("row-0".into())]));
        drop(view);
        let preserved = super::physical_row_reader125::read_pinned_physical_row125(&mut disk, old, stale).unwrap();
        assert_eq!(preserved, Some(vec![Value::I64(80), Value::Text("row-80".into())]));
        let bytes = disk.get_mut();
        let magic = b"CFMD/PAYLOAD/124";
        let location = bytes.windows(magic.len()).enumerate()
            .filter(|(at, entry)| *entry == magic && bytes.get(*at + 16) == Some(&2)
                && bytes.get(*at + 17..*at + 25) == Some(&2_u64.to_le_bytes()[..]))
            .map(|(at, _)| at).last().unwrap();
        assert!(bytes.len() > location + 30);
        bytes[location + 30] ^= 0x80;
        assert!(super::physical_row_reader125::read_pinned_physical_row125(&mut disk, head, updated).is_err());
    }

    #[test]
    fn lazy_reader_tombstone_and_empty_relation_reject_stale_ids() {
        let empty = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64], Vec::<kernel_query::Row>::new(), ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let mut disk = std::io::Cursor::new(Vec::new());
        let empty_root = empty.persist_authenticated_physical_pages124(None, &mut disk).unwrap();
        let mut pinned = PinnedPhysicalPageView125::open(&mut disk, empty_root).unwrap();
        assert_eq!(pinned.live_count(), 0);
        assert_eq!(pinned.row(PhysicalRowId { slot: 0, generation: 0 }).unwrap(), None);
        drop(pinned);
        let one = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64], vec![vec![Value::I64(77)]], ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let head = one.persist_authenticated_physical_pages124(None, &mut disk).unwrap();
        let tombstone = one.apply(one.plan(&[PhysicalRowId { slot: 0, generation: 0 }], &[]).unwrap()).unwrap();
        let latest = tombstone.persist_authenticated_physical_pages124(Some((&one, head)), &mut disk).unwrap();
        assert_eq!(super::physical_row_reader125::read_pinned_physical_row125(
            &mut disk, latest, PhysicalRowId { slot: 0, generation: 0 },
        ).unwrap(), None);
    }
}

#[cfg(test)]
mod rnd126_toggle_physical_end_to_end {
    use super::*;
    use super::physical_page_directory121::{
        PhysicalDirectoryAnchor122, PhysicalPayloadRootAnchor124,
    };
    use super::physical_row_reader125::read_pinned_physical_row125;
    use super::rnd_cont62_chunk_authority::{ChunkAuthority62, ChunkCodec, DirectPhysicalCheckpoint121, PhysicalShape63};
    use std::fs::{self, OpenOptions};
    use std::io::{Read, Seek, SeekFrom, Write};
    use std::time::Instant;

    fn elapsed_ms(start: Instant) -> f64 { start.elapsed().as_secs_f64() * 1000.0 }

    const ROOT_RECEIPT_BYTES127: usize = 88;

    fn write_anchor(file: &mut std::fs::File, root: PhysicalPayloadRootAnchor124) {
        use sha2::{Digest, Sha256};
        let length = file.metadata().unwrap().len();
        assert_eq!(length % ROOT_RECEIPT_BYTES127 as u64, 0, "torn root receipt");
        let sequence = length / ROOT_RECEIPT_BYTES127 as u64;
        let mut record = Vec::with_capacity(ROOT_RECEIPT_BYTES127);
        record.extend_from_slice(b"CFMDHD27");
        record.extend_from_slice(&sequence.to_le_bytes());
        record.extend_from_slice(&root.directory.offset.to_le_bytes());
        record.extend_from_slice(&root.directory.digest);
        let checksum = Sha256::digest(&record);
        record.extend_from_slice(&checksum);
        assert_eq!(record.len(), ROOT_RECEIPT_BYTES127);
        file.seek(SeekFrom::End(0)).unwrap();
        file.write_all(&record).unwrap();
        file.sync_all().unwrap();
    }

    fn read_anchor(file: &mut std::fs::File) -> std::io::Result<PhysicalPayloadRootAnchor124> {
        use sha2::{Digest, Sha256};
        use std::io::{Error, ErrorKind};
        let corrupt = || Error::new(ErrorKind::InvalidData, "invalid latest root receipt");
        let len = file.metadata()?.len();
        if len < ROOT_RECEIPT_BYTES127 as u64 || len % ROOT_RECEIPT_BYTES127 as u64 != 0 {
            return Err(corrupt());
        }
        file.seek(SeekFrom::End(-(ROOT_RECEIPT_BYTES127 as i64)))?;
        let mut record = [0_u8; ROOT_RECEIPT_BYTES127];
        file.read_exact(&mut record)?;
        if &record[..8] != b"CFMDHD27"
            || record[8..16] != ((len / ROOT_RECEIPT_BYTES127 as u64) - 1).to_le_bytes()
            || Sha256::digest(&record[..56]).as_slice() != &record[56..]
        {
            return Err(corrupt());
        }
        let offset = u64::from_le_bytes(record[16..24].try_into().map_err(|_| corrupt())?);
        let mut digest = [0_u8; 32];
        digest.copy_from_slice(&record[24..56]);
        Ok(PhysicalPayloadRootAnchor124 {
            directory: PhysicalDirectoryAnchor122 { offset, digest },
        })
    }

    fn append_unified_root128(file: &mut std::fs::File, root: PhysicalPayloadRootAnchor124, sequence: u64) {
        use sha2::{Digest, Sha256};
        let mut record = Vec::with_capacity(ROOT_RECEIPT_BYTES127);
        record.extend_from_slice(b"CFMDHD28");
        record.extend_from_slice(&sequence.to_le_bytes());
        record.extend_from_slice(&root.directory.offset.to_le_bytes());
        record.extend_from_slice(&root.directory.digest);
        record.extend_from_slice(&Sha256::digest(&record));
        assert_eq!(record.len(), ROOT_RECEIPT_BYTES127);
        file.seek(SeekFrom::End(0)).unwrap();
        file.write_all(&record).unwrap();
        file.sync_all().unwrap();
    }

    fn read_unified_root128(file: &mut std::fs::File, expected_sequence: Option<u64>)
        -> std::io::Result<(PhysicalPayloadRootAnchor124, u64)>
    {
        use sha2::{Digest, Sha256};
        use std::io::{Error, ErrorKind};
        let corrupt = || Error::new(ErrorKind::InvalidData, "invalid latest physical root receipt");
        let len = file.metadata()?.len();
        if len < ROOT_RECEIPT_BYTES127 as u64 { return Err(corrupt()); }
        let receipt_start = len - ROOT_RECEIPT_BYTES127 as u64;
        file.seek(SeekFrom::Start(receipt_start))?;
        let mut record = [0u8; ROOT_RECEIPT_BYTES127];
        file.read_exact(&mut record)?;
        let sequence = u64::from_le_bytes(record[8..16].try_into().map_err(|_| corrupt())?);
        let offset = u64::from_le_bytes(record[16..24].try_into().map_err(|_| corrupt())?);
        if &record[..8] != b"CFMDHD28" || expected_sequence.is_some_and(|expected| expected != sequence)
            || offset >= receipt_start || Sha256::digest(&record[..56]).as_slice() != &record[56..]
        { return Err(corrupt()); }
        let mut digest = [0_u8; 32];
        digest.copy_from_slice(&record[24..56]);
        Ok((PhysicalPayloadRootAnchor124 { directory: PhysicalDirectoryAnchor122 { offset, digest } }, sequence))
    }


    // R&D-129 physical-only PREPARE frontier. This is NOT an authoritative semantic WAL:
    // it authenticates the source receipt but cannot prove that a missing target
    // COMMIT had never been acknowledged without an external monotonic frontier.
    const ROOT_PREPARE_BYTES129: usize = 96;

    #[derive(Debug, PartialEq, Eq)]
    enum RootRecoveryState129 {
        Clean,
        PreparedTail { truncate_at: u64, tail_bytes: u64 },
    }

    fn root_invalid129(message: &'static str) -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::InvalidData, message)
    }

    fn append_prepare129(file: &mut std::fs::File, sequence: u64,
        source: PhysicalPayloadRootAnchor124) -> std::io::Result<()> {
        use sha2::{Digest, Sha256};
        let source_sequence = sequence.checked_sub(1)
            .ok_or_else(|| root_invalid129("prepare sequence must be positive"))?;
        let (current, last_seq) = read_unified_root128(file, Some(source_sequence))?;
        if source != current || last_seq.checked_add(1) != Some(sequence) {
            return Err(root_invalid129("prepare source revision does not match latest root"));
        }
        let source_end = file.metadata()?.len();
        let mut record = Vec::with_capacity(ROOT_PREPARE_BYTES129);
        record.extend_from_slice(b"CFMDPR29");
        record.extend_from_slice(&sequence.to_le_bytes());
        record.extend_from_slice(&(source_end - ROOT_RECEIPT_BYTES127 as u64).to_le_bytes());
        record.extend_from_slice(&source.directory.offset.to_le_bytes());
        record.extend_from_slice(&source.directory.digest);
        record.extend_from_slice(&Sha256::digest(&record));
        assert_eq!(record.len(), ROOT_PREPARE_BYTES129);
        file.seek(SeekFrom::End(0))?;
        file.write_all(&record)?;
        // Do not sync PREPARE in the fast path; the COMMIT receipt and page data
        // reach the persistence barrier together (R&D-128).
        Ok(())
    }

    fn read_receipt_at129(file: &mut std::fs::File, at: u64)
        -> std::io::Result<Option<(PhysicalPayloadRootAnchor124, u64)>> {
        use sha2::{Digest, Sha256};
        let size = file.metadata()?.len();
        if at > size || size - at < ROOT_RECEIPT_BYTES127 as u64 { return Ok(None); }
        file.seek(SeekFrom::Start(at))?;
        let mut bytes = [0u8; ROOT_RECEIPT_BYTES127];
        file.read_exact(&mut bytes)?;
        if &bytes[..8] != b"CFMDHD28" || Sha256::digest(&bytes[..56]).as_slice() != &bytes[56..] {
            return Ok(None);
        }
        let seq = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        let offset = u64::from_le_bytes(bytes[16..24].try_into().unwrap());
        if offset >= at { return Ok(None); }
        let mut digest = [0u8; 32];
        digest.copy_from_slice(&bytes[24..56]);
        Ok(Some((PhysicalPayloadRootAnchor124 {
            directory: PhysicalDirectoryAnchor122 { offset, digest }
        }, seq)))
    }

    // Clean case is O(1). Incomplete tails are exceptional; slow backward scan
    // is intentionally recovery-only and verifies the exact PREPARE frontier.
    fn recover_single_file_root129(file: &mut std::fs::File, min_acknowledged_sequence: Option<u64>)
        -> std::io::Result<(PhysicalPayloadRootAnchor124, u64, RootRecoveryState129)> {
        use sha2::{Digest, Sha256};
        let size = file.metadata()?.len();
        if size < ROOT_RECEIPT_BYTES127 as u64 {
            return Err(root_invalid129("missing committed physical root"));
        }
        if let Ok((root, sequence)) = read_unified_root128(file, None) {
            if min_acknowledged_sequence.is_some_and(|min| sequence < min) {
                return Err(root_invalid129("root below acknowledged WAL frontier"));
            }
            return Ok((root, sequence, RootRecoveryState129::Clean));
        }
        // A fully present latest receipt with damaged checksum must not silently
        // roll back to a valid predecessor. This is only one class of corruption;
        // without external acknowledged frontier arbitrary destruction of the
        // last COMMIT remains observationally ambiguous.
        file.seek(SeekFrom::End(-(ROOT_RECEIPT_BYTES127 as i64)))?;
        let mut last = [0u8; ROOT_RECEIPT_BYTES127];
        file.read_exact(&mut last)?;
        if &last[..8] == b"CFMDHD28" {
            return Err(root_invalid129("corrupt latest COMMIT receipt"));
        }
        // A bounded-block reverse scan avoids loading the file into RAM.
        let mut position = size;
        let mut nearest: Option<(u64, PhysicalPayloadRootAnchor124, u64)> = None;
        while position > 0 {
            let start = position.saturating_sub(65536);
            file.seek(SeekFrom::Start(start))?;
            let mut chunk = vec![0u8; (position - start) as usize];
            file.read_exact(&mut chunk)?;
            for i in (0..chunk.len()).rev() {
                if chunk[i] != b'C' || !chunk[i..].starts_with(b"CFMDHD28") { continue; }
                let at = start + i as u64;
                if let Some((root, seq)) = read_receipt_at129(file, at)? {
                    nearest = Some((at, root, seq));
                    break;
                }
            }
            if nearest.is_some() { break; }
            // Overlap 7 bytes to handle magic at a block boundary.
            position = if start == 0 { 0 } else { start + 7 };
        }
        let (receipt_at, root, seq) = nearest.ok_or_else(|| root_invalid129("no verified prior COMMIT"))?;
        if min_acknowledged_sequence.is_some_and(|min| seq < min) {
            return Err(root_invalid129("uncommitted tail crosses acknowledged WAL frontier"));
        }
        let end = receipt_at + ROOT_RECEIPT_BYTES127 as u64;
        if size - end < ROOT_PREPARE_BYTES129 as u64 {
            return Err(root_invalid129("torn PREPARE or latest COMMIT"));
        }
        file.seek(SeekFrom::Start(end))?;
        let mut prepare = [0u8; ROOT_PREPARE_BYTES129];
        file.read_exact(&mut prepare)?;
        let expected_next = seq.checked_add(1).ok_or_else(|| root_invalid129("sequence overflow"))?;
        if &prepare[..8] != b"CFMDPR29"
            || prepare[8..16] != expected_next.to_le_bytes()
            || prepare[16..24] != receipt_at.to_le_bytes()
            || prepare[24..32] != root.directory.offset.to_le_bytes()
            || prepare[32..64] != root.directory.digest
            || Sha256::digest(&prepare[..64]).as_slice() != &prepare[64..]
        {
            return Err(root_invalid129("unverified PREPARE after latest COMMIT"));
        }
        // If a COMMIT magic is present after PREPARE (including a partial
        // footer), recovery is ambiguous; do not roll back the last receipt.
        let mut scan_at = end + ROOT_PREPARE_BYTES129 as u64;
        let mut prefix = Vec::new();
        while scan_at < size {
            let n = (size - scan_at).min(65536) as usize;
            file.seek(SeekFrom::Start(scan_at))?;
            let mut buf = vec![0u8; n];
            file.read_exact(&mut buf)?;
            prefix.extend_from_slice(&buf);
            if prefix.windows(8).any(|w| w == b"CFMDHD28") {
                return Err(root_invalid129("partial or corrupt candidate COMMIT"));
            }
            if prefix.len() > 7 { prefix.drain(..prefix.len() - 7); }
            scan_at += n as u64;
        }
        Ok((root, seq, RootRecoveryState129::PreparedTail {
            truncate_at: end, tail_bytes: size - end,
        }))
    }

    fn discard_uncommitted_tail129(file: &mut std::fs::File, state: &RootRecoveryState129)
        -> std::io::Result<()> {
        if let RootRecoveryState129::PreparedTail { truncate_at, .. } = state {
            file.set_len(*truncate_at)?;
            file.sync_all()?;
        }
        Ok(())
    }

    #[test]
    fn prepared_tail_recovery129_preserves_acknowledged_and_rejects_corruption() {
        let path = std::env::temp_dir().join(format!("cfmd-rnd129-recovery-{}", std::process::id()));
        let mut disk = OpenOptions::new().create(true).read(true).write(true).truncate(true).open(&path).unwrap();
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64], (0..128).map(|n| vec![Value::I64(n)]), ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let root0 = source.persist_authenticated_physical_pages124(None, &mut disk).unwrap();
        append_unified_root128(&mut disk, root0, 0);
        let original_end = disk.metadata().unwrap().len();
        let deleted = PhysicalRowId { slot: 7, generation: 0 };
        let successor = source.apply(source.plan(&[deleted], &[vec![Value::I64(707)]]).unwrap()).unwrap();
        append_prepare129(&mut disk, 1, root0).unwrap();
        let _unacknowledged = successor.persist_authenticated_physical_pages124(Some((&source, root0)), &mut disk).unwrap();
        disk.sync_all().unwrap(); // simulated process dies before receipt publication
        drop(disk);
        let mut disk = OpenOptions::new().read(true).write(true).open(&path).unwrap();
        let (opened, seq, state) = recover_single_file_root129(&mut disk, Some(0)).unwrap();
        assert_eq!((opened, seq), (root0, 0));
        assert!(matches!(state, RootRecoveryState129::PreparedTail { .. }));
        assert_eq!(read_pinned_physical_row125(&mut disk, opened, deleted).unwrap(), Some(vec![Value::I64(7)]));
        assert!(recover_single_file_root129(&mut disk, Some(1)).is_err(), "external confirmed frontier must forbid rollback");
        discard_uncommitted_tail129(&mut disk, &state).unwrap();
        assert_eq!(disk.metadata().unwrap().len(), original_end);
        assert_eq!(recover_single_file_root129(&mut disk, Some(0)).unwrap().2, RootRecoveryState129::Clean);
        append_prepare129(&mut disk, 1, root0).unwrap();
        let root1 = successor.persist_authenticated_physical_pages124(Some((&source, root0)), &mut disk).unwrap();
        append_unified_root128(&mut disk, root1, 1);
        assert_eq!(recover_single_file_root129(&mut disk, Some(1)).unwrap().0, root1);
        assert_eq!(read_pinned_physical_row125(&mut disk, root1, PhysicalRowId { slot: 7, generation: 1 }).unwrap(), Some(vec![Value::I64(707)]));
        let len = disk.metadata().unwrap().len();
        disk.seek(SeekFrom::End(-1)).unwrap();
        disk.write_all(&[0xBA]).unwrap();
        disk.sync_all().unwrap();
        assert!(recover_single_file_root129(&mut disk, Some(0)).is_err(), "corrupt latest checksum must fail closed");
        disk.set_len(original_end + 7).unwrap();
        assert!(recover_single_file_root129(&mut disk, Some(0)).is_err(), "torn PREPARE must fail closed");
        assert!(len > original_end);
        drop(disk);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn prepare_zero_sequence130_is_rejected_before_arithmetic() {
        let path = std::env::temp_dir().join(format!("cfmd-rnd130-zero-{}", std::process::id()));
        let mut disk = OpenOptions::new().create(true).read(true).write(true).truncate(true).open(&path).unwrap();
        let root = PhysicalPayloadRootAnchor124 { directory: PhysicalDirectoryAnchor122 { offset: 1, digest: [7; 32] } };
        assert!(append_prepare129(&mut disk, 0, root).is_err());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn physical_prepare129_rejects_source_fork_and_truncated_commit() {
        let path = std::env::temp_dir().join(format!("cfmd-rnd129-fork-{}", std::process::id()));
        let mut disk = OpenOptions::new().create(true).read(true).write(true).truncate(true).open(&path).unwrap();
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64], vec![vec![Value::I64(10)]], ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let root = source.persist_authenticated_physical_pages124(None, &mut disk).unwrap();
        append_unified_root128(&mut disk, root, 0);
        let wrong = PhysicalPayloadRootAnchor124 { directory: PhysicalDirectoryAnchor122 { offset: 9999, digest: [3; 32] } };
        assert!(append_prepare129(&mut disk, 1, wrong).is_err());
        append_prepare129(&mut disk, 1, root).unwrap();
        disk.write_all(b"CFMDHD28").unwrap();
        assert!(recover_single_file_root129(&mut disk, None).is_err(), "partial COMMIT must not be mistaken for PREPARE tail");
        drop(disk);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn unified_physical_root128_rejects_latest_corruption_and_uncommitted_append() {
        let path = std::env::temp_dir().join(format!("cfmd-rnd128-receipt-{}", std::process::id()));
        let mut file = OpenOptions::new().create(true).read(true).write(true).truncate(true).open(&path).unwrap();
        let owner = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64], (0..64).map(|n| vec![Value::I64(n)]), ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let initial = owner.persist_authenticated_physical_pages124(None, &mut file).unwrap();
        append_unified_root128(&mut file, initial, 0);
        let original_length = file.metadata().unwrap().len();
        let (loaded, sequence) = read_unified_root128(&mut file, Some(0)).unwrap();
        assert_eq!(sequence, 0);
        assert_eq!(read_pinned_physical_row125(&mut file, loaded, PhysicalRowId {slot: 7, generation: 0}).unwrap(), Some(vec![Value::I64(7)]));
        let next = owner.apply(owner.plan(&[PhysicalRowId {slot: 7, generation: 0}], &[vec![Value::I64(777)]]).unwrap()).unwrap();
        let successor = next.persist_authenticated_physical_pages124(Some((&owner, initial)), &mut file).unwrap();
        assert!(read_unified_root128(&mut file, None).is_err(), "unacknowledged tail must fail closed");
        append_unified_root128(&mut file, successor, 1);
        assert_eq!(read_unified_root128(&mut file, Some(1)).unwrap().0, successor);
        assert_eq!(read_pinned_physical_row125(&mut file, successor, PhysicalRowId {slot: 7, generation: 1}).unwrap(), Some(vec![Value::I64(777)]));
        assert_eq!(read_pinned_physical_row125(&mut file, initial, PhysicalRowId {slot: 7, generation: 0}).unwrap(), Some(vec![Value::I64(7)]));
        file.seek(SeekFrom::End(-1)).unwrap();
        file.write_all(&[0xFA]).unwrap();
        file.sync_all().unwrap();
        assert!(read_unified_root128(&mut file, None).is_err());
        file.set_len(original_length + 3).unwrap();
        assert!(read_unified_root128(&mut file, None).is_err());
        drop(file);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn newest_receipt_corruption_fails_closed127() {
        let path = std::env::temp_dir().join(format!("cfmd-rnd127-receipt-{}", std::process::id()));
        let mut file = OpenOptions::new().create(true).read(true).write(true).truncate(true).open(&path).unwrap();
        let first = PhysicalPayloadRootAnchor124 { directory: PhysicalDirectoryAnchor122 { offset: 41, digest: [1; 32] } };
        let second = PhysicalPayloadRootAnchor124 { directory: PhysicalDirectoryAnchor122 { offset: 99, digest: [2; 32] } };
        write_anchor(&mut file, first);
        write_anchor(&mut file, second);
        assert_eq!(read_anchor(&mut file).unwrap().directory.digest, second.directory.digest);
        file.seek(SeekFrom::End(-1)).unwrap();
        file.write_all(&[0xEF]).unwrap();
        file.sync_all().unwrap();
        assert!(read_anchor(&mut file).is_err(), "must not silently select previous head");
        file.set_len(2 * ROOT_RECEIPT_BYTES127 as u64 - 5).unwrap();
        assert!(read_anchor(&mut file).is_err(), "torn latest receipt must fail closed");
        drop(file);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn switchable_root_vs_full_checkpoint_e2e126() {
        let new = std::env::var("RND126_NEW").unwrap_or_else(|_| "true".into()) == "true";
        let single = new && std::env::var("RND128_SINGLE").as_deref() == Ok("true");
        let recovery129 = single && std::env::var("RND129_RECOVERY").as_deref() == Ok("true");
        let count: usize = std::env::var("RND126_N").ok().and_then(|s| s.parse().ok()).unwrap_or(4096);
        let rounds: usize = std::env::var("RND126_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
        assert!(count >= 32 && count <= 1_000_000 && rounds > 0);
        let stem = format!("cfmd-rnd126-{}-{}-{}", std::process::id(), count, new);
        let path = std::env::temp_dir().join(format!("{stem}.pages"));
        let head_path = std::env::temp_dir().join(format!("{stem}.head"));
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(&head_path);
        let mut physical = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64], (0..count).map(|i| vec![Value::I64(i as i64)]),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let mut file = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(&path).unwrap();
        let mut head = if new && !single {
            Some(OpenOptions::new().create(true).truncate(false).read(true).write(true).open(&head_path).unwrap())
        } else { None };
        let start = Instant::now();
        let mut root = None;
        if new {
            let anchor = physical.persist_authenticated_physical_pages124(None, &mut file).unwrap();
            if single { append_unified_root128(&mut file, anchor, 0); }
            else {
                file.sync_all().unwrap();
                write_anchor(head.as_mut().unwrap(), anchor);
            }
            root = Some(anchor);
        } else {
            let bytes = physical.checkpoint_image121().encode_bytes177().unwrap();
            file.write_all(&bytes).unwrap();
            file.sync_all().unwrap();
        }
        let initial_ms = elapsed_ms(start);
        let mut commits = Vec::with_capacity(rounds);
        let mut current_id = PhysicalRowId { slot: 7, generation: 0 };
        for round in 0..rounds {
            let next_value = (count + round) as i64;
            let instant = Instant::now();
            let successor = physical.apply(physical.plan(&[current_id], &[vec![Value::I64(next_value)]]).unwrap()).unwrap();
            assert_eq!(successor.live_count_for_snapshot(), count);
            let new_id = PhysicalRowId { slot: 7, generation: current_id.generation + 1 };
            if new {
                if recovery129 { append_prepare129(&mut file, (round + 1) as u64, root.unwrap()).unwrap(); }
                let new_anchor = successor.persist_authenticated_physical_pages124(Some((&physical, root.unwrap())), &mut file).unwrap();
                if single { append_unified_root128(&mut file, new_anchor, (round + 1) as u64); }
                else {
                    file.sync_all().unwrap();
                    write_anchor(head.as_mut().unwrap(), new_anchor);
                }
                root = Some(new_anchor);
            } else {
                let bytes = successor.checkpoint_image121().encode_bytes177().unwrap();
                file.seek(SeekFrom::Start(0)).unwrap();
                file.set_len(0).unwrap();
                file.write_all(&bytes).unwrap();
                file.sync_all().unwrap();
            }
            commits.push(elapsed_ms(instant));
            physical = successor;
            current_id = new_id;
        }
        drop(file);
        drop(head);
        let instant = Instant::now();
        let mut reader = fs::File::open(&path).unwrap();
        let actual = if new {
            let actual_root = if recovery129 { recover_single_file_root129(&mut reader, Some(rounds as u64)).unwrap().0 }
                else if single { read_unified_root128(&mut reader, Some(rounds as u64)).unwrap().0 }
                else { read_anchor(&mut fs::File::open(&head_path).unwrap()).unwrap() };
            read_pinned_physical_row125(&mut reader, actual_root, current_id).unwrap()
        } else {
            let mut data = Vec::new();
            reader.read_to_end(&mut data).unwrap();
            let recovered = ChunkAuthority62::recover_checkpoint121(DirectPhysicalCheckpoint121::decode_bytes177(&data).unwrap()).unwrap();
            recovered.row(current_id)
        };
        let reopen_point_ms = elapsed_ms(instant);
        assert_eq!(actual, Some(vec![Value::I64((count + rounds - 1) as i64)]));
        let bytes = fs::metadata(&path).unwrap().len()
            + if new && !single { fs::metadata(&head_path).unwrap().len() } else { 0 };
        commits.sort_by(|a, b| a.total_cmp(b));
        let q = |p: f64| -> f64 { commits[((commits.len() - 1) as f64 * p).ceil() as usize] };
        println!("RND126_CSV,{},{},{},{:.4},{:.4},{:.4},{:.4},{:.4},{}", if recovery129 {"NEW_PREPARED_ROOT129"} else if single {"NEW_SINGLE_ROOT128"} else if new {"NEW_DUAL_ROOT127"} else {"OLD_CHECKPOINT"},count,rounds,initial_ms,q(0.5),q(0.95),q(0.99),reopen_point_ms,bytes);
        fs::remove_file(path).unwrap();
        if head_path.exists() { fs::remove_file(head_path).unwrap(); }
    }
}


// R&D-130 narrow integrated semantic E2E: exactly ONE relation of I64 Bag rows,
// one global Gamma COUNT (not arbitrary Gamma). This is a deliberately restricted
// cutover exercise, not a substitute for the public multi-relation CFMD runtime.
// No second retained row store: the source of physical truth remains ChunkAuthority62.
#[cfg(test)]
mod rnd130_rooted_bag_e2e {
    use super::*;
    use super::physical_page_directory121::{PhysicalDirectoryAnchor122, PhysicalPayloadRootAnchor124};
    use super::physical_row_reader125::PinnedPhysicalPageView125;
    use super::rnd_cont62_chunk_authority::{ChunkAuthority62, ChunkCodec, PhysicalShape63};
    use sha2::{Digest, Sha256};
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Seek, SeekFrom, Write};
    use std::time::Instant;

    const RECEIPT_LEN130: usize = 192;
    const SCHEMA_DOMAIN130: &[u8] = b"CFMD/RND130/ONE-RELATION/I64/BAG/SCHEMA-v1";
    fn invalid130(why: &'static str) -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::InvalidData, why)
    }
    fn schema130() -> [u8; 32] { Sha256::digest(SCHEMA_DOMAIN130).into() }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct BagHead130 {
        sequence: u64,
        root: PhysicalPayloadRootAnchor124,
        gamma_count: u64,
        source_receipt_hash: [u8; 32],
        history_effect_hash: [u8; 32],
        receipt_hash: [u8; 32],
    }
    fn encode130(
        sequence: u64, root: PhysicalPayloadRootAnchor124, gamma_count: u64,
        previous: [u8; 32], event: [u8; 32],
    ) -> [u8; RECEIPT_LEN130] {
        let mut b = [0u8; RECEIPT_LEN130];
        b[..8].copy_from_slice(b"CFMDB130");
        b[8..16].copy_from_slice(&sequence.to_le_bytes());
        b[16..24].copy_from_slice(&root.directory.offset.to_le_bytes());
        b[24..56].copy_from_slice(&root.directory.digest);
        b[56..88].copy_from_slice(&schema130());
        b[88..96].copy_from_slice(&gamma_count.to_le_bytes());
        b[96..128].copy_from_slice(&previous);
        b[128..160].copy_from_slice(&event);
        let receipt_digest = Sha256::digest([b"CFMD/RND130/COMMIT".as_slice(), &b[..160]].concat());
        b[160..192].copy_from_slice(&receipt_digest);
        b
    }
    fn decode130(b: &[u8; RECEIPT_LEN130], end: u64) -> std::io::Result<BagHead130> {
        if &b[..8] != b"CFMDB130" || b[56..88] != schema130() ||
            Sha256::digest([b"CFMD/RND130/COMMIT".as_slice(), &b[..160]].concat()).as_slice() != &b[160..]
        { return Err(invalid130("semantic root receipt is invalid")); }
        let sequence = u64::from_le_bytes(b[8..16].try_into().unwrap());
        let offset = u64::from_le_bytes(b[16..24].try_into().unwrap());
        if offset >= end - RECEIPT_LEN130 as u64 { return Err(invalid130("root locator is beyond COMMIT")); }
        let mut directory_digest = [0u8; 32]; directory_digest.copy_from_slice(&b[24..56]);
        let mut previous = [0u8; 32]; previous.copy_from_slice(&b[96..128]);
        let mut event = [0u8; 32]; event.copy_from_slice(&b[128..160]);
        let mut receipt = [0u8; 32]; receipt.copy_from_slice(&b[160..192]);
        if (sequence == 0) != (previous == [0;32]) { return Err(invalid130("source COMMIT chain is malformed")); }
        Ok(BagHead130 {
            sequence,
            root: PhysicalPayloadRootAnchor124 { directory: PhysicalDirectoryAnchor122 { offset, digest: directory_digest } },
            gamma_count: u64::from_le_bytes(b[88..96].try_into().unwrap()),
            source_receipt_hash: previous, history_effect_hash: event, receipt_hash: receipt,
        })
    }
    fn read130(file: &mut File, minimum_acked: u64) -> std::io::Result<BagHead130> {
        let end = file.metadata()?.len();
        if end < RECEIPT_LEN130 as u64 { return Err(invalid130("missing semantic root COMMIT")); }
        file.seek(SeekFrom::End(-(RECEIPT_LEN130 as i64)))?;
        let mut b = [0u8; RECEIPT_LEN130]; file.read_exact(&mut b)?;
        let head = decode130(&b, end)?;
        if head.sequence < minimum_acked { return Err(invalid130("root below acknowledged frontier")); }
        // Independently verify Gamma(global COUNT) from authenticated physical
        // metadata, not from a second retained row store or an unverified counter.
        let view = PinnedPhysicalPageView125::open(file, head.root)
            .map_err(|_| invalid130("physical root metadata not authenticated"))?;
        if u64::try_from(view.live_count()).ok() != Some(head.gamma_count) {
            return Err(invalid130("Gamma COUNT and physical cardinality disagree"));
        }
        Ok(head)
    }
    fn validate_source130(file: &mut File, source: BagHead130) -> std::io::Result<()> {
        if read130(file, source.sequence)? != source {
            return Err(invalid130("source root lost exclusive authority"));
        }
        Ok(())
    }
    fn publish130(file: &mut File, previous: Option<BagHead130>, root: PhysicalPayloadRootAnchor124,
        exact_bag_count: usize, effect_digest: [u8; 32]) -> std::io::Result<BagHead130> {
        let seq = if let Some(old) = previous {
            old.sequence.checked_add(1).ok_or_else(|| invalid130("sequence overflow"))?
        } else { 0 };
        let predecessor = previous.map_or([0; 32], |p| p.receipt_hash);
        let count = u64::try_from(exact_bag_count).map_err(|_| invalid130("Bag COUNT overflow"))?;
        let encoded = encode130(seq, root, count, predecessor, effect_digest);
        file.seek(SeekFrom::End(0))?;
        file.write_all(&encoded)?;
        file.sync_all()?; // single publication barrier for pages + receipt
        read130(file, seq)
    }
    fn bag_effect130(source: PhysicalRowId, old: i64, new: i64) -> [u8; 32] {
        let mut sha = Sha256::new();
        sha.update(b"CFMD/RND130/BAG-DELETE-INSERT/v1");
        sha.update((source.slot as u64).to_le_bytes());
        sha.update(source.generation.to_le_bytes());
        sha.update(old.to_le_bytes()); sha.update(new.to_le_bytes());
        sha.finalize().into()
    }
    #[test]
    fn rooted_bag130_e2e() {
        let n = std::env::var("RND130_N").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(4096);
        let rounds = std::env::var("RND130_ROUNDS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(12);
        assert!(n >= 32 && n <= 200_000 && rounds >= 1);
        let path = std::env::temp_dir().join(format!("rnd130-bag-{}-{n}", std::process::id()));
        let mut file = OpenOptions::new().create(true).read(true).write(true).truncate(true).open(&path).unwrap();
        let mut state = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64], (0..n).map(|i| vec![Value::I64(i as i64)]), ChunkCodec::TypedColumnsV3
        ).unwrap();
        let t = Instant::now();
        let root = state.persist_authenticated_physical_pages124(None, &mut file).unwrap();
        let mut commit = publish130(&mut file, None, root, state.live_count_for_snapshot(), [1;32]).unwrap();
        let initial_ms = t.elapsed().as_secs_f64()*1000.0;
        let mut commits = Vec::new();
        let profile133 = std::env::var_os("RND133_PROFILE").is_some();
        let mut stages133 = Vec::<[f64; 5]>::new();
        let mut id = PhysicalRowId {slot: 7, generation: 0};
        for turn in 0..rounds {
            let replacement = n as i64 + turn as i64;
            let previous_value = if turn == 0 { 7 } else { replacement - 1 };
            let start = Instant::now();
            validate_source130(&mut file, commit).unwrap();
            let after_source = Instant::now();
            let successor = state.apply(state.plan(&[id], &[vec![Value::I64(replacement)]]).unwrap()).unwrap();
            let after_apply = Instant::now();
            let successor_root = successor.persist_authenticated_physical_pages124(Some((&state, commit.root)), &mut file).unwrap();
            let after_pages = Instant::now();
            let effect = bag_effect130(id, previous_value, replacement);
            commit = publish130(&mut file, Some(commit), successor_root, successor.live_count_for_snapshot(), effect).unwrap();
            let after_publish = Instant::now();
            if profile133 {
                stages133.push([
                    (after_source-start).as_secs_f64()*1000.0,
                    (after_apply-after_source).as_secs_f64()*1000.0,
                    (after_pages-after_apply).as_secs_f64()*1000.0,
                    (after_publish-after_pages).as_secs_f64()*1000.0,
                    (after_publish-start).as_secs_f64()*1000.0,
                ]);
            }
            commits.push(start.elapsed().as_secs_f64()*1000.0);
            state = successor;
            id.generation += 1;
        }
        if profile133 {
            for stage in 0..5 {
                let mut costs: Vec<f64> = stages133.iter().map(|entry| entry[stage]).collect();
                costs.sort_by(|a,b| a.total_cmp(b));
                println!("RND133_STAGE_CSV,{n},{rounds},{stage},{:.6},{:.6}",
                    costs[costs.len()/2], costs.iter().sum::<f64>() / costs.len() as f64);
            }
        }
        drop(file);
        let started = Instant::now();
        let mut reopened = OpenOptions::new().read(true).open(&path).unwrap();
        let head = read130(&mut reopened, rounds as u64).unwrap();
        assert_eq!(head, commit);
        let mut reader = PinnedPhysicalPageView125::open(&mut reopened, head.root).unwrap();
        assert_eq!(reader.live_count(), n);
        assert_eq!(reader.row(id).unwrap(), Some(vec![Value::I64((n + rounds - 1) as i64)]));
        let reopen_ms = started.elapsed().as_secs_f64()*1000.0;
        let bytes = fs::metadata(&path).unwrap().len();
        commits.sort_by(|a,b| a.total_cmp(b));
        println!("RND130_BAG_CSV,{n},{rounds},{initial_ms:.4},{:.4},{reopen_ms:.4},{bytes}", commits[rounds / 2]);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn rooted_bag130_rejects_forged_gamma_and_schema_and_source() {
        let path = std::env::temp_dir().join(format!("rnd130-hostile-{}", std::process::id()));
        let mut file = OpenOptions::new().create(true).read(true).write(true).truncate(true).open(&path).unwrap();
        let state = ChunkAuthority62::install_rows(&[PhysicalShape63::I64], vec![vec![Value::I64(5)]], ChunkCodec::TypedColumnsV3).unwrap();
        let root = state.persist_authenticated_physical_pages124(None, &mut file).unwrap();
        let head = publish130(&mut file, None, root, 1, [1;32]).unwrap();
        assert!(validate_source130(&mut file, BagHead130 {receipt_hash:[9;32], ..head}).is_err());
        let end = file.metadata().unwrap().len();
        file.seek(SeekFrom::Start(end-RECEIPT_LEN130 as u64)).unwrap();
        let mut bytes = [0u8; RECEIPT_LEN130]; file.read_exact(&mut bytes).unwrap();
        bytes[88..96].copy_from_slice(&2_u64.to_le_bytes());
        let rehashed: [u8; 32] = Sha256::digest([b"CFMD/RND130/COMMIT".as_slice(), &bytes[..160]].concat()).into();
        bytes[160..192].copy_from_slice(&rehashed);
        file.seek(SeekFrom::Start(end-RECEIPT_LEN130 as u64)).unwrap();
        file.write_all(&bytes).unwrap(); file.sync_all().unwrap();
        assert!(read130(&mut file, 0).is_err(), "Gamma COUNT must bind physical metadata, even under rehash");
        bytes[56] ^= 1;
        file.seek(SeekFrom::Start(end-RECEIPT_LEN130 as u64)).unwrap(); file.write_all(&bytes).unwrap();
        assert!(read130(&mut file, 0).is_err(), "schema binding must fail closed");
        file.set_len(end - 4).unwrap();
        assert!(read130(&mut file, 0).is_err(), "torn latest COMMIT must fail closed");
        fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod cont884_relation_workloads {
    include!("native_storage/cont884_relation_workloads.rs");
}

#[cfg(test)]
mod cont885_relation_workloads {
    include!("native_storage/cont885_relation_workloads.rs");
}

#[cfg(test)]
mod cont887_relation_workloads {
    include!("native_storage/cont887_relation_workloads.rs");
}

#[cfg(test)]
mod cont886_relation_workloads {
    include!("native_storage/cont886_relation_workloads.rs");
}
