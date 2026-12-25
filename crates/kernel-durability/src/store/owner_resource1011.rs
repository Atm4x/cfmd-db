use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

use super::file_io::sync_directory;
use crate::WsfrReadSession983;
use crate::runtime::DurabilityError;
use crate::wsfr_generation999::{ExecutionBinding1011, TargetIntent1013};
use crate::{
    ReplicationSourceIssue834, SignedReplicationPeerEvidence, SignedReplicationTransportFrame,
};
use cfmd_atomic_publish::PinnedDirectory1013;
use kernel_auth::sha256;

const GATE_FILE: &str = ".cfmd-source-custody1011.lock";

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

fn append_path(bytes: &mut Vec<u8>, path: &Path) {
    let name = path.as_os_str().as_encoded_bytes();
    bytes.extend_from_slice(&(name.len() as u64).to_le_bytes());
    bytes.extend_from_slice(name);
}

pub(crate) fn resource1011(path: &Path) -> Result<[u8; 32], DurabilityError> {
    let canonical = fs::canonicalize(path)?;
    let meta = fs::symlink_metadata(&canonical)?;
    if !meta.is_dir() && !meta.is_file() {
        return Err(invalid("owner resource must be a real file or directory"));
    }
    let mut bytes = b"CFMD/LOCAL-RESOURCE/1011/V1\0".to_vec();
    append_path(&mut bytes, &canonical);
    bytes.push(u8::from(meta.is_dir()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        bytes.extend_from_slice(&meta.dev().to_le_bytes());
        bytes.extend_from_slice(&meta.ino().to_le_bytes());
    }
    Ok(sha256(&bytes).0)
}

pub(crate) fn destination1011(path: &Path) -> Result<[u8; 32], DurabilityError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| invalid("owner destination needs explicit parent"))?;
    let name = path
        .file_name()
        .ok_or_else(|| invalid("owner destination needs file name"))?;
    let mut bytes = b"CFMD/LOCAL-DESTINATION/1011/V1\0".to_vec();
    bytes.extend_from_slice(&resource1011(parent)?);
    bytes.extend_from_slice(&PinnedDirectory1013::open(parent)?.identity());
    append_path(&mut bytes, Path::new(name));
    Ok(sha256(&bytes).0)
}

pub(super) fn peer_contract1011(evidence: &SignedReplicationPeerEvidence) -> [u8; 32] {
    let mut bytes = b"CFMD/OWNER-PEER-CONTRACT/1011/V1\0".to_vec();
    bytes.extend_from_slice(&evidence.trust_epoch.to_le_bytes());
    bytes.extend_from_slice(&evidence.signature);
    sha256(&bytes).0
}

pub(super) fn transport_contract1011(
    frame: &SignedReplicationTransportFrame,
) -> Result<[u8; 32], DurabilityError> {
    Ok(
        crate::transport_sequence1014::transport_contract_digest1014(
            &crate::replication_transport_signing_message(&frame.frame)?,
            &frame.signature,
        ),
    )
}

pub(crate) fn context1011(role: u8, resources: &[[u8; 32]]) -> [u8; 32] {
    let mut bytes = b"CFMD/OWNER-RESOURCE-CONTEXT/1011/V1\0".to_vec();
    bytes.push(role);
    bytes.extend_from_slice(&(resources.len() as u64).to_le_bytes());
    for resource in resources {
        bytes.extend_from_slice(resource);
    }
    sha256(&bytes).0
}

pub(crate) fn completion1011(
    role: u8,
    context: [u8; 32],
    issue: &ReplicationSourceIssue834,
    installed: Option<[u8; 32]>,
) -> [u8; 32] {
    let mut bytes = b"CFMD/OWNER-RESOURCE-RESULT/1011/V1\0".to_vec();
    bytes.push(role);
    bytes.extend_from_slice(&context);
    bytes.extend_from_slice(&issue.manifest_root.0);
    bytes.extend_from_slice(&issue.checkpoint_revision.raw().to_le_bytes());
    bytes.extend_from_slice(&issue.retained_suffix_digest.0);
    if let Some(installed) = installed {
        bytes.extend_from_slice(&installed);
    }
    sha256(&bytes).0
}

