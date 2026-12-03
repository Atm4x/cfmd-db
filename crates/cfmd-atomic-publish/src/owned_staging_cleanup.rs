use std::ffi::{CStr, CString};
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static QUARANTINE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(super) fn c_name(name: &std::ffi::OsStr) -> io::Result<CString> {
    CString::new(name.as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in namespace component"))
}

pub(super) fn open_directory(path: &Path) -> io::Result<File> {
    let path = c_name(path.as_os_str())?;
    let fd = unsafe {
        libc::open(
            path.as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { File::from_raw_fd(fd) })
}

pub(super) fn stat_entry(parent: RawFd, name: &CStr) -> io::Result<libc::stat> {
    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    if unsafe {
        libc::fstatat(
            parent,
            name.as_ptr(),
            stat.as_mut_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { stat.assume_init() })
}

pub(super) fn is_owned_directory(
    metadata: &libc::stat,
    expected_device: u64,
    expected_inode: u64,
) -> bool {
    (metadata.st_mode & libc::S_IFMT) == libc::S_IFDIR
        && metadata.st_dev == expected_device
        && metadata.st_ino == expected_inode
}

pub(super) fn rename_noreplace(
    source_fd: RawFd,
    source: &CStr,
    destination_fd: RawFd,
    destination: &CStr,
) -> io::Result<()> {
    if unsafe {
        libc::renameat2(
            source_fd,
            source.as_ptr(),
            destination_fd,
            destination.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

struct DirectoryStream(*mut libc::DIR);

impl Drop for DirectoryStream {
    fn drop(&mut self) {
        unsafe { libc::closedir(self.0) };
    }
}

fn directory_entries(directory_fd: RawFd) -> io::Result<Vec<CString>> {
    let duplicate = unsafe { libc::fcntl(directory_fd, libc::F_DUPFD_CLOEXEC, 0) };
    if duplicate < 0 {
        return Err(io::Error::last_os_error());
    }
    let dir = unsafe { libc::fdopendir(duplicate) };
    if dir.is_null() {
        let error = io::Error::last_os_error();
        unsafe { libc::close(duplicate) };
        return Err(error);
    }
    let stream = DirectoryStream(dir);
    let mut entries = Vec::new();
    loop {
        unsafe { *libc::__errno_location() = 0 };
        let item = unsafe { libc::readdir(stream.0) };
        if item.is_null() {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(0) {
                return Err(error);
            }
            break;
        }
        let name = unsafe { CStr::from_ptr((*item).d_name.as_ptr()) };
        if name.to_bytes() != b"." && name.to_bytes() != b".." {
            entries.push(name.to_owned());
        }
    }
    Ok(entries)
}

fn delete_children_anchored(directory_fd: RawFd) -> io::Result<()> {
    for name in directory_entries(directory_fd)? {
        let entry = stat_entry(directory_fd, &name)?;
        if entry.st_mode & libc::S_IFMT == libc::S_IFDIR {
            let child_raw = unsafe {
                libc::openat(
                    directory_fd,
                    name.as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                )
            };
            if child_raw < 0 {
                return Err(io::Error::last_os_error());
            }
            let child = unsafe { File::from_raw_fd(child_raw) };
            delete_children_anchored(child.as_raw_fd())?;
            if unsafe { libc::unlinkat(directory_fd, name.as_ptr(), libc::AT_REMOVEDIR) } != 0 {
                return Err(io::Error::last_os_error());
            }
        } else if unsafe { libc::unlinkat(directory_fd, name.as_ptr(), 0) } != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

fn delete_owned_tree(quarantine_fd: &File, device: u64, inode: u64) -> io::Result<()> {
    let owned_raw = unsafe {
        libc::openat(
            quarantine_fd.as_raw_fd(),
            c"owned".as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if owned_raw < 0 {
        return Err(io::Error::last_os_error());
    }
    let owned_fd = unsafe { File::from_raw_fd(owned_raw) };
    let owned_meta = owned_fd.metadata()?;
    if owned_meta.dev() != device || owned_meta.ino() != inode {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "pinned quarantine ownership changed",
        ));
    }
    delete_children_anchored(owned_fd.as_raw_fd())?;
    drop(owned_fd);
    if unsafe {
        libc::unlinkat(
            quarantine_fd.as_raw_fd(),
            c"owned".as_ptr(),
            libc::AT_REMOVEDIR,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn owned_staging_cleanup_inner(
    staging: &Path,
    device: u64,
    inode: u64,
    before_quarantine: impl FnOnce(),
) -> io::Result<bool> {
    let parent = staging
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "staging has no parent"))?;
    let staging_name = c_name(staging.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "staging has no directory name")
    })?)?;
    let directory = open_directory(parent)?;
    if !is_owned_directory(
        &stat_entry(directory.as_raw_fd(), &staging_name)?,
        device,
        inode,
    ) {
        return Ok(false);
    }

    let mut quarantine = None;
    for _ in 0..64 {
        let sequence = QUARANTINE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let candidate = CString::new(format!(".cfmd-cleanup-{}-{sequence}", std::process::id()))
            .expect("quarantine name has no NUL");
        if unsafe { libc::mkdirat(directory.as_raw_fd(), candidate.as_ptr(), 0o700) } == 0 {
            quarantine = Some(candidate);
            break;
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::AlreadyExists {
            return Err(io::Error::last_os_error());
        }
    }
    let quarantine_name = quarantine.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "no unique quarantine name available",
        )
    })?;
    let raw = unsafe {
        libc::openat(
            directory.as_raw_fd(),
            quarantine_name.as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    let quarantine_fd = unsafe { File::from_raw_fd(raw) };
    let quarantine_meta = quarantine_fd.metadata()?;
    if quarantine_meta.uid() != unsafe { libc::geteuid() } || quarantine_meta.mode() & 0o077 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "quarantine directory is not private to the process owner",
        ));
    }
    let owned = c"owned";
    before_quarantine();
    rename_noreplace(
        directory.as_raw_fd(),
        &staging_name,
        quarantine_fd.as_raw_fd(),
        owned,
    )?;

    let moved = stat_entry(quarantine_fd.as_raw_fd(), owned)?;
    let owned_match = is_owned_directory(&moved, device, inode);
    if owned_match {
        delete_owned_tree(&quarantine_fd, device, inode)?;
    } else {
        // A substituted inode may be moved, but must never be recursively deleted.
        // Restore its original name when the namespace is still free.
        let _ = rename_noreplace(
            quarantine_fd.as_raw_fd(),
            owned,
            directory.as_raw_fd(),
            &staging_name,
        );
    }

    // Removing the quarantine entry by name requires a parent that other UIDs
    // cannot modify. In a shared parent, leave a private empty quarantine marker
    // rather than risk unlinking an unrelated concurrently substituted directory.
    let parent_meta = directory.metadata()?;
    if parent_meta.uid() == unsafe { libc::geteuid() }
        && parent_meta.mode() & 0o022 == 0
        && stat_entry(directory.as_raw_fd(), &quarantine_name).is_ok_and(|actual| {
            is_owned_directory(&actual, quarantine_meta.dev(), quarantine_meta.ino())
        })
    {
        let _ = unsafe {
            libc::unlinkat(
                directory.as_raw_fd(),
                quarantine_name.as_ptr(),
                libc::AT_REMOVEDIR,
            )
        };
    }
    Ok(owned_match)
}

/// Quarantines the current namespace entry atomically, validates its inode under
/// a private pinned directory, and only then recursively removes owned bytes.
/// Returns false if the original staging inode was replaced. The directory may
/// remain after an error or in a writable parent; this is fail-closed cleanup.
pub fn cleanup_owned_staging_directory(
    staging: &Path,
    expected_device: u64,
    expected_inode: u64,
) -> io::Result<bool> {
    owned_staging_cleanup_inner(staging, expected_device, expected_inode, || {})
}

#[cfg(test)]
pub(crate) fn cleanup_with_swap_hook(
    staging: &Path,
    device: u64,
    inode: u64,
    swap: impl FnOnce(),
) -> io::Result<bool> {
    owned_staging_cleanup_inner(staging, device, inode, swap)
}
