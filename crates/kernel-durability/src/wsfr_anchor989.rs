use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use kernel_auth::{Sha256Digest, sha256};

use crate::DurabilityError;

const ANCHOR_MAGIC989: &[u8; 4] = b"WA89";
const ANCHOR_FILE989: &str = ".cfmd-wsfr989-monotone-head";
const ANCHOR_PENDING989: &str = ".cfmd-wsfr989-monotone-head.pending";
const ANCHOR_LENGTH989: usize = 4 + 32 + 8 + 32 + 1 + 8 + 32 + 64;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WsfrTrustHead989 {
    witness_key: [u8; 32],
    trust_epoch: u64,
    snapshot_digest: Sha256Digest,
}

impl WsfrTrustHead989 {
    pub(crate) fn from_signed_snapshot(
        witness_key: [u8; 32],
        trust_epoch: u64,
        signed_snapshot: &[u8],
    ) -> Result<Self, DurabilityError> {
        if trust_epoch == 0 || signed_snapshot.len() < 64 || witness_key == [0; 32] {
            return Err(invalid(
                "WSFR anchor requires a nonempty signed witness trust snapshot",
            ));
        }
        let key = VerifyingKey::from_bytes(&witness_key)
            .map_err(|_| invalid("WSFR anchor witness key malformed"))?;
        if key.is_weak() {
            return Err(invalid("WSFR anchor witness key is weak"));
        }
        let payload = &signed_snapshot[..signed_snapshot.len() - 64];
        let signature: [u8; 64] = signed_snapshot[signed_snapshot.len() - 64..]
            .try_into()
            .map_err(|_| invalid("WSFR anchor witness signature malformed"))?;
        key.verify_strict(payload, &Signature::from_bytes(&signature))
            .map_err(|_| invalid("WSFR anchor witness snapshot signature invalid"))?;
        Ok(Self {
            witness_key,
            trust_epoch,
            snapshot_digest: sha256(signed_snapshot),
        })
    }

    pub const fn epoch(&self) -> u64 {
        self.trust_epoch
    }
    pub const fn digest(&self) -> Sha256Digest {
        self.snapshot_digest
    }
    pub const fn witness_key(&self) -> [u8; 32] {
        self.witness_key
    }
}

#[derive(Debug, Clone, Copy)]
struct AnchorState989 {
    committed: WsfrTrustHead989,
    pending: Option<WsfrTrustHead989>,
}

impl AnchorState989 {
    fn encode(&self, signer: &SigningKey) -> Vec<u8> {
        let mut bytes = ANCHOR_MAGIC989.to_vec();
        bytes.extend_from_slice(&self.committed.witness_key);
        bytes.extend_from_slice(&self.committed.trust_epoch.to_le_bytes());
        bytes.extend_from_slice(&self.committed.snapshot_digest.0);
        bytes.push(u8::from(self.pending.is_some()));
        let pending = self
            .pending
            .map(|head| (head.trust_epoch, head.snapshot_digest.0))
            .unwrap_or((0, [0; 32]));
        bytes.extend_from_slice(&pending.0.to_le_bytes());
        bytes.extend_from_slice(&pending.1);
        bytes.extend_from_slice(&signer.sign(&bytes).to_bytes());
        bytes
    }

    fn decode(
        bytes: &[u8],
        pinned_key: [u8; 32],
        witness: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        if bytes.len() != ANCHOR_LENGTH989 || &bytes[..4] != ANCHOR_MAGIC989 {
            return Err(invalid("WSFR anchor state length or version invalid"));
        }
        let key = VerifyingKey::from_bytes(&pinned_key)
            .map_err(|_| invalid("WSFR anchor signer malformed"))?;
        if key.is_weak() {
            return Err(invalid("WSFR anchor signer weak"));
        }
        let signature: [u8; 64] = bytes[ANCHOR_LENGTH989 - 64..]
            .try_into()
            .map_err(|_| invalid("WSFR anchor signature malformed"))?;
        key.verify_strict(
            &bytes[..ANCHOR_LENGTH989 - 64],
            &Signature::from_bytes(&signature),
        )
        .map_err(|_| invalid("WSFR anchor signature invalid"))?;
        let stored_witness: [u8; 32] = bytes[4..36].try_into().unwrap();
        if stored_witness != witness || witness == [0; 32] {
            return Err(invalid("WSFR anchor witness binding changed"));
        }
        let epoch = u64::from_le_bytes(bytes[36..44].try_into().unwrap());
        let digest = Sha256Digest(bytes[44..76].try_into().unwrap());
        let flag = bytes[76];
        let pending_epoch = u64::from_le_bytes(bytes[77..85].try_into().unwrap());
        let pending_digest = Sha256Digest(bytes[85..117].try_into().unwrap());
        if epoch == 0 || digest.0 == [0; 32] || flag > 1 {
            return Err(invalid("WSFR anchor contains noncanonical committed head"));
        }
        let pending = if flag == 1 {
            if epoch.checked_add(1) != Some(pending_epoch)
                || pending_digest.0 == [0; 32]
                || pending_digest == digest
            {
                return Err(invalid("WSFR anchor pending transition is noncanonical"));
            }
            Some(WsfrTrustHead989 {
                witness_key: witness,
                trust_epoch: pending_epoch,
                snapshot_digest: pending_digest,
            })
        } else {
            if pending_epoch != 0 || pending_digest.0 != [0; 32] {
                return Err(invalid("WSFR anchor has nonzero inactive pending head"));
            }
            None
        };
        Ok(Self {
            committed: WsfrTrustHead989 {
                witness_key: witness,
                trust_epoch: epoch,
                snapshot_digest: digest,
            },
            pending,
        })
    }
}

