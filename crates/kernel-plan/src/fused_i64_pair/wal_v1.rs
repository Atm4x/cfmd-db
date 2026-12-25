//! Opt-in append-only snapshot WAL experiment. The external caller supplies
//! branch-unique tokens. The writer holds an OS-exclusive file lock.
//! Not wired to `Database` publication or the production commit path.

use super::FusedI64PairRoot;
use crate::PhysicalExecutionError;
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
    sync::Arc,
};

const MAGIC: &[u8; 8] = b"CFMDWAL1";
const HEADER_LEN: usize = 8 + 16 + 16 + 8 + 32;
const MAX_IMAGE_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug)]
pub enum FusedWalError {
    Io(std::io::Error),
    InvalidRecord,
    SourceMismatch,
    Snapshot(PhysicalExecutionError),
    Poisoned,
    WriterLock(std::fs::TryLockError),
}
impl From<std::io::Error> for FusedWalError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<std::fs::TryLockError> for FusedWalError {
    fn from(error: std::fs::TryLockError) -> Self {
        Self::WriterLock(error)
    }
}
impl From<PhysicalExecutionError> for FusedWalError {
    fn from(error: PhysicalExecutionError) -> Self {
        Self::Snapshot(error)
    }
}

#[derive(Debug)]
pub struct FusedWalRecovery {
    pub root: Option<Arc<FusedI64PairRoot>>,
    pub last_token: u128,
    pub records: usize,
    pub torn_suffix_bytes: usize,
}

fn recover_file(
    file: &mut File,
    repair_torn_suffix: bool,
) -> Result<FusedWalRecovery, FusedWalError> {
    let size = file.metadata()?.len();
    file.seek(SeekFrom::Start(0))?;
    let mut pos = 0u64;
    let mut root = None;
    let mut last_token = 0u128;
    let mut records = 0;
    loop {
        let remaining = size - pos;
        if remaining == 0 {
            break;
        }
        if remaining < HEADER_LEN as u64 {
            break;
        }
        let mut header = [0u8; HEADER_LEN];
        file.read_exact(&mut header)?;
        if &header[0..8] != MAGIC {
            return Err(FusedWalError::InvalidRecord);
        }
        let source = u128::from_le_bytes(
            header[8..24]
                .try_into()
                .map_err(|_| FusedWalError::InvalidRecord)?,
        );
        let target = u128::from_le_bytes(
            header[24..40]
                .try_into()
                .map_err(|_| FusedWalError::InvalidRecord)?,
        );
        let length = u64::from_le_bytes(
            header[40..48]
                .try_into()
                .map_err(|_| FusedWalError::InvalidRecord)?,
        );
        if length == 0 || length > MAX_IMAGE_BYTES as u64 || target == 0 || target == source {
            return Err(FusedWalError::InvalidRecord);
        }
        let end = pos
            .checked_add(HEADER_LEN as u64)
            .and_then(|n| n.checked_add(length))
            .ok_or(FusedWalError::InvalidRecord)?;
        if end > size {
            break;
        }
        if source != last_token {
            return Err(FusedWalError::SourceMismatch);
        }
        let mut bytes = vec![0; usize::try_from(length).map_err(|_| FusedWalError::InvalidRecord)?];
        file.read_exact(&mut bytes)?;
        let mut digest = Sha256::new();
        digest.update(&header[0..48]);
        digest.update(&bytes);
        if digest.finalize().as_slice() != &header[48..HEADER_LEN] {
            return Err(FusedWalError::InvalidRecord);
        }
        let (decoded, image_token) = FusedI64PairRoot::decode_snapshot_v1(&bytes)?;
        if image_token != target {
            return Err(FusedWalError::InvalidRecord);
        }
        root = Some(decoded);
        last_token = target;
        records += 1;
        pos = end;
    }
    let torn_suffix_bytes =
        usize::try_from(size - pos).map_err(|_| FusedWalError::InvalidRecord)?;
    if repair_torn_suffix && torn_suffix_bytes > 0 {
        file.set_len(pos)?;
        file.sync_all()?;
    }
    file.seek(SeekFrom::Start(pos))?;
    Ok(FusedWalRecovery {
        root,
        last_token,
        records,
        torn_suffix_bytes,
    })
}

