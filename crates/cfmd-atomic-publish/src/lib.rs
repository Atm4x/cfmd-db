//! Fail-closed atomic directory publication for the original durability installer.

use std::io;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NamespaceCommitState {
    NotCommitted,
    Committed,
    Indeterminate,
}

#[derive(Debug)]
pub struct PublishFailure {
    error: io::Error,
    state: NamespaceCommitState,
}

impl PublishFailure {
    #[must_use]
    pub const fn namespace_commit_state(&self) -> NamespaceCommitState {
        self.state
    }

    #[must_use]
    pub fn into_io_error(self) -> io::Error {
        self.error
    }

    fn new(error: io::Error, state: NamespaceCommitState) -> Self {
        Self { error, state }
    }
}

impl std::fmt::Display for PublishFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "atomic publication {:?}: {}",
            self.state, self.error
        )
    }
}

impl std::error::Error for PublishFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

/// Publishes an unpublished staging directory without replacing any existing target.
/// On failure, the commit state distinguishes pre-rename rejection from a
/// post-rename durability error or an operating-system-indeterminate result.
pub fn publish_directory_noreplace(
    staging: &Path,
    destination: &Path,
) -> Result<(), PublishFailure> {
    platform::publish(staging, destination)
}

/// Publishes a flushed staging file in the same directory without replacing the destination.
#[cfg(windows)]
pub fn publish_file_noreplace(staging: &Path, destination: &Path) -> Result<(), PublishFailure> {
    platform::publish(staging, destination)
}

/// Holds the exact directory object across publication. Identity does not depend
/// on the staging name, and the retained handle prevents live inode reuse.
pub struct PinnedDirectory1013 {
    _file: std::fs::File,
    identity: [u8; 24],
}

