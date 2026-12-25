use super::owned_staging_cleanup::{
    c_name, is_owned_directory, open_directory, rename_noreplace, stat_entry,
};
use super::{NamespaceCommitState, PublishFailure};
use sha2::{Digest, Sha256};
use std::ffi::CString;
use std::fs::{self, File};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static LEASE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn precommit(error: io::Error) -> PublishFailure {
    PublishFailure::new(error, NamespaceCommitState::NotCommitted)
}

struct PinnedLease {
    parent: File,
    parent_name: CString,
    lease: File,
    device: u64,
    inode: u64,
}

fn lease_prefix(destination: &std::ffi::CStr) -> String {
    let digest = Sha256::digest(destination.to_bytes());
    let mut prefix = String::from(".cfmd-publication-v2-");
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut prefix, "{byte:02x}").expect("writing into String cannot fail");
    }
    prefix.push('-');
    prefix
}

impl PinnedLease {
    fn create(parent: File, destination: &std::ffi::CStr) -> io::Result<Self> {
        for _ in 0..64 {
            let sequence = LEASE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let name = CString::new(format!(
                "{}{}-{sequence}",
                lease_prefix(destination),
                std::process::id()
            ))
            .expect("generated lease name is valid");
            if unsafe { libc::mkdirat(parent.as_raw_fd(), name.as_ptr(), 0o700) } != 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::AlreadyExists {
                    continue;
                }
                return Err(error);
            }
            let raw = unsafe {
                libc::openat(
                    parent.as_raw_fd(),
                    name.as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                )
            };
            if raw < 0 {
                return Err(io::Error::last_os_error());
            }
            let lease = unsafe { File::from_raw_fd(raw) };
            if unsafe { libc::flock(lease.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                return Err(io::Error::last_os_error());
            }
            let metadata = lease.metadata()?;
            if metadata.uid() != unsafe { libc::geteuid() } || metadata.mode() & 0o077 != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "publication lease is not private to the process owner",
                ));
            }
            return Ok(Self {
                parent,
                parent_name: name,
                lease,
                device: metadata.dev(),
                inode: metadata.ino(),
            });
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "no unique publication lease available",
        ))
    }

    fn restore(&self, staging_name: &std::ffi::CStr) {
        let _ = rename_noreplace(
            self.lease.as_raw_fd(),
            c"owned",
            self.parent.as_raw_fd(),
            staging_name,
        );
    }
}

impl Drop for PinnedLease {
    fn drop(&mut self) {
        let Ok(parent) = self.parent.metadata() else {
            return;
        };
        if parent.uid() != unsafe { libc::geteuid() } || parent.mode() & 0o022 != 0 {
            return;
        }
        if stat_entry(self.parent.as_raw_fd(), &self.parent_name)
            .is_ok_and(|entry| is_owned_directory(&entry, self.device, self.inode))
        {
            let _ = unsafe {
                libc::unlinkat(
                    self.parent.as_raw_fd(),
                    self.parent_name.as_ptr(),
                    libc::AT_REMOVEDIR,
                )
            };
        }
    }
}

pub(super) fn publish(
    staging: &Path,
    destination: &Path,
    expected_device: u64,
    expected_inode: u64,
) -> Result<(), PublishFailure> {
    publish_with_hooks(
        staging,
        destination,
        expected_device,
        expected_inode,
        || {},
        || {},
        File::sync_all,
    )
}

pub(super) fn publish_with_hooks(
    staging: &Path,
    destination: &Path,
    expected_device: u64,
    expected_inode: u64,
    before_claim: impl FnOnce(),
    after_claim: impl FnOnce(),
    sync_parent: impl FnOnce(&File) -> io::Result<()>,
) -> Result<(), PublishFailure> {
    publish_with_parent1013(
        staging,
        destination,
        expected_device,
        expected_inode,
        None,
        before_claim,
        after_claim,
        sync_parent,
    )
}