pub(crate) fn target_source_commitment1013(issue: &ReplicationSourceIssue834) -> [u8; 32] {
    let mut bytes = b"CFMD/TARGET-SOURCE/1013/V1\0".to_vec();
    bytes.extend_from_slice(&issue.origin.raw().to_le_bytes());
    bytes.extend_from_slice(&issue.branch.raw().to_le_bytes());
    bytes.extend_from_slice(&issue.membership_epoch.to_le_bytes());
    bytes.extend_from_slice(&issue.source_generation.to_le_bytes());
    bytes.extend_from_slice(&issue.checkpoint_revision.raw().to_le_bytes());
    for digest in [
        issue.manifest_root,
        issue.semantic_digest,
        issue.physical_digest,
        issue.retained_suffix_digest,
    ] {
        bytes.extend_from_slice(&digest.0);
    }
    sha256(&bytes).0
}

pub(crate) fn target_intent1013(
    destination: [u8; 32],
    identity: [u8; 24],
    issue: &ReplicationSourceIssue834,
) -> TargetIntent1013 {
    let mut bytes = b"CFMD/PUBLICATION-INODE/1013/V1\0".to_vec();
    bytes.extend_from_slice(&identity);
    TargetIntent1013 {
        destination,
        staging: sha256(&bytes).0,
        source: target_source_commitment1013(issue),
    }
}

pub(crate) fn target_completion1013(
    result: [u8; 32],
    intent: TargetIntent1013,
    execution: [u8; 32],
) -> [u8; 32] {
    let mut bytes = b"CFMD/TARGET-PUBLICATION-RESULT/1013/V1\0".to_vec();
    bytes.extend_from_slice(&result);
    bytes.extend_from_slice(&intent.commitment(execution));
    sha256(&bytes).0
}

pub(super) struct PreparedTarget1013 {
    pub(super) intent: TargetIntent1013,
    stage: PinnedDirectory1013,
    parent: PinnedDirectory1013,
}

impl PreparedTarget1013 {
    pub(super) fn prepare(
        session: &WsfrReadSession983,
        binding: &ExecutionBinding1011,
        staging: &Path,
        target: &Path,
        issue: &ReplicationSourceIssue834,
        expected_destination: [u8; 32],
        expected_parent: [u8; 24],
        expected_stage: [u8; 24],
    ) -> Result<Self, DurabilityError> {
        let parent_path = target
            .parent()
            .ok_or_else(|| invalid("target intent needs parent"))?;
        let parent = PinnedDirectory1013::open(parent_path)?;
        let stage = PinnedDirectory1013::open(staging)?;
        if destination1011(target)? != expected_destination
            || parent.identity() != expected_parent
            || stage.identity() != expected_stage
        {
            return Err(invalid("target or staging changed before durable intent"));
        }
        let intent = target_intent1013(expected_destination, stage.identity(), issue);
        session.prepare_target_intent1013(binding, intent)?;
        stage.verify_path(staging)?;
        parent.verify_path(parent_path)?;
        if destination1011(target)? != expected_destination {
            return Err(invalid("target changed after durable intent"));
        }
        Ok(Self {
            intent,
            stage,
            parent,
        })
    }

    pub(super) fn verify_staging1020(
        &self,
        staging: &Path,
        target: &Path,
        issue: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        self.parent.verify_path(
            target
                .parent()
                .ok_or_else(|| invalid("target staging needs parent"))?,
        )?;
        self.stage.verify_path(staging)?;
        if destination1011(target)? != self.intent.destination
            || target_source_commitment1013(issue) != self.intent.source
            || fs::symlink_metadata(target).is_ok()
        {
            return Err(invalid("target staging intent or absence changed"));
        }
        Ok(())
    }

    pub(super) fn verify(
        &self,
        target: &Path,
        issue: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        let parent = target
            .parent()
            .ok_or_else(|| invalid("publication needs target parent"))?;
        self.parent.verify_path(parent)?;
        self.stage.verify_path(target)?;
        if destination1011(target)? != self.intent.destination
            || target_source_commitment1013(issue) != self.intent.source
        {
            return Err(invalid("publication differs from durable target intent"));
        }
        Ok(())
    }
}