pub struct WsfrMonotoneAnchor989 {
    directory: PathBuf,
    signer: SigningKey,
    witness_key: [u8; 32],
    _lock: File,
}

impl WsfrMonotoneAnchor989 {
    fn lock_directory(directory: &Path) -> Result<File, DurabilityError> {
        fs::create_dir_all(directory)?;
        File::open(directory)?.sync_all()?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join(".cfmd-wsfr989.lock"))?;
        lock.lock()?;
        Ok(lock)
    }

    /// The only genesis path: a privileged operator explicitly supplies an
    /// already authenticated, witness-signed trust snapshot and independent key.
    pub fn bootstrap_admin989(
        directory: impl Into<PathBuf>,
        anchor_signer: SigningKey,
        head: WsfrTrustHead989,
    ) -> Result<Self, DurabilityError> {
        let directory = directory.into();
        if anchor_signer.verifying_key().to_bytes() == head.witness_key {
            return Err(invalid(
                "WSFR anchor signer must be independent of the witness",
            ));
        }
        let lock = Self::lock_directory(&directory)?;
        if directory.join(ANCHOR_FILE989).exists() {
            return Err(invalid("WSFR anchor cannot be bootstrapped twice"));
        }
        if fs::read_dir(&directory)?
            .any(|entry| entry.is_ok_and(|entry| entry.file_name() != ".cfmd-wsfr989.lock"))
        {
            return Err(invalid(
                "WSFR anchor cannot rebootstrap an already used directory",
            ));
        }
        let authority = Self {
            directory,
            signer: anchor_signer,
            witness_key: head.witness_key,
            _lock: lock,
        };
        authority.persist(AnchorState989 {
            committed: head,
            pending: None,
        })?;
        Ok(authority)
    }

    /// Never creates a missing anchor or enrolls a new witness implicitly.
    pub fn open_existing989(
        directory: impl Into<PathBuf>,
        anchor_signer: SigningKey,
        pinned_anchor_key: [u8; 32],
        pinned_witness_key: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        if anchor_signer.verifying_key().to_bytes() != pinned_anchor_key
            || pinned_anchor_key == pinned_witness_key
        {
            return Err(invalid(
                "WSFR anchor requires independent pinned signing authority",
            ));
        }
        let directory = directory.into();
        let lock = Self::lock_directory(&directory)?;
        let authority = Self {
            directory,
            signer: anchor_signer,
            witness_key: pinned_witness_key,
            _lock: lock,
        };
        authority.read()?;
        Ok(authority)
    }

    fn read(&self) -> Result<AnchorState989, DurabilityError> {
        let path = self.directory.join(ANCHOR_FILE989);
        let mut bytes = Vec::new();
        File::open(path)?
            .take((ANCHOR_LENGTH989 + 1) as u64)
            .read_to_end(&mut bytes)?;
        AnchorState989::decode(
            &bytes,
            self.signer.verifying_key().to_bytes(),
            self.witness_key,
        )
    }

    #[cfg(test)]
    fn crash_boundary989(&self, step: &str) {
        if std::env::var("CFMD_WSFR989_ANCHOR_CRASH_STEP")
            .ok()
            .as_deref()
            == Some(step)
        {
            fs::write(self.directory.join("anchor-boundary-reached"), step).unwrap();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        }
    }

    fn persist(&self, state: AnchorState989) -> Result<(), DurabilityError> {
        let pending = self.directory.join(ANCHOR_PENDING989);
        let path = self.directory.join(ANCHOR_FILE989);
        let _ = fs::remove_file(&pending);
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&pending)?;
        file.write_all(&state.encode(&self.signer))?;
        #[cfg(test)]
        self.crash_boundary989("write");
        file.sync_all()?;
        #[cfg(test)]
        self.crash_boundary989("sync");
        drop(file);
        fs::rename(&pending, &path)?;
        #[cfg(test)]
        self.crash_boundary989("rename");
        File::open(&self.directory)?.sync_all()?;
        #[cfg(test)]
        self.crash_boundary989("dirsync");
        Ok(())
    }

    pub fn require_committed989(&self, head: WsfrTrustHead989) -> Result<(), DurabilityError> {
        let state = self.read()?;
        if state.pending.is_some() || state.committed != head {
            return Err(invalid(
                "WSFR independent anchor disagrees with committed witness snapshot",
            ));
        }
        Ok(())
    }

    /// A prepared membership transition may be materialized only when the
    /// independent authority still holds the exact old and next trust heads.
    /// This is read-only: recovery must never create or cancel a pending CAS.
    pub fn require_prepared996(
        &self,
        expected: WsfrTrustHead989,
        next: WsfrTrustHead989,
    ) -> Result<(), DurabilityError> {
        let state = self.read()?;
        if state.committed != expected
            || state.pending != Some(next)
            || expected.witness_key != next.witness_key
            || expected.trust_epoch.checked_add(1) != Some(next.trust_epoch)
        {
            return Err(invalid(
                "WSFR prepared recovery needs exact independently committed predecessor and pending successor",
            ));
        }
        Ok(())
    }

    pub fn prepare989(
        &mut self,
        expected: WsfrTrustHead989,
        next: WsfrTrustHead989,
    ) -> Result<(), DurabilityError> {
        let mut state = self.read()?;
        if state.committed != expected
            || expected.witness_key != next.witness_key
            || expected.trust_epoch.checked_add(1) != Some(next.trust_epoch)
            || next.snapshot_digest == expected.snapshot_digest
        {
            return Err(invalid(
                "WSFR anchor prepare must be a sequential exact witness CAS",
            ));
        }
        match state.pending {
            Some(pending) if pending == next => return Ok(()),
            Some(_) => return Err(invalid("WSFR anchor has a conflicting prepared transition")),
            None => {}
        }
        state.pending = Some(next);
        self.persist(state)
    }

    pub fn confirm989(&mut self, observed: WsfrTrustHead989) -> Result<(), DurabilityError> {
        let mut state = self.read()?;
        if state.pending.is_none() && state.committed == observed {
            return Ok(());
        }
        if state.pending != Some(observed) {
            return Err(invalid(
                "WSFR anchor cannot confirm unprepared or unobserved trust head",
            ));
        }
        state.committed = observed;
        state.pending = None;
        self.persist(state)
    }

    pub fn pending_recovery989(&self) -> Result<Option<WsfrTrustHead989>, DurabilityError> {
        Ok(self.read()?.pending)
    }
}