pub(super) fn publish_with_parent1013(
    staging: &Path,
    destination: &Path,
    expected_device: u64,
    expected_inode: u64,
    expected_parent: Option<[u8; 24]>,
    before_claim: impl FnOnce(),
    after_claim: impl FnOnce(),
    sync_parent: impl FnOnce(&File) -> io::Result<()>,
) -> Result<(), PublishFailure> {
    let parent_path = staging.parent().ok_or_else(|| {
        precommit(io::Error::new(
            io::ErrorKind::InvalidInput,
            "staging has no parent",
        ))
    })?;
    if destination.parent() != Some(parent_path) {
        return Err(precommit(io::Error::new(
            io::ErrorKind::InvalidInput,
            "publication requires the same parent directory",
        )));
    }
    let stage_name = c_name(staging.file_name().ok_or_else(|| {
        precommit(io::Error::new(
            io::ErrorKind::InvalidInput,
            "staging has no name",
        ))
    })?)
    .map_err(precommit)?;
    let target_name = c_name(destination.file_name().ok_or_else(|| {
        precommit(io::Error::new(
            io::ErrorKind::InvalidInput,
            "target has no name",
        ))
    })?)
    .map_err(precommit)?;
    let parent = open_directory(parent_path).map_err(precommit)?;
    require_parent1013(&parent, expected_parent)?;
    let pinned = PinnedLease::create(parent, &target_name).map_err(precommit)?;

    before_claim();
    rename_noreplace(
        pinned.parent.as_raw_fd(),
        &stage_name,
        pinned.lease.as_raw_fd(),
        c"owned",
    )
    .map_err(precommit)?;
    if let Err(error) = pinned
        .lease
        .sync_all()
        .and_then(|()| pinned.parent.sync_all())
    {
        pinned.restore(&stage_name);
        return Err(precommit(error));
    }
    #[cfg(feature = "crash-injection-test")]
    if std::env::var_os("CFMD_CONT908_KILL_AFTER_CLAIM").is_some() {
        unsafe { libc::raise(libc::SIGKILL) };
    }
    after_claim();
    let actual = stat_entry(pinned.lease.as_raw_fd(), c"owned");
    if !actual.is_ok_and(|metadata| is_owned_directory(&metadata, expected_device, expected_inode))
    {
        pinned.restore(&stage_name);
        return Err(precommit(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "publication staging inode differs from validated source",
        )));
    }
    let result = super::platform::rename_and_sync(
        pinned.lease.as_raw_fd(),
        c"owned",
        pinned.parent.as_raw_fd(),
        &target_name,
        &pinned.parent,
        |parent| {
            pinned.lease.sync_all()?;
            sync_parent(parent)
        },
    );
    if result.as_ref().is_err_and(|failure| {
        failure.namespace_commit_state() == NamespaceCommitState::NotCommitted
    }) {
        pinned.restore(&stage_name);
    }
    result
}

/// Reconciles at most one uncommitted, process-orphaned claim for this exact
/// destination. The caller must reauthenticate the bytes and native state in
/// `validate` before they can enter the public namespace. This function never
/// removes an unvalidated claim or replaces an existing destination.
fn unix_identity1013(device: u64, inode: u64) -> [u8; 24] {
    let mut identity = [0; 24];
    identity[..8].copy_from_slice(&device.to_le_bytes());
    identity[8..16].copy_from_slice(&inode.to_le_bytes());
    identity
}

fn require_parent1013(parent: &File, expected: Option<[u8; 24]>) -> Result<(), PublishFailure> {
    if let Some(expected) = expected {
        let metadata = parent.metadata().map_err(precommit)?;
        if unix_identity1013(metadata.dev(), metadata.ino()) != expected {
            return Err(precommit(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "publication parent differs from durable target intention",
            )));
        }
    }
    Ok(())
}