/// An append-only source-bound image writer with an OS-exclusive file lock.
/// Every accepted append synchronizes the full record before returning. It
/// does not yet constitute integrated encrypted, power-loss-certified durability.
pub struct FusedImageWalV1 {
    file: File,
    last_token: u128,
    poisoned: bool,
}
impl FusedImageWalV1 {
    pub fn open(path: &Path) -> Result<(Self, FusedWalRecovery), FusedWalError> {
        let existed = path.exists();
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path)?;
        file.try_lock()?;
        if !existed {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                File::open(parent)?.sync_all()?;
            }
        }
        let recovered = recover_file(&mut file, true)?;
        let writer = Self {
            file,
            last_token: recovered.last_token,
            poisoned: false,
        };
        Ok((writer, recovered))
    }

    pub fn append(
        &mut self,
        expected_source: u128,
        target_token: u128,
        root: &FusedI64PairRoot,
    ) -> Result<(), FusedWalError> {
        if self.poisoned {
            return Err(FusedWalError::Poisoned);
        }
        if self.last_token != expected_source {
            return Err(FusedWalError::SourceMismatch);
        }
        if target_token == 0 || target_token == expected_source {
            return Err(FusedWalError::InvalidRecord);
        }
        let image = root.encode_snapshot_v1(target_token)?;
        if image.len() > MAX_IMAGE_BYTES {
            return Err(FusedWalError::InvalidRecord);
        }
        let mut header = Vec::with_capacity(HEADER_LEN);
        header.extend(MAGIC);
        header.extend(expected_source.to_le_bytes());
        header.extend(target_token.to_le_bytes());
        header.extend((image.len() as u64).to_le_bytes());
        let mut digest = Sha256::new();
        digest.update(&header);
        digest.update(&image);
        header.extend(digest.finalize());
        let result = self
            .file
            .write_all(&header)
            .and_then(|()| self.file.write_all(&image))
            .and_then(|()| self.file.sync_all());
        if let Err(error) = result {
            self.poisoned = true;
            return Err(FusedWalError::Io(error));
        }
        self.last_token = target_token;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel_model::Value;
    use kernel_query::{RelType, RelationDelta};
    use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
    use kernel_types::{RevisionId, SemanticId};

    fn fixture() -> Arc<FusedI64PairRoot> {
        FusedI64PairRoot::install(
            RevisionId::new(0),
            [SemanticId::new(8), SemanticId::new(9)],
            [
                vec![vec![Value::I64(1)], vec![Value::I64(1)]],
                vec![vec![Value::I64(2)]],
            ],
        )
        .unwrap()
    }
    fn delta() -> RelationDelta {
        RelationDelta {
            removed: vec![vec![Value::I64(1)]],
            inserted: vec![vec![Value::I64(3)]],
            result_type: RelType {
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![],
                },
            },
        }
    }
    fn path() -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "cfmd101-wal-{}-{:?}.bin",
            std::process::id(),
            std::thread::current().id()
        ));
        path
    }

    #[test]
    fn source_bound_wal_roundtrip_and_recovered_successor() {
        let path = path();
        let _ = std::fs::remove_file(&path);
        let initial = fixture();
        let (mut writer, empty) = FusedImageWalV1::open(&path).unwrap();
        assert_eq!(empty.records, 0);
        writer.append(0, 101, &initial).unwrap();
        let successor = initial
            .prepare(0, RevisionId::new(1), &delta())
            .unwrap()
            .successor;
        assert!(matches!(
            writer.append(0, 102, &successor),
            Err(FusedWalError::SourceMismatch)
        ));
        writer.append(101, 102, &successor).unwrap();
        drop(writer);
        let (mut writer, recovered) = FusedImageWalV1::open(&path).unwrap();
        assert_eq!(recovered.records, 2);
        assert_eq!(recovered.last_token, 102);
        let root = recovered.root.unwrap();
        assert_eq!(root.revision(), RevisionId::new(1));
        assert_eq!(root.anti_rows().unwrap(), successor.anti_rows().unwrap());
        assert!(matches!(
            writer.append(101, 103, &root),
            Err(FusedWalError::SourceMismatch)
        ));
        writer.append(102, 103, &root).unwrap();
        drop(writer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn torn_tail_recovers_previous_image_and_rejects_complete_corruption() {
        let path = path();
        let _ = std::fs::remove_file(&path);
        let initial = fixture();
        let (mut writer, _) = FusedImageWalV1::open(&path).unwrap();
        writer.append(0, 11, &initial).unwrap();
        let prefix = writer.file.metadata().unwrap().len();
        writer.append(11, 12, &initial).unwrap();
        let length = writer.file.metadata().unwrap().len();
        drop(writer);
        for suffix_length in [1, 7, HEADER_LEN - 1, HEADER_LEN, HEADER_LEN + 1, 100] {
            std::fs::OpenOptions::new()
                .write(true)
                .open(&path)
                .unwrap()
                .set_len(prefix + suffix_length as u64)
                .unwrap();
            let (_, result) = FusedImageWalV1::open(&path).unwrap();
            assert_eq!(result.records, 1);
            assert_eq!(result.last_token, 11);
            assert!(result.torn_suffix_bytes > 0);
            let (mut reset, _) = FusedImageWalV1::open(&path).unwrap();
            reset.append(11, 12, &initial).unwrap();
        }
        assert_eq!(std::fs::metadata(&path).unwrap().len(), length);
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        file.seek(SeekFrom::Start(prefix + HEADER_LEN as u64 + 10))
            .unwrap();
        let mut value = [0];
        file.read_exact(&mut value).unwrap();
        file.seek(SeekFrom::Current(-1)).unwrap();
        file.write_all(&[value[0] ^ 1]).unwrap();
        file.sync_all().unwrap();
        assert!(FusedImageWalV1::open(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
