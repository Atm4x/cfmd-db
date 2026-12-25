use super::publish_directory_noreplace;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

struct Root(PathBuf);

impl Root {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "cfmd-noreplace-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&dir).expect("make root");
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn directory_conflict_is_preserved() {
    let root = Root::new("directory");
    let staging = root.path().join("stage");
    let target = root.path().join("target");
    fs::create_dir(&staging).unwrap();
    fs::create_dir(&target).unwrap();
    fs::write(staging.join("winner"), b"stage").unwrap();
    fs::write(target.join("sentinel"), b"unchanged").unwrap();
    assert!(publish_directory_noreplace(&staging, &target).is_err());
    assert!(staging.join("winner").exists());
    assert_eq!(fs::read(target.join("sentinel")).unwrap(), b"unchanged");
}

#[cfg(unix)]
#[test]
fn dangling_symlink_conflict_is_preserved() {
    use std::os::unix::fs::symlink;
    let root = Root::new("symlink");
    let staging = root.path().join("stage");
    let target = root.path().join("target");
    fs::create_dir(&staging).unwrap();
    symlink(root.path().join("nonexistent"), &target).unwrap();
    assert!(publish_directory_noreplace(&staging, &target).is_err());
    assert!(
        fs::symlink_metadata(&target)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(staging.is_dir());
}

#[cfg(unix)]
#[test]
fn symlinked_parent_cannot_redirect_publication() {
    use std::os::unix::fs::symlink;
    let root = Root::new("linked-parent");
    let real_parent = root.path().join("real");
    fs::create_dir(&real_parent).unwrap();
    fs::create_dir(real_parent.join("stage")).unwrap();
    let linked_parent = root.path().join("linked");
    symlink(&real_parent, &linked_parent).unwrap();
    assert!(
        publish_directory_noreplace(&linked_parent.join("stage"), &linked_parent.join("target"),)
            .is_err()
    );
    assert!(real_parent.join("stage").is_dir());
    assert!(!real_parent.join("target").exists());
}

#[test]
fn multiprocess_worker() {
    let Ok(stage) = std::env::var("CFMD_ATOMIC_TEST_STAGE") else {
        return;
    };
    let destination = std::env::var("CFMD_ATOMIC_TEST_TARGET").unwrap();
    let release = std::env::var("CFMD_ATOMIC_TEST_RELEASE").unwrap();
    let outcome = std::env::var("CFMD_ATOMIC_TEST_OUTCOME").unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    while !Path::new(&release).exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "release barrier timed out"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    let result = publish_directory_noreplace(Path::new(&stage), Path::new(&destination));
    fs::write(outcome, if result.is_ok() { "won" } else { "lost" }).unwrap();
    if let Err(failure) = result {
        let error = failure.into_io_error();
        assert!(
            matches!(error.kind(), std::io::ErrorKind::AlreadyExists)
                || matches!(error.raw_os_error(), Some(17 | 183)),
            "unexpected no-replace error: {error}"
        );
    }
}

#[cfg(any(target_os = "linux", windows))]
#[test]
fn sixteen_independent_processes_three_rounds() {
    for round in 0..3 {
        let root = Root::new(&format!("processes-{round}"));
        let target = root.path().join("public");
        let release = root.path().join("release");
        let executable = std::env::current_exe().unwrap();
        let mut children = Vec::new();
        for index in 0..16 {
            let stage = root.path().join(format!("stage-{index}"));
            fs::create_dir(&stage).unwrap();
            fs::write(stage.join("owner"), index.to_string()).unwrap();
            let outcome = root.path().join(format!("outcome-{index}"));
            let child = Command::new(&executable)
                .args(["--exact", "tests::multiprocess_worker", "--nocapture"])
                .env("CFMD_ATOMIC_TEST_STAGE", &stage)
                .env("CFMD_ATOMIC_TEST_TARGET", &target)
                .env("CFMD_ATOMIC_TEST_RELEASE", &release)
                .env("CFMD_ATOMIC_TEST_OUTCOME", &outcome)
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            children.push((child, stage, outcome));
        }
        fs::write(&release, b"go").unwrap();
        let mut winners = 0;
        for (child, _, _) in &mut children {
            let status = child.wait().expect("child wait");
            assert!(status.success(), "child process failed: {status}");
        }
        for (_, stage, outcome) in &children {
            if fs::read_to_string(outcome).unwrap() == "won" {
                winners += 1;
                assert!(!stage.exists());
            } else {
                assert!(stage.is_dir());
            }
        }
        assert_eq!(winners, 1, "exactly one public target per round");
        assert!(target.join("owner").exists());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn post_rename_parent_sync_failure_is_reported_as_committed() {
    use super::NamespaceCommitState;
    let root = Root::new("post-rename-sync-error");
    let stage = root.path().join("staged");
    let target = root.path().join("public");
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join("original"), b"signed-staged-directory").unwrap();
    let failure = super::platform::publish_with_sync(&stage, &target, |_| {
        Err(std::io::Error::other("injected parent fsync failure"))
    })
    .expect_err("the injected post-commit sync error must fail publication acknowledgement");
    assert_eq!(
        failure.namespace_commit_state(),
        NamespaceCommitState::Committed
    );
    assert!(target.is_dir(), "the namespace commit already happened");
    assert!(!stage.exists());
    assert_eq!(
        fs::read(target.join("original")).unwrap(),
        b"signed-staged-directory"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn pre_rename_conflict_remains_uncommitted() {
    use super::NamespaceCommitState;
    let root = Root::new("pre-rename-conflict");
    let stage = root.path().join("staged");
    let target = root.path().join("public");
    fs::create_dir(&stage).unwrap();
    fs::create_dir(&target).unwrap();
    let failure = super::platform::publish_with_sync(&stage, &target, |_| {
        panic!("sync must not execute without successful rename")
    })
    .expect_err("conflict");
    assert_eq!(
        failure.namespace_commit_state(),
        NamespaceCommitState::NotCommitted
    );
    assert!(stage.exists());
    assert!(target.exists());
}

#[cfg(target_os = "linux")]
#[test]
fn owned_staging_quarantine_deletes_only_pinned_inode() {
    use std::os::unix::fs::MetadataExt;
    let root = Root::new("owned-quarantine");
    let stage = root.path().join("signed-stage");
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join("signed-material"), b"original").unwrap();
    let meta = fs::symlink_metadata(&stage).unwrap();
    assert!(super::cleanup_owned_staging_directory(&stage, meta.dev(), meta.ino()).unwrap());
    assert!(!stage.exists());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[cfg(target_os = "linux")]
#[test]
fn owned_staging_quarantine_never_deletes_swapped_foreign_tree() {
    use std::os::unix::fs::MetadataExt;
    let root = Root::new("swap-between-check-and-quarantine");
    let stage = root.path().join("signed-stage");
    let saved = root.path().join("detached-original");
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join("signed-material"), b"original").unwrap();
    let meta = fs::symlink_metadata(&stage).unwrap();
    let cleaned = super::owned_staging_cleanup::cleanup_with_swap_hook(
        &stage,
        meta.dev(),
        meta.ino(),
        || {
            fs::rename(&stage, &saved).unwrap();
            fs::create_dir(&stage).unwrap();
            fs::write(stage.join("foreign-sentinel"), b"unmodified").unwrap();
        },
    )
    .unwrap();
    assert!(
        !cleaned,
        "different inode must never be recursively deleted"
    );
    assert_eq!(
        fs::read(stage.join("foreign-sentinel")).unwrap(),
        b"unmodified"
    );
    assert_eq!(
        fs::read(saved.join("signed-material")).unwrap(),
        b"original"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn owned_staging_quarantine_in_shared_parent_leaves_only_private_empty_marker() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let root = Root::new("shared-parent");
    fs::set_permissions(root.path(), fs::Permissions::from_mode(0o777)).unwrap();
    let stage = root.path().join("stage");
    let foreign = root.path().join("foreign");
    fs::create_dir(&stage).unwrap();
    fs::create_dir(&foreign).unwrap();
    fs::write(stage.join("owned"), b"signed").unwrap();
    fs::write(foreign.join("sentinel"), b"never-delete").unwrap();
    let meta = fs::symlink_metadata(&stage).unwrap();
    assert!(super::cleanup_owned_staging_directory(&stage, meta.dev(), meta.ino()).unwrap());
    assert!(!stage.exists());
    assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"never-delete");
    let mut private_markers = 0;
    for entry in fs::read_dir(root.path()).unwrap().flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(".cfmd-cleanup-")
        {
            private_markers += 1;
            assert_eq!(fs::read_dir(entry.path()).unwrap().count(), 0);
            assert_eq!(fs::metadata(entry.path()).unwrap().mode() & 0o777, 0o700);
        }
    }
    assert_eq!(private_markers, 1);
}

#[cfg(target_os = "linux")]
#[test]
fn owned_staging_quarantine_does_not_follow_nested_symlink() {
    use std::os::unix::fs::{MetadataExt, symlink};
    let root = Root::new("nested-symlink");
    let stage = root.path().join("stage");
    let foreign = root.path().join("foreign");
    fs::create_dir(&stage).unwrap();
    fs::create_dir(&foreign).unwrap();
    fs::create_dir(stage.join("nested")).unwrap();
    fs::write(stage.join("nested").join("signed"), b"signed").unwrap();
    fs::write(foreign.join("sentinel"), b"not-ours").unwrap();
    symlink(&foreign, stage.join("foreign-link")).unwrap();
    let meta = fs::symlink_metadata(&stage).unwrap();
    assert!(super::cleanup_owned_staging_directory(&stage, meta.dev(), meta.ino()).unwrap());
    assert!(!stage.exists());
    assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"not-ours");
}

#[cfg(target_os = "linux")]
#[test]
fn owned_publication_rejects_foreign_stage_swapped_before_atomic_claim() {
    use super::NamespaceCommitState;
    use std::os::unix::fs::MetadataExt;
    let root = Root::new("owned-positive-preclaim-swap");
    let staging = root.path().join("staging");
    let detached = root.path().join("original-detached");
    let target = root.path().join("receiver");
    fs::create_dir(&staging).unwrap();
    fs::write(staging.join("signed"), b"original").unwrap();
    let metadata = fs::symlink_metadata(&staging).unwrap();
    let failed = super::owned_staging_publish::publish_with_hooks(
        &staging,
        &target,
        metadata.dev(),
        metadata.ino(),
        || {
            fs::rename(&staging, &detached).unwrap();
            fs::create_dir(&staging).unwrap();
            fs::write(staging.join("foreign"), b"untouched").unwrap();
        },
        || {},
        std::fs::File::sync_all,
    )
    .unwrap_err();
    assert_eq!(
        failed.namespace_commit_state(),
        NamespaceCommitState::NotCommitted
    );
    assert!(!target.exists());
    assert_eq!(fs::read(staging.join("foreign")).unwrap(), b"untouched");
    assert_eq!(fs::read(detached.join("signed")).unwrap(), b"original");
}

#[cfg(target_os = "linux")]
#[test]
fn owned_publication_pins_exact_source_despite_post_claim_public_name_swap() {
    use std::os::unix::fs::MetadataExt;
    let root = Root::new("owned-positive-postclaim-swap");
    let staging = root.path().join("staging");
    let target = root.path().join("receiver");
    fs::create_dir(&staging).unwrap();
    fs::write(staging.join("signed"), b"original").unwrap();
    let metadata = fs::symlink_metadata(&staging).unwrap();
    super::owned_staging_publish::publish_with_hooks(
        &staging,
        &target,
        metadata.dev(),
        metadata.ino(),
        || {},
        || {
            fs::create_dir(&staging).unwrap();
            fs::write(staging.join("foreign"), b"untouched").unwrap();
        },
        std::fs::File::sync_all,
    )
    .unwrap();
    assert_eq!(fs::read(target.join("signed")).unwrap(), b"original");
    assert_eq!(fs::read(staging.join("foreign")).unwrap(), b"untouched");
    assert_eq!(fs::symlink_metadata(&target).unwrap().ino(), metadata.ino());
}

#[cfg(target_os = "linux")]
#[test]
fn owned_publication_conflict_restores_validated_stage_without_replacing_target() {
    use super::NamespaceCommitState;
    use std::os::unix::fs::MetadataExt;
    let root = Root::new("owned-positive-target-conflict");
    let staging = root.path().join("staging");
    let target = root.path().join("receiver");
    fs::create_dir(&staging).unwrap();
    fs::create_dir(&target).unwrap();
    fs::write(staging.join("signed"), b"original").unwrap();
    fs::write(target.join("foreign"), b"untouched").unwrap();
    let metadata = fs::symlink_metadata(&staging).unwrap();
    let failed =
        super::publish_owned_directory_noreplace(&staging, &target, metadata.dev(), metadata.ino())
            .unwrap_err();
    assert_eq!(
        failed.namespace_commit_state(),
        NamespaceCommitState::NotCommitted
    );
    assert_eq!(fs::read(target.join("foreign")).unwrap(), b"untouched");
    assert_eq!(fs::read(staging.join("signed")).unwrap(), b"original");
    assert_eq!(
        fs::symlink_metadata(&staging).unwrap().ino(),
        metadata.ino()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn owned_publication_postcommit_sync_error_preserves_receiver() {
    use super::NamespaceCommitState;
    use std::os::unix::fs::MetadataExt;
    let root = Root::new("owned-positive-postcommit-fsync");
    let staging = root.path().join("staging");
    let target = root.path().join("receiver");
    fs::create_dir(&staging).unwrap();
    fs::write(staging.join("signed"), b"original").unwrap();
    let metadata = fs::symlink_metadata(&staging).unwrap();
    let failed = super::owned_staging_publish::publish_with_hooks(
        &staging,
        &target,
        metadata.dev(),
        metadata.ino(),
        || {},
        || {},
        |_| Err(std::io::Error::other("injected postcommit sync failure")),
    )
    .unwrap_err();
    assert_eq!(
        failed.namespace_commit_state(),
        NamespaceCommitState::Committed
    );
    assert_eq!(fs::read(target.join("signed")).unwrap(), b"original");
    assert!(!staging.exists());
}

#[cfg(target_os = "linux")]
#[test]
fn owned_publication_parent_lease_path_swap_does_not_redirect_commit() {
    use std::os::unix::fs::MetadataExt;
    let root = Root::new("owned-positive-lease-parent-swap");
    let staging = root.path().join("staging");
    let target = root.path().join("receiver");
    fs::create_dir(&staging).unwrap();
    fs::write(staging.join("signed"), b"original").unwrap();
    let metadata = fs::symlink_metadata(&staging).unwrap();
    super::owned_staging_publish::publish_with_hooks(
        &staging,
        &target,
        metadata.dev(),
        metadata.ino(),
        || {},
        || {
            let lease = fs::read_dir(root.path())
                .unwrap()
                .map(Result::unwrap)
                .find(|item| {
                    item.file_name()
                        .to_string_lossy()
                        .starts_with(".cfmd-publication-")
                })
                .unwrap()
                .path();
            fs::rename(&lease, root.path().join("moved-private-lease")).unwrap();
            fs::create_dir(&lease).unwrap();
            fs::write(lease.join("foreign"), b"untouched").unwrap();
        },
        std::fs::File::sync_all,
    )
    .unwrap();
    assert_eq!(fs::read(target.join("signed")).unwrap(), b"original");
    let marker = fs::read_dir(root.path())
        .unwrap()
        .map(Result::unwrap)
        .find(|item| {
            item.file_name()
                .to_string_lossy()
                .starts_with(".cfmd-publication-")
        })
        .unwrap();
    assert_eq!(
        fs::read(marker.path().join("foreign")).unwrap(),
        b"untouched"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn owned_publication_attack_worker() {
    let Ok(stage) = std::env::var("CFMD_OWNED_ATTACK_STAGE") else {
        return;
    };
    let release = std::env::var("CFMD_OWNED_ATTACK_RELEASE").unwrap();
    let done = std::env::var("CFMD_OWNED_ATTACK_DONE").unwrap();
    let detached = std::env::var("CFMD_OWNED_ATTACK_DETACHED").unwrap();
    let mode = std::env::var("CFMD_OWNED_ATTACK_MODE").unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while !Path::new(&release).exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "attacker missed release barrier"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    if mode == "pre" {
        fs::rename(&stage, &detached).unwrap();
    }
    fs::create_dir(&stage).unwrap();
    fs::write(Path::new(&stage).join("foreign"), b"attacker-surrogate").unwrap();
    fs::write(done, b"ack").unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn owned_publication_independent_processes_cannot_publish_swapped_inode() {
    use super::NamespaceCommitState;
    use std::os::unix::fs::MetadataExt;
    for mode in ["pre", "post"] {
        let root = Root::new(&format!("owned-crossprocess-{mode}"));
        let stage = root.path().join("stage");
        let detached = root.path().join("detached");
        let target = root.path().join("receiver");
        let release = root.path().join("release");
        let done = root.path().join("done");
        fs::create_dir(&stage).unwrap();
        fs::write(stage.join("signed"), b"original").unwrap();
        let meta = fs::symlink_metadata(&stage).unwrap();
        let mut attacker = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::owned_publication_attack_worker",
                "--nocapture",
            ])
            .env("CFMD_OWNED_ATTACK_STAGE", &stage)
            .env("CFMD_OWNED_ATTACK_DETACHED", &detached)
            .env("CFMD_OWNED_ATTACK_RELEASE", &release)
            .env("CFMD_OWNED_ATTACK_DONE", &done)
            .env("CFMD_OWNED_ATTACK_MODE", mode)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let coordinate = || {
            fs::write(&release, b"release").unwrap();
            let deadline = std::time::Instant::now() + Duration::from_secs(10);
            while !done.exists() {
                assert!(
                    std::time::Instant::now() < deadline,
                    "attacker did not acknowledge"
                );
                std::thread::sleep(Duration::from_millis(2));
            }
        };
        let result = if mode == "pre" {
            super::owned_staging_publish::publish_with_hooks(
                &stage,
                &target,
                meta.dev(),
                meta.ino(),
                coordinate,
                || {},
                std::fs::File::sync_all,
            )
        } else {
            super::owned_staging_publish::publish_with_hooks(
                &stage,
                &target,
                meta.dev(),
                meta.ino(),
                || {},
                coordinate,
                std::fs::File::sync_all,
            )
        };
        assert!(attacker.wait().unwrap().success());
        assert_eq!(
            fs::read(stage.join("foreign")).unwrap(),
            b"attacker-surrogate"
        );
        if mode == "pre" {
            assert_eq!(
                result.unwrap_err().namespace_commit_state(),
                NamespaceCommitState::NotCommitted
            );
            assert!(!target.exists());
            assert_eq!(fs::read(detached.join("signed")).unwrap(), b"original");
        } else {
            result.unwrap();
            assert_eq!(fs::read(target.join("signed")).unwrap(), b"original");
            assert_eq!(fs::symlink_metadata(&target).unwrap().ino(), meta.ino());
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn cont908_crash_after_claim_worker() {
    use std::os::unix::fs::MetadataExt;
    let Ok(staging) = std::env::var("CFMD_CONT908_STAGE") else {
        return;
    };
    let staging = Path::new(&staging);
    let target = std::env::var("CFMD_CONT908_TARGET").unwrap();
    let metadata = fs::symlink_metadata(staging).unwrap();
    let _ = super::owned_staging_publish::publish_with_hooks(
        staging,
        Path::new(&target),
        metadata.dev(),
        metadata.ino(),
        || {},
        || unsafe {
            libc::raise(libc::SIGKILL);
        },
        std::fs::File::sync_all,
    );
    panic!("process should have been killed between claim and commit");
}

#[cfg(target_os = "linux")]
#[test]
fn cont908_sigkill_orphan_reconciles_only_authenticated_exact_target() {
    use std::os::unix::process::ExitStatusExt;
    let root = Root::new("cont908-sigkill-orphan");
    let staging = root.path().join("staging");
    let target = root.path().join("receiver");
    fs::create_dir(&staging).unwrap();
    fs::write(staging.join("signed"), b"signed-checkpoint-untouched").unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::cont908_crash_after_claim_worker",
            "--nocapture",
        ])
        .env("CFMD_CONT908_STAGE", &staging)
        .env("CFMD_CONT908_TARGET", &target)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .status()
        .unwrap();
    assert_eq!(status.signal(), Some(libc::SIGKILL));
    assert!(!staging.exists());
    assert!(!target.exists());
    assert!(
        !super::reconcile_owned_directory_noreplace(&root.path().join("different"), |_| {
            panic!("another target must not see this orphan")
        })
        .unwrap()
    );
    let pending = fs::read_dir(root.path())
        .unwrap()
        .map(Result::unwrap)
        .find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with(".cfmd-publication-v2-")
        })
        .unwrap()
        .path()
        .join("owned");
    assert_eq!(
        fs::read(pending.join("signed")).unwrap(),
        b"signed-checkpoint-untouched"
    );
    let failure = super::reconcile_owned_directory_noreplace(&target, |_| {
        Err(std::io::Error::other(
            "deliberately rejected authentication",
        ))
    })
    .unwrap_err();
    assert_eq!(
        failure.namespace_commit_state(),
        super::NamespaceCommitState::NotCommitted
    );
    assert!(!target.exists());
    assert!(pending.is_dir());
    assert!(
        super::reconcile_owned_directory_noreplace(&target, |stage| {
            assert_eq!(
                fs::read(stage.join("signed"))?,
                b"signed-checkpoint-untouched"
            );
            Ok(())
        })
        .unwrap()
    );
    assert_eq!(
        fs::read(target.join("signed")).unwrap(),
        b"signed-checkpoint-untouched"
    );
    assert!(!pending.exists());
    assert!(
        !super::reconcile_owned_directory_noreplace(&target, |_| { panic!("no orphan remains") })
            .unwrap()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn cont908_active_claim_cannot_be_recovered_in_parallel() {
    use std::os::unix::fs::MetadataExt;
    let root = Root::new("cont908-active-claim-lock");
    let stage = root.path().join("stage");
    let target = root.path().join("target");
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join("owner"), b"live-process").unwrap();
    let metadata = fs::symlink_metadata(&stage).unwrap();
    super::owned_staging_publish::publish_with_hooks(
        &stage,
        &target,
        metadata.dev(),
        metadata.ino(),
        || {},
        || {
            assert!(
                !super::reconcile_owned_directory_noreplace(&target, |_| {
                    panic!("live locked lease must not be adopted")
                })
                .unwrap()
            );
        },
        std::fs::File::sync_all,
    )
    .unwrap();
    assert_eq!(fs::read(target.join("owner")).unwrap(), b"live-process");
}

#[cfg(target_os = "linux")]
#[test]
fn cont908_multiple_crashed_claims_fail_closed_without_publishing() {
    use std::os::unix::process::ExitStatusExt;
    let root = Root::new("cont908-ambiguous-orphans");
    let target = root.path().join("receiver");
    for i in 0..2 {
        let staging = root.path().join(format!("stage-{i}"));
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join("owner"), format!("source-{i}")).unwrap();
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::cont908_crash_after_claim_worker",
                "--nocapture",
            ])
            .env("CFMD_CONT908_STAGE", staging)
            .env("CFMD_CONT908_TARGET", &target)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert_eq!(status.signal(), Some(9));
    }
    let error = super::reconcile_owned_directory_noreplace(&target, |_| {
        panic!("ambiguous candidates must not pass admission")
    })
    .unwrap_err();
    assert_eq!(
        error.namespace_commit_state(),
        super::NamespaceCommitState::NotCommitted
    );
    assert!(!target.exists());
    let orphans = fs::read_dir(root.path())
        .unwrap()
        .map(Result::unwrap)
        .filter(|entry| entry.path().join("owned").is_dir())
        .count();
    assert_eq!(orphans, 2, "both orphaned generations must remain intact");
}

#[cfg(target_os = "linux")]
#[test]
fn cont1013_exact_publication_parent_and_stage() {
    let root = Root::new("cont1013-pin");
    let parent = root.path().join("parent");
    std::fs::create_dir(&parent).unwrap();
    let staging = parent.join("stage");
    let target = parent.join("target");
    std::fs::create_dir(&staging).unwrap();
    let parent_pin = super::PinnedDirectory1013::open(&parent).unwrap();
    let stage_pin = super::PinnedDirectory1013::open(&staging).unwrap();
    let old_parent = root.path().join("old-parent");
    std::fs::rename(&parent, &old_parent).unwrap();
    std::fs::create_dir(&parent).unwrap();
    std::fs::rename(old_parent.join("stage"), &staging).unwrap();
    let failure = super::publish_pinned_directory_noreplace1013(
        &staging,
        &target,
        parent_pin.identity(),
        stage_pin.identity(),
    )
    .unwrap_err();
    assert_eq!(
        failure.namespace_commit_state(),
        super::NamespaceCommitState::NotCommitted
    );
    assert!(staging.exists() && !target.exists());
    assert!(
        super::reconcile_pinned_directory_noreplace1013(
            &target,
            parent_pin.identity(),
            |_, _| panic!("wrong parent reached validation")
        )
        .is_err()
    );
    let new_parent = super::PinnedDirectory1013::open(&parent).unwrap();
    let old_stage = parent.join("old-stage");
    std::fs::rename(&staging, &old_stage).unwrap();
    std::fs::create_dir(&staging).unwrap();
    let failure = super::publish_pinned_directory_noreplace1013(
        &staging,
        &target,
        new_parent.identity(),
        stage_pin.identity(),
    )
    .unwrap_err();
    assert_eq!(
        failure.namespace_commit_state(),
        super::NamespaceCommitState::NotCommitted
    );
    assert!(staging.exists() && !target.exists());
    std::fs::remove_dir(&staging).unwrap();
    std::fs::rename(&old_stage, &staging).unwrap();
    super::publish_pinned_directory_noreplace1013(
        &staging,
        &target,
        new_parent.identity(),
        stage_pin.identity(),
    )
    .unwrap();
    stage_pin.verify_path(&target).unwrap();
}