/// Non-preemptive, resource-side exclusion at one physical custodian.
/// The stable file is never removed or replaced by this protocol. This is not
/// a multi-host fencing service; it relies on the custodian controlling its
/// namespace and the filesystem honoring process locks.
pub struct SourceCustody1011 {
    root: PathBuf,
    identity: [u8; 32],
    file: File,
}

impl SourceCustody1011 {
    pub fn acquire(root: &Path) -> Result<Self, DurabilityError> {
        let meta = fs::symlink_metadata(root)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(invalid("source custodian requires real directory"));
        }
        let root = fs::canonicalize(root)?;
        let identity = resource1011(&root)?;
        let path = root.join(GATE_FILE);
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let m = fs::symlink_metadata(&path)?;
                if !m.is_file() || m.file_type().is_symlink() {
                    return Err(invalid("source custody gate is not regular file"));
                }
                OpenOptions::new().read(true).write(true).open(&path)?
            }
            Err(error) => return Err(error.into()),
        };
        file.try_lock()
            .map_err(|_| invalid("source custodian is occupied; no forced takeover"))?;
        let guard = Self {
            root,
            identity,
            file,
        };
        guard.verify()?;
        guard.file.sync_all()?;
        sync_directory(&guard.root)?;
        Ok(guard)
    }

    pub(super) fn identity(&self) -> [u8; 32] {
        self.identity
    }

    pub(super) fn verify_path(&self, path: &Path) -> Result<(), DurabilityError> {
        if resource1011(path)? != self.identity {
            return Err(invalid("source path no longer identifies custodian"));
        }
        self.verify()
    }

    pub(super) fn verify(&self) -> Result<(), DurabilityError> {
        if resource1011(&self.root)? != self.identity {
            return Err(invalid("source custodian directory changed"));
        }
        let meta = fs::symlink_metadata(self.root.join(GATE_FILE))?;
        let pinned = self.file.metadata()?;
        if !meta.is_file()
            || meta.file_type().is_symlink()
            || !pinned.is_file()
            || meta.len() != 0
            || pinned.len() != 0
        {
            return Err(invalid("source custody lock file changed"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if (meta.dev(), meta.ino()) != (pinned.dev(), pinned.ino()) || meta.nlink() != 1 {
                return Err(invalid("source custody lock inode changed"));
            }
        }
        Ok(())
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    #[test]
    fn cont1011_custody_child() {
        let Some(root) = std::env::var_os("CFMD_CONT1011_CUSTODY_CHILD") else {
            return;
        };
        let root = PathBuf::from(root);
        let gate = SourceCustody1011::acquire(&root).unwrap();
        let descriptor = File::open(root.join("source")).unwrap();
        fs::write(root.join("ready"), b"ready").unwrap();
        loop {
            gate.verify().unwrap();
            assert_eq!(descriptor.metadata().unwrap().len(), 1);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    #[test]
    fn cont1011_source_custodian_process_drain_and_substitution() {
        use std::os::unix::process::ExitStatusExt;
        let root =
            std::env::temp_dir().join(format!("cfmd-cont1011-custody-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("source"), b"x").unwrap();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "store::owner_resource1011::tests::cont1011_custody_child",
            ])
            .env("CFMD_CONT1011_CUSTODY_CHILD", &root)
            .spawn()
            .unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !root.join("ready").exists() {
            if std::time::Instant::now() >= until {
                let _ = child.kill();
                let _ = child.wait();
                panic!("custody child not ready");
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(SourceCustody1011::acquire(&root).is_err());
        child.kill().unwrap();
        assert_eq!(child.wait().unwrap().signal(), Some(9));
        let guard = SourceCustody1011::acquire(&root).unwrap();
        assert!(SourceCustody1011::acquire(&root).is_err());
        fs::rename(root.join(GATE_FILE), root.join("old-gate")).unwrap();
        fs::write(root.join(GATE_FILE), b"").unwrap();
        assert!(guard.verify().is_err());
        drop(guard);
        fs::remove_dir_all(root).unwrap();
    }
}