/// Read-only remote-anchor consumer. It holds pinned public keys, never the
/// independent anchor authority's signing key.
pub struct WsfrAnchorVerifier989 {
    directory: PathBuf,
    pinned_anchor_key: [u8; 32],
    pinned_witness_key: [u8; 32],
}

impl WsfrAnchorVerifier989 {
    pub fn open_existing989(
        directory: impl Into<PathBuf>,
        pinned_anchor_key: [u8; 32],
        pinned_witness_key: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        if pinned_anchor_key == pinned_witness_key
            || pinned_anchor_key == [0; 32]
            || pinned_witness_key == [0; 32]
        {
            return Err(invalid(
                "WSFR pinned anchor and witness must be independent",
            ));
        }
        let verifier = Self {
            directory: directory.into(),
            pinned_anchor_key,
            pinned_witness_key,
        };
        verifier.read()?;
        Ok(verifier)
    }

    fn read(&self) -> Result<AnchorState989, DurabilityError> {
        let mut bytes = Vec::new();
        File::open(self.directory.join(ANCHOR_FILE989))?
            .take((ANCHOR_LENGTH989 + 1) as u64)
            .read_to_end(&mut bytes)?;
        AnchorState989::decode(&bytes, self.pinned_anchor_key, self.pinned_witness_key)
    }

    pub fn require_committed989(&self, head: WsfrTrustHead989) -> Result<(), DurabilityError> {
        let state = self.read()?;
        if state.pending.is_some() || state.committed != head {
            return Err(invalid(
                "WSFR independently signed remote head rejects witness rollback or pending commit",
            ));
        }
        Ok(())
    }
}

