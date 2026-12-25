use super::{MAX_RECORD, corrupted, invalid};
use crate::runtime::DurabilityError;
use sha2::{Digest, Sha256};
use std::io::{self, Read, Seek, SeekFrom};

pub(super) const EXTENT_RESERVATION1092: u8 = 7;
pub(super) const EXTENT_PREPARE1092: u8 = 8;
pub(super) const MIGRATION_EXTENT_CHUNK1092: usize = 64 * 1024;
pub(super) const MAX_UNREFERENCED_EXTENT_BYTES1092: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
pub(super) struct ExtentReservation1092 {
    pub(super) len: usize,
    pub(super) digest: [u8; 32],
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Extent1092 {
    pub(super) reservation: ExtentReservation1092,
    pub(super) offset: usize,
    pub(super) used: bool,
}

impl ExtentReservation1092 {
    pub(super) fn decode(body: &[u8]) -> Result<Self, DurabilityError> {
        if body.len() != 36 {
            return Err(invalid(
                "native extent reservation metadata length is invalid",
            ));
        }
        let len = u32::from_le_bytes(body[..4].try_into().unwrap()) as usize;
        let digest: [u8; 32] = body[4..].try_into().unwrap();
        // A zero-length reservation is a retired physical marker emitted only by generation carry.
        if (len == 0 && digest != [0; 32]) || (len != 0 && !(17..=MAX_RECORD).contains(&len)) {
            return Err(invalid("native extent reservation geometry is invalid"));
        }
        Ok(Self { len, digest })
    }
}

pub(super) fn extent_body1092(len: usize, digest: [u8; 32]) -> Result<[u8; 36], DurabilityError> {
    let mut body = [0; 36];
    body[..4].copy_from_slice(
        &u32::try_from(len)
            .map_err(|_| DurabilityError::PayloadTooLarge)?
            .to_le_bytes(),
    );
    body[4..].copy_from_slice(&digest);
    ExtentReservation1092::decode(&body)?;
    Ok(body)
}

pub(super) fn extent_reference1092(body: &[u8]) -> Result<(u64, [u8; 32]), DurabilityError> {
    if body.len() != 40 {
        return Err(invalid(
            "native extent reference metadata length is invalid",
        ));
    }
    Ok((
        u64::from_le_bytes(body[..8].try_into().unwrap()),
        body[8..].try_into().unwrap(),
    ))
}

pub(super) fn extent_digest1092(bytes: &[u8]) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"CFMD-NATIVE-MIGRATION-EXTENT-v1\0");
    digest.update(bytes);
    digest.finalize().into()
}

pub(super) fn verify_extent_digest1092(
    file: &mut (impl Read + Seek),
    start: u64,
    extent: &Extent1092,
) -> Result<(), DurabilityError> {
    let offset = start
        .checked_add(extent.offset as u64)
        .ok_or(DurabilityError::PayloadTooLarge)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut digest = Sha256::new();
    digest.update(b"CFMD-NATIVE-MIGRATION-EXTENT-v1\0");
    let mut scratch = [0u8; MIGRATION_EXTENT_CHUNK1092];
    let mut remaining = extent.reservation.len;
    while remaining != 0 {
        let count = remaining.min(scratch.len());
        file.read_exact(&mut scratch[..count])?;
        digest.update(&scratch[..count]);
        remaining -= count;
    }
    if <[u8; 32]>::from(digest.finalize()) != extent.reservation.digest {
        return Err(corrupted(
            extent.offset,
            "native migration extent digest mismatch",
        ));
    }
    Ok(())
}

/// Relative, seekable view of a certified journal range. A reference cannot read
/// into a surrounding SingleFile generation, even on hostile input.
pub(super) struct RegionReader1092<'a, R> {
    file: &'a mut R,
    start: u64,
    len: u64,
    position: u64,
}

impl<'a, R: Read + Seek> RegionReader1092<'a, R> {
    pub(super) fn new(file: &'a mut R, end: Option<u64>) -> Result<Self, DurabilityError> {
        let start = file.stream_position()?;
        let actual_end = file.seek(SeekFrom::End(0))?;
        let end = end.unwrap_or(actual_end);
        if end < start || end > actual_end {
            return Err(invalid("native journal region is outside source"));
        }
        file.seek(SeekFrom::Start(start))?;
        Ok(Self {
            file,
            start,
            len: end - start,
            position: 0,
        })
    }
    pub(super) fn len(&self) -> u64 {
        self.len
    }
}

impl<R: Read + Seek> Read for RegionReader1092<'_, R> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let count = bytes
            .len()
            .min(usize::try_from(self.len - self.position).unwrap_or(usize::MAX));
        let got = self.file.read(&mut bytes[..count])?;
        self.position += got as u64;
        Ok(got)
    }
}

impl<R: Read + Seek> Seek for RegionReader1092<'_, R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let next = match pos {
            SeekFrom::Start(value) => Some(value),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => self.len.checked_add_signed(delta),
        }
        .filter(|v| *v <= self.len)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "native journal seek outside range",
            )
        })?;
        self.file.seek(SeekFrom::Start(self.start + next))?;
        self.position = next;
        Ok(next)
    }
}