impl PinnedDirectory1013 {
    pub fn open(path: &Path) -> io::Result<Self> {
        let metadata = std::fs::symlink_metadata(path)?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "publication identity needs real directory",
            ));
        }
        #[cfg(unix)]
        let (file, identity) = {
            use std::os::unix::fs::MetadataExt;
            let file = std::fs::File::open(path)?;
            let pinned = file.metadata()?;
            let current = std::fs::symlink_metadata(path)?;
            if !pinned.is_dir()
                || !current.is_dir()
                || current.file_type().is_symlink()
                || (metadata.dev(), metadata.ino()) != (pinned.dev(), pinned.ino())
                || (current.dev(), current.ino()) != (pinned.dev(), pinned.ino())
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "publication directory identity changed",
                ));
            }
            let mut identity = [0; 24];
            identity[..8].copy_from_slice(&pinned.dev().to_le_bytes());
            identity[8..16].copy_from_slice(&pinned.ino().to_le_bytes());
            (file, identity)
        };
        #[cfg(windows)]
        let (file, identity) = {
            use std::os::windows::{
                fs::{MetadataExt, OpenOptionsExt},
                io::AsRawHandle,
            };
            #[repr(C)]
            struct FileIdInfo {
                volume: u64,
                id: [u8; 16],
            }
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetFileInformationByHandleEx(
                    handle: *mut std::ffi::c_void,
                    class: i32,
                    out: *mut std::ffi::c_void,
                    size: u32,
                ) -> i32;
            }
            const BACKUP_SEMANTICS: u32 = 0x02000000;
            const OPEN_REPARSE_POINT: u32 = 0x00200000;
            const REPARSE_POINT: u32 = 0x400;
            let file = std::fs::OpenOptions::new()
                .read(true)
                .share_mode(7)
                .custom_flags(BACKUP_SEMANTICS | OPEN_REPARSE_POINT)
                .open(path)?;
            let pinned = file.metadata()?;
            if !pinned.is_dir() || pinned.file_attributes() & REPARSE_POINT != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "publication directory is a reparse point",
                ));
            }
            let mut info = FileIdInfo {
                volume: 0,
                id: [0; 16],
            };
            if unsafe {
                GetFileInformationByHandleEx(file.as_raw_handle(), 18, (&raw mut info).cast(), 24)
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            let mut identity = [0; 24];
            identity[..8].copy_from_slice(&info.volume.to_le_bytes());
            identity[8..].copy_from_slice(&info.id);
            (file, identity)
        };
        #[cfg(not(any(unix, windows)))]
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "directory identity unsupported",
        ));
        #[cfg(any(unix, windows))]
        Ok(Self {
            _file: file,
            identity,
        })
    }

    pub const fn identity(&self) -> [u8; 24] {
        self.identity
    }

    pub fn sync_all1020(&self) -> io::Result<()> {
        self._file.sync_all()
    }

    pub fn verify_path(&self, path: &Path) -> io::Result<()> {
        if Self::open(path)?.identity != self.identity {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "published directory differs from prepared object",
            ));
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{NamespaceCommitState, PublishFailure};
    use std::ffi::CString;
    use std::fs::File;
    use std::io;
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    pub(super) fn publish(staging: &Path, destination: &Path) -> Result<(), PublishFailure> {
        publish_with_sync(staging, destination, File::sync_all)
    }

    pub(super) fn publish_with_sync(
        staging: &Path,
        destination: &Path,
        sync_parent: impl FnOnce(&File) -> io::Result<()>,
    ) -> Result<(), PublishFailure> {
        let precommit = |error| PublishFailure::new(error, NamespaceCommitState::NotCommitted);
        let parent = staging.parent().ok_or_else(|| {
            precommit(io::Error::new(
                io::ErrorKind::InvalidInput,
                "staging has no parent",
            ))
        })?;
        if destination.parent() != Some(parent) {
            return Err(precommit(io::Error::new(
                io::ErrorKind::InvalidInput,
                "atomic publication requires the same parent directory",
            )));
        }
        let name = |path: &Path| {
            let name = path.file_name().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "path has no final component")
            })?;
            CString::new(name.as_bytes())
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in directory name"))
        };
        let old = name(staging).map_err(precommit)?;
        let new = name(destination).map_err(precommit)?;
        let parent_c = CString::new(parent.as_os_str().as_bytes())
            .map_err(|_| precommit(io::Error::new(io::ErrorKind::InvalidInput, "NUL in parent")))?;
        let raw = unsafe {
            libc::open(
                parent_c.as_ptr(),
                libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if raw < 0 {
            return Err(precommit(io::Error::last_os_error()));
        }
        let directory = unsafe { File::from_raw_fd(raw) };
        rename_and_sync(
            directory.as_raw_fd(),
            &old,
            directory.as_raw_fd(),
            &new,
            &directory,
            sync_parent,
        )
    }

    pub(super) fn rename_and_sync(
        source_fd: std::os::fd::RawFd,
        source_name: &std::ffi::CStr,
        destination_fd: std::os::fd::RawFd,
        destination_name: &std::ffi::CStr,
        destination_parent: &File,
        sync_parent: impl FnOnce(&File) -> io::Result<()>,
    ) -> Result<(), PublishFailure> {
        if unsafe {
            libc::renameat2(
                source_fd,
                source_name.as_ptr(),
                destination_fd,
                destination_name.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        } != 0
        {
            return Err(PublishFailure::new(
                io::Error::last_os_error(),
                NamespaceCommitState::NotCommitted,
            ));
        }
        sync_parent(destination_parent)
            .map_err(|error| PublishFailure::new(error, NamespaceCommitState::Committed))
    }
}

#[cfg(windows)]
mod platform {
    use super::{NamespaceCommitState, PublishFailure};
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(old: *const u16, new: *const u16, flags: u32) -> i32;
    }

    fn wide(path: &Path) -> io::Result<Vec<u16>> {
        let mut chars: Vec<u16> = path.as_os_str().encode_wide().collect();
        if chars.contains(&0) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"));
        }
        chars.push(0);
        Ok(chars)
    }

    pub(super) fn publish(staging: &Path, destination: &Path) -> Result<(), PublishFailure> {
        let precommit = |error| PublishFailure::new(error, NamespaceCommitState::NotCommitted);
        if staging.parent() != destination.parent() {
            return Err(precommit(io::Error::new(
                io::ErrorKind::InvalidInput,
                "different parents",
            )));
        }
        let old = wide(staging).map_err(precommit)?;
        let new = wide(destination).map_err(precommit)?;
        const MOVEFILE_WRITE_THROUGH: u32 = 0x0000_0008;
        // Windows offers no definitive commit-state distinction on syscall failure.
        let result = unsafe { MoveFileExW(old.as_ptr(), new.as_ptr(), MOVEFILE_WRITE_THROUGH) };
        if result != 0 {
            Ok(())
        } else {
            Err(PublishFailure::new(
                io::Error::last_os_error(),
                NamespaceCommitState::Indeterminate,
            ))
        }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod platform {
    use super::{NamespaceCommitState, PublishFailure};
    use std::io;
    use std::path::Path;

    pub(super) fn publish(_: &Path, _: &Path) -> Result<(), PublishFailure> {
        Err(PublishFailure::new(
            io::Error::new(io::ErrorKind::Unsupported, "atomic no-replace unsupported"),
            NamespaceCommitState::NotCommitted,
        ))
    }
}

#[cfg(test)]
mod tests;

/// Reuses an orphaned, destination-bound Linux publication claim only after
/// the original installer reauthenticates its signed/native source bytes.
/// Returns false when there is no recoverable claim.
#[cfg(target_os = "linux")]
pub fn reconcile_owned_directory_noreplace(
    destination: &Path,
    validate: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<bool, PublishFailure> {
    owned_staging_publish::reconcile(destination, validate)
}

#[cfg(target_os = "linux")]
mod owned_staging_cleanup;
#[cfg(target_os = "linux")]
pub use owned_staging_cleanup::cleanup_owned_staging_directory;

#[cfg(target_os = "linux")]
mod owned_staging_publish;

/// Atomically claims the exact verified staging inode inside a private,
/// descriptor-pinned lease and publishes it without replacing the target.
#[cfg(target_os = "linux")]
pub fn publish_owned_directory_noreplace(
    staging: &Path,
    destination: &Path,
    expected_device: u64,
    expected_inode: u64,
) -> Result<(), PublishFailure> {
    owned_staging_publish::publish(staging, destination, expected_device, expected_inode)
}

/// Publication with the exact parent and stage identities retained by the
/// caller's durable intention. The Linux publisher verifies the *actual*
/// descriptor used for the final rename, not a second path observation.
#[cfg(target_os = "linux")]
pub fn publish_pinned_directory_noreplace1013(
    staging: &Path,
    destination: &Path,
    parent: [u8; 24],
    stage: [u8; 24],
) -> Result<(), PublishFailure> {
    if stage[16..] != [0; 8] || parent[16..] != [0; 8] {
        return Err(PublishFailure::new(
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid Linux publication identity",
            ),
            NamespaceCommitState::NotCommitted,
        ));
    }
    let device = u64::from_le_bytes(stage[..8].try_into().unwrap());
    let inode = u64::from_le_bytes(stage[8..16].try_into().unwrap());
    owned_staging_publish::publish_with_parent1013(
        staging,
        destination,
        device,
        inode,
        Some(parent),
        || {},
        || {},
        std::fs::File::sync_all,
    )
}

#[cfg(target_os = "linux")]
pub fn reconcile_pinned_directory_noreplace1013(
    destination: &Path,
    parent: [u8; 24],
    validate: impl FnOnce(&Path, [u8; 24]) -> io::Result<()>,
) -> Result<bool, PublishFailure> {
    owned_staging_publish::reconcile_with_parent1013(destination, Some(parent), validate)
}