/// Verify the signed state at an independently administered authority directory.
/// The responder may read it, but must not possess the WA89 signing key.
pub(crate) fn signed_anchor_bytes990(
    directory: &Path,
    pinned_anchor: [u8; 32],
    pinned_witness: [u8; 32],
) -> Result<Vec<u8>, DurabilityError> {
    let mut bytes = Vec::new();
    File::open(directory.join(ANCHOR_FILE989))?
        .take((ANCHOR_LENGTH989 + 1) as u64)
        .read_to_end(&mut bytes)?;
    AnchorState989::decode(&bytes, pinned_anchor, pinned_witness)?;
    Ok(bytes)
}

pub(crate) fn verify_signed_anchor_bytes990(
    bytes: &[u8],
    pinned_anchor: [u8; 32],
    pinned_witness: [u8; 32],
    head: WsfrTrustHead989,
) -> Result<(), DurabilityError> {
    let state = AnchorState989::decode(bytes, pinned_anchor, pinned_witness)?;
    if state.pending.is_some() || state.committed != head {
        return Err(invalid(
            "WSFR remote anchor rejects pending or rolled-back witness trust head",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use std::time::{Duration, Instant};

    fn signed_head(witness: &SigningKey, epoch: u64) -> WsfrTrustHead989 {
        let message = [
            b"CFMD/WSFR/ANCHOR-TEST/989/V1".as_slice(),
            &epoch.to_le_bytes(),
        ]
        .concat();
        let mut signed = message.clone();
        signed.extend_from_slice(&witness.sign(&message).to_bytes());
        WsfrTrustHead989::from_signed_snapshot(witness.verifying_key().to_bytes(), epoch, &signed)
            .unwrap()
    }

    #[test]
    fn cont989_anchor_prepare_sigkill_boundaries_recover_fail_closed() {
        let witness = SigningKey::from_bytes(&[236; 32]);
        let signer = SigningKey::from_bytes(&[237; 32]);
        let old = signed_head(&witness, 1);
        let next = signed_head(&witness, 2);
        if let Some(directory) = std::env::var_os("CFMD_WSFR989_ANCHOR_CRASH_CHILD") {
            let mut anchor = WsfrMonotoneAnchor989::open_existing989(
                PathBuf::from(directory),
                signer.clone(),
                signer.verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
            )
            .unwrap();
            anchor.prepare989(old, next).unwrap();
            panic!("WSFR injected SIGKILL should interrupt pending anchor persistence");
        }
        for step in ["write", "sync", "rename", "dirsync"] {
            let directory = std::env::temp_dir().join(format!(
                "cfmd-wsfr989-{}-{}-{}",
                step,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let anchor =
                WsfrMonotoneAnchor989::bootstrap_admin989(&directory, signer.clone(), old).unwrap();
            drop(anchor);
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "wsfr_anchor989::tests::cont989_anchor_prepare_sigkill_boundaries_recover_fail_closed", "--nocapture"])
                .env("CFMD_WSFR989_ANCHOR_CRASH_CHILD", &directory)
                .env("CFMD_WSFR989_ANCHOR_CRASH_STEP", step)
                .spawn().unwrap();
            let start = Instant::now();
            while !directory.join("anchor-boundary-reached").exists()
                && start.elapsed() < Duration::from_secs(15)
            {
                if child.try_wait().unwrap().is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            assert!(
                directory.join("anchor-boundary-reached").exists(),
                "anchor update did not reach crash boundary {step}"
            );
            let _ = child.kill();
            child.wait().unwrap();
            let mut reopened = WsfrMonotoneAnchor989::open_existing989(
                &directory,
                signer.clone(),
                signer.verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
            )
            .unwrap();
            if matches!(step, "write" | "sync") {
                assert_eq!(reopened.pending_recovery989().unwrap(), None);
                reopened.require_committed989(old).unwrap();
                reopened.prepare989(old, next).unwrap();
            } else {
                assert_eq!(reopened.pending_recovery989().unwrap(), Some(next));
            }
            assert!(reopened.require_committed989(old).is_err());
            assert!(reopened.confirm989(old).is_err());
            reopened.confirm989(next).unwrap();
            reopened.confirm989(next).unwrap();
            reopened.require_committed989(next).unwrap();
            assert!(reopened.require_committed989(old).is_err());
            drop(reopened);
            fs::remove_dir_all(directory).unwrap();
        }
    }
}
