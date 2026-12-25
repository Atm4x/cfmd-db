use cfmd_allocator::HistoryAllocation;
pub(crate) type HistoryBuffer = Vec<u8, HistoryAllocation>;
use std::sync::{Arc, OnceLock};

use sha2::{Digest, Sha256};

use crate::binary_codec::BinarySource;

pub(crate) const HISTORY_FRAME_LIMIT1034: usize = 128;
pub(crate) const HISTORY_BYTES_LIMIT1034: usize = 256 * 1024 * 1024;
pub(crate) const HISTORY_PAGE_BYTES1034: usize = 256 * 1024;

#[derive(Debug)]
pub(crate) struct HistoryFrame1034 {
    bytes: HistoryBuffer,
    page_digests: OnceLock<Vec<[u8; 32], HistoryAllocation>>,
}

impl HistoryFrame1034 {
    #[cfg(test)]
    pub(crate) fn new(bytes: Vec<u8>) -> Arc<Self> {
        Self::from_buffer(HistoryAllocation::adopt(bytes))
    }

    pub(crate) fn from_buffer(bytes: HistoryBuffer) -> Arc<Self> {
        Arc::new(Self {
            bytes,
            page_digests: OnceLock::new(),
        })
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    #[cfg(test)]
    pub(crate) fn digests_cached(&self) -> bool {
        self.page_digests.get().is_some()
    }

    pub(crate) fn page_digests(&self) -> &[[u8; 32]] {
        self.page_digests.get_or_init(|| {
            let mut digests = Vec::with_capacity_in(
                self.bytes.len().div_ceil(HISTORY_PAGE_BYTES1034),
                HistoryAllocation,
            );
            digests.extend(
                self.bytes
                    .chunks(HISTORY_PAGE_BYTES1034)
                    .map(|page| -> [u8; 32] { Sha256::digest(page).into() }),
            );
            digests
        })
    }
}

impl PartialEq for HistoryFrame1034 {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other) || self.bytes == other.bytes
    }
}
impl Eq for HistoryFrame1034 {}

/// The ordered C687 owner. Appending clones only immutable frame references.
/// No contiguous archive is constructed by publication or cold admission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HistoryFrames1034 {
    frames: Arc<Vec<Arc<HistoryFrame1034>, HistoryAllocation>>,
    encoded_len: usize,
}

impl HistoryFrames1034 {
    #[cfg(test)]
    pub(crate) fn new(frames: Vec<Arc<HistoryFrame1034>>) -> Result<Self, &'static str> {
        Self::from_buffer(HistoryAllocation::adopt(frames))
    }

    pub(crate) fn from_buffer(
        frames: Vec<Arc<HistoryFrame1034>, HistoryAllocation>,
    ) -> Result<Self, &'static str> {
        if frames.is_empty() || frames.len() > HISTORY_FRAME_LIMIT1034 {
            return Err("historical source chain exceeds its canonical bound");
        }
        let encoded_len = frames.iter().try_fold(4usize, |total, frame| {
            if frame.bytes.is_empty() {
                return Err("empty historical source frame");
            }
            total
                .checked_add(4)
                .and_then(|n| n.checked_add(frame.bytes.len()))
                .filter(|&n| n <= HISTORY_BYTES_LIMIT1034)
                .ok_or("historical source archive exceeds metadata bound")
        })?;
        Ok(Self {
            frames: Arc::new(frames),
            encoded_len,
        })
    }

    pub(crate) fn frames(&self) -> &[Arc<HistoryFrame1034>] {
        &self.frames
    }

    pub(crate) fn read(source: &mut impl BinarySource) -> Result<Self, &'static str> {
        let count = source.u32()? as usize;
        if count == 0 || count > HISTORY_FRAME_LIMIT1034 {
            return Err("historical source chain exceeds its canonical bound");
        }
        let mut frames = Vec::with_capacity_in(count, HistoryAllocation);
        let mut total = 4usize;
        for _ in 0..count {
            let len = source.u32()? as usize;
            if len == 0 {
                return Err("empty historical source frame");
            }
            total = total
                .checked_add(4)
                .and_then(|n| n.checked_add(len))
                .filter(|&n| n <= HISTORY_BYTES_LIMIT1034)
                .ok_or("historical source archive exceeds metadata bound")?;
            if len as u64 > source.remaining() {
                return Err("truncated historical source frame");
            }
            let mut bytes = HistoryBuffer::new_in(HistoryAllocation);
            bytes
                .try_reserve_exact(len)
                .map_err(|_| "historical source allocation failed")?;
            bytes.resize(len, 0);
            source.read_exact_into(&mut bytes)?;
            frames.push(HistoryFrame1034::from_buffer(bytes));
        }
        Self::from_buffer(frames)
    }
}