fn find_orphan(
    parent_path: &Path,
    target_name: &std::ffi::CStr,
    expected_parent: Option<[u8; 24]>,
) -> Result<Option<(PinnedLease, PathBuf)>, PublishFailure> {
    let prefix = lease_prefix(target_name);
    let parent = open_directory(parent_path).map_err(precommit)?;
    require_parent1013(&parent, expected_parent)?;
    let parent_meta = parent.metadata().map_err(precommit)?;
    let pathname_meta = fs::symlink_metadata(parent_path).map_err(precommit)?;
    if parent_meta.dev() != pathname_meta.dev() || parent_meta.ino() != pathname_meta.ino() {
        return Err(precommit(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "lease parent pathname changed before recovery",
        )));
    }
    let mut candidate: Option<(CString, File, u64, u64, PathBuf)> = None;
    for item in fs::read_dir(parent_path).map_err(precommit)? {
        let item = item.map_err(precommit)?;
        let basename = item.file_name();
        let Some(suffix) = basename.as_bytes().strip_prefix(prefix.as_bytes()) else {
            continue;
        };
        let Ok(suffix) = std::str::from_utf8(suffix) else {
            continue;
        };
        let Some((pid, sequence)) = suffix.split_once('-') else {
            continue;
        };
        if !pid.bytes().all(|c| c.is_ascii_digit())
            || !sequence.bytes().all(|c| c.is_ascii_digit())
            || pid.is_empty()
            || sequence.is_empty()
        {
            continue;
        }
        let name = c_name(&basename).map_err(precommit)?;
        let raw = unsafe {
            libc::openat(
                parent.as_raw_fd(),
                name.as_ptr(),
                libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if raw < 0 {
            if matches!(io::Error::last_os_error().kind(), io::ErrorKind::NotFound) {
                continue;
            }
            return Err(precommit(io::Error::last_os_error()));
        }
        let lease = unsafe { File::from_raw_fd(raw) };
        let metadata = lease.metadata().map_err(precommit)?;
        if metadata.uid() != unsafe { libc::geteuid() } || metadata.mode() & 0o077 != 0 {
            return Err(precommit(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "nonprivate publication lease blocks reconciliation",
            )));
        }
        if unsafe { libc::flock(lease.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            if io::Error::last_os_error().raw_os_error() == Some(libc::EWOULDBLOCK) {
                continue;
            }
            return Err(precommit(io::Error::last_os_error()));
        }
        let Ok(owned) = stat_entry(lease.as_raw_fd(), c"owned") else {
            continue;
        };
        if (owned.st_mode & libc::S_IFMT) != libc::S_IFDIR {
            return Err(precommit(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "publication lease contains non-directory candidate",
            )));
        }
        if candidate.is_some() {
            return Err(precommit(io::Error::new(
                io::ErrorKind::InvalidData,
                "multiple orphan publication claims for the same receiver",
            )));
        }
        candidate = Some((
            name,
            lease,
            metadata.dev(),
            metadata.ino(),
            parent_path.join(basename).join("owned"),
        ));
    }
    let Some((parent_name, lease, device, inode, staged_path)) = candidate else {
        return Ok(None);
    };
    let pinned = PinnedLease {
        parent,
        parent_name,
        lease,
        device,
        inode,
    };
    Ok(Some((pinned, staged_path)))
}

pub(super) fn reconcile(
    destination: &Path,
    validate: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<bool, PublishFailure> {
    reconcile_with_parent1013(destination, None, |path, _| validate(path))
}

pub(super) fn reconcile_with_parent1013(
    destination: &Path,
    expected_parent: Option<[u8; 24]>,
    validate: impl FnOnce(&Path, [u8; 24]) -> io::Result<()>,
) -> Result<bool, PublishFailure> {
    let parent_path = destination.parent().ok_or_else(|| {
        precommit(io::Error::new(
            io::ErrorKind::InvalidInput,
            "target has no parent",
        ))
    })?;
    let target_name = c_name(destination.file_name().ok_or_else(|| {
        precommit(io::Error::new(
            io::ErrorKind::InvalidInput,
            "target has no name",
        ))
    })?)
    .map_err(precommit)?;
    let Some((pinned, staged_path)) = find_orphan(parent_path, &target_name, expected_parent)?
    else {
        return Ok(false);
    };
    let original = stat_entry(pinned.lease.as_raw_fd(), c"owned").map_err(precommit)?;
    validate(
        &staged_path,
        unix_identity1013(original.st_dev, original.st_ino),
    )
    .map_err(precommit)?;
    let lease_now =
        stat_entry(pinned.parent.as_raw_fd(), &pinned.parent_name).map_err(precommit)?;
    let owned_now = stat_entry(pinned.lease.as_raw_fd(), c"owned").map_err(precommit)?;
    if !is_owned_directory(&lease_now, pinned.device, pinned.inode)
        || !is_owned_directory(&owned_now, original.st_dev, original.st_ino)
    {
        return Err(precommit(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "orphan lease identity changed during authentication",
        )));
    }
    super::platform::rename_and_sync(
        pinned.lease.as_raw_fd(),
        c"owned",
        pinned.parent.as_raw_fd(),
        &target_name,
        &pinned.parent,
        |parent| {
            pinned.lease.sync_all()?;
            parent.sync_all()
        },
    )?;
    Ok(true)
}
