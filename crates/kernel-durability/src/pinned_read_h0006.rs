use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// Counts logical bytes returned by OS reads, not physical media I/O.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PinnedReadStatsH0006 {
    pub(crate) bytes: u64,
    pub(crate) calls: u64,
}

/// On supported Unix storage profiles, all reads use the already locked inode
/// via pread, even if the pathname is replaced. No shared writer seek cursor.
/// Other platforms use an independently opened read handle and retain the same
/// exact root/digest validation; their concurrent I/O behavior is unrecertified.
pub(crate) struct PinnedReadCursorH0006 {
    file: File,
    position: u64,
    stats: PinnedReadStatsH0006,
}

impl PinnedReadCursorH0006 {
    pub(crate) fn new(original: &File, _path: &Path) -> io::Result<Self> {
        #[cfg(unix)]
        let file = original.try_clone()?;
        #[cfg(not(unix))]
        let file = {
            let reader = File::open(_path)?;
            if reader.metadata()?.len() != original.metadata()?.len() {
                return Err(io::Error::other(
                    "independent read handle differs from pinned file length",
                ));
            }
            reader
        };
        Ok(Self {
            file,
            position: 0,
            stats: PinnedReadStatsH0006::default(),
        })
    }

    pub(crate) fn len(&self) -> io::Result<u64> {
        Ok(self.file.metadata()?.len())
    }
    pub(crate) fn stats(&self) -> PinnedReadStatsH0006 {
        self.stats
    }
}

impl Read for PinnedReadCursorH0006 {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        #[cfg(unix)]
        let n = {
            use std::os::unix::fs::FileExt;
            self.file.read_at(out, self.position)?
        };
        #[cfg(not(unix))]
        let n = {
            self.file.seek(SeekFrom::Start(self.position))?;
            self.file.read(out)?
        };
        self.position = self
            .position
            .checked_add(n as u64)
            .ok_or_else(|| io::Error::other("read offset overflow"))?;
        self.stats.bytes = self
            .stats
            .bytes
            .checked_add(n as u64)
            .ok_or_else(|| io::Error::other("read byte count overflow"))?;
        self.stats.calls = self
            .stats
            .calls
            .checked_add(1)
            .ok_or_else(|| io::Error::other("read call count overflow"))?;
        Ok(n)
    }
}

impl Seek for PinnedReadCursorH0006 {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.position = match from {
            SeekFrom::Start(offset) => Some(offset),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => self.len()?.checked_add_signed(delta),
        }
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid pinned read offset"))?;
        Ok(self.position)
    }
}
