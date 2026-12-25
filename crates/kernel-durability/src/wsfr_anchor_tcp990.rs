use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

use crate::wsfr_anchor989::{signed_anchor_bytes990, verify_signed_anchor_bytes990};
use crate::{DurabilityError, WsfrTrustHead989};

const REQUEST_MAGIC: &[u8; 4] = b"WAR0";
const RESPONSE_MAGIC: &[u8; 4] = b"WAR1";
const REQUEST_LEN: usize = 4 + 32 + 32;
const ANCHOR_BYTES_LEN: usize = 181;
const RESPONSE_LEN: usize = 4 + 32 + ANCHOR_BYTES_LEN + 64;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

/// Independent network authority. Its responder key attests fresh responses;
/// it never holds the private key which signs the durable WA89 record.
pub struct TcpWsfrAnchorReadServer990 {
    listener: TcpListener,
    directory: PathBuf,
    pinned_anchor_key: [u8; 32],
    pinned_witness_key: [u8; 32],
    responder: SigningKey,
}

impl TcpWsfrAnchorReadServer990 {
    pub fn from_listener(
        listener: TcpListener,
        directory: impl Into<PathBuf>,
        pinned_anchor_key: [u8; 32],
        pinned_witness_key: [u8; 32],
        responder: SigningKey,
    ) -> Result<Self, DurabilityError> {
        if responder.verifying_key().to_bytes() == pinned_anchor_key
            || responder.verifying_key().to_bytes() == pinned_witness_key
            || pinned_anchor_key == pinned_witness_key
        {
            return Err(invalid(
                "WSFR remote responder, anchor and witness keys must differ",
            ));
        }
        let directory = directory.into();
        signed_anchor_bytes990(&directory, pinned_anchor_key, pinned_witness_key)?;
        Ok(Self {
            listener,
            directory,
            pinned_anchor_key,
            pinned_witness_key,
            responder,
        })
    }

    pub fn local_addr(&self) -> Result<SocketAddr, DurabilityError> {
        Ok(self.listener.local_addr()?)
    }

    pub fn serve_one(&self) -> Result<(), DurabilityError> {
        let (mut stream, _) = self.listener.accept()?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut request = [0_u8; REQUEST_LEN];
        stream.read_exact(&mut request)?;
        if &request[..4] != REQUEST_MAGIC || request[36..] != self.pinned_witness_key {
            return Err(invalid(
                "WSFR remote anchor request has wrong version or witness",
            ));
        }
        let anchor_bytes = signed_anchor_bytes990(
            &self.directory,
            self.pinned_anchor_key,
            self.pinned_witness_key,
        )?;
        let mut response = Vec::with_capacity(RESPONSE_LEN);
        response.extend_from_slice(RESPONSE_MAGIC);
        response.extend_from_slice(&request[4..36]);
        response.extend_from_slice(&anchor_bytes);
        response.extend_from_slice(&self.responder.sign(&response).to_bytes());
        stream.write_all(&response)?;
        stream.flush()?;
        Ok(())
    }
}

/// Explicit operator-provisioned WA89 authority mapping. No network call can enroll
/// another witness, replace a pinned authority key, or select a state directory.
#[derive(Debug, Clone)]
pub struct WsfrAnchorCohortEnrollment991 {
    pub witness_key: [u8; 32],
    pub anchor_key: [u8; 32],
    pub authority_directory: PathBuf,
}

/// A single independent read-only anchor endpoint for an immutable witness
/// cohort. It holds only the responder's signing key, never WA89 signing keys.
pub struct TcpWsfrAnchorCohortReadServer991 {
    listener: TcpListener,
    enrolled: BTreeMap<[u8; 32], ([u8; 32], PathBuf)>,
    responder: SigningKey,
}

impl TcpWsfrAnchorCohortReadServer991 {
    pub fn from_listener(
        listener: TcpListener,
        cohort: Vec<WsfrAnchorCohortEnrollment991>,
        responder: SigningKey,
    ) -> Result<Self, DurabilityError> {
        if !(2..=32).contains(&cohort.len()) {
            return Err(invalid(
                "WSFR anchor cohort must contain between 2 and 32 pinned witnesses",
            ));
        }
        let responder_key = responder.verifying_key().to_bytes();
        let mut enrolled = BTreeMap::new();
        let mut directories = BTreeSet::new();
        let witnesses: BTreeSet<_> = cohort.iter().map(|entry| entry.witness_key).collect();
        if witnesses.len() != cohort.len() {
            return Err(invalid(
                "WSFR anchor cohort has duplicate witness identities",
            ));
        }
        for entry in cohort {
            if entry.witness_key == responder_key
                || entry.anchor_key == responder_key
                || witnesses.contains(&entry.anchor_key)
                || entry.witness_key == [0; 32]
                || entry.anchor_key == [0; 32]
            {
                return Err(invalid(
                    "WSFR anchor cohort requires independent authority, witness and responder keys",
                ));
            }
            for key in [entry.witness_key, entry.anchor_key] {
                if VerifyingKey::from_bytes(&key)
                    .map_err(|_| invalid("WSFR anchor cohort contains malformed public key"))?
                    .is_weak()
                {
                    return Err(invalid("WSFR anchor cohort contains weak public key"));
                }
            }
            let directory = std::fs::canonicalize(entry.authority_directory)?;
            if !directories.insert(directory.clone()) {
                return Err(invalid(
                    "WSFR anchor cohort reuses an authority state directory",
                ));
            }
            signed_anchor_bytes990(&directory, entry.anchor_key, entry.witness_key)?;
            enrolled.insert(entry.witness_key, (entry.anchor_key, directory));
        }
        Ok(Self {
            listener,
            enrolled,
            responder,
        })
    }

    pub fn local_addr(&self) -> Result<SocketAddr, DurabilityError> {
        Ok(self.listener.local_addr()?)
    }

    pub fn serve_one(&self) -> Result<(), DurabilityError> {
        let (mut stream, _) = self.listener.accept()?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut request = [0_u8; REQUEST_LEN];
        stream.read_exact(&mut request)?;
        if &request[..4] != REQUEST_MAGIC {
            return Err(invalid("WSFR anchor cohort request version invalid"));
        }
        let witness: [u8; 32] = request[36..]
            .try_into()
            .map_err(|_| invalid("WSFR anchor cohort witness truncated"))?;
        let (anchor_key, directory) = self
            .enrolled
            .get(&witness)
            .ok_or_else(|| invalid("WSFR anchor cohort has no pre-provisioned witness"))?;
        let signed = signed_anchor_bytes990(directory, *anchor_key, witness)?;
        let mut response = Vec::with_capacity(RESPONSE_LEN);
        response.extend_from_slice(RESPONSE_MAGIC);
        response.extend_from_slice(&request[4..36]);
        response.extend_from_slice(&signed);
        response.extend_from_slice(&self.responder.sign(&response).to_bytes());
        stream.write_all(&response)?;
        stream.flush()?;
        Ok(())
    }
}

/// Witness-side verifier: three pre-provisioned public keys and a remote endpoint.
/// It creates a fresh challenge on each admission; no private key is held here.
#[derive(Debug, Clone)]
pub struct TcpWsfrAnchorReadVerifier990 {
    endpoint: SocketAddr,
    timeout: Duration,
    pinned_anchor_key: [u8; 32],
    pinned_witness_key: [u8; 32],
    pinned_responder_key: [u8; 32],
}

impl TcpWsfrAnchorReadVerifier990 {
    pub fn new(
        endpoint: SocketAddr,
        timeout: Duration,
        pinned_anchor_key: [u8; 32],
        pinned_witness_key: [u8; 32],
        pinned_responder_key: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        if timeout.is_zero()
            || pinned_anchor_key == pinned_witness_key
            || pinned_responder_key == pinned_anchor_key
            || pinned_responder_key == pinned_witness_key
        {
            return Err(invalid(
                "WSFR remote anchor needs independent pinned keys and timeout",
            ));
        }
        for key in [pinned_anchor_key, pinned_witness_key, pinned_responder_key] {
            if key == [0; 32]
                || VerifyingKey::from_bytes(&key)
                    .map_err(|_| invalid("WSFR remote anchor pinned key is malformed"))?
                    .is_weak()
            {
                return Err(invalid("WSFR remote anchor pinned key is weak"));
            }
        }
        Ok(Self {
            endpoint,
            timeout,
            pinned_anchor_key,
            pinned_witness_key,
            pinned_responder_key,
        })
    }

    pub fn pinned_witness_key(&self) -> [u8; 32] {
        self.pinned_witness_key
    }

    pub fn require_committed990(&self, head: WsfrTrustHead989) -> Result<(), DurabilityError> {
        if head.witness_key() != self.pinned_witness_key {
            return Err(invalid(
                "WSFR remote anchor verification uses incorrect witness identity",
            ));
        }
        let mut nonce = [0_u8; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| invalid("WSFR remote anchor challenge entropy unavailable"))?;
        let mut stream = TcpStream::connect_timeout(&self.endpoint, self.timeout)?;
        stream.set_read_timeout(Some(self.timeout))?;
        stream.set_write_timeout(Some(self.timeout))?;
        stream.write_all(REQUEST_MAGIC)?;
        stream.write_all(&nonce)?;
        stream.write_all(&self.pinned_witness_key)?;
        stream.flush()?;
        let mut response = [0_u8; RESPONSE_LEN];
        stream.read_exact(&mut response)?;
        if &response[..4] != RESPONSE_MAGIC || response[4..36] != nonce {
            return Err(invalid("WSFR remote anchor response challenge mismatch"));
        }
        let responder = VerifyingKey::from_bytes(&self.pinned_responder_key)
            .map_err(|_| invalid("WSFR remote anchor responder key malformed"))?;
        let signature: [u8; 64] = response[RESPONSE_LEN - 64..]
            .try_into()
            .map_err(|_| invalid("WSFR remote anchor response signature truncated"))?;
        responder
            .verify_strict(
                &response[..RESPONSE_LEN - 64],
                &Signature::from_bytes(&signature),
            )
            .map_err(|_| invalid("WSFR remote anchor response signature invalid"))?;
        verify_signed_anchor_bytes990(
            &response[36..RESPONSE_LEN - 64],
            self.pinned_anchor_key,
            self.pinned_witness_key,
            head,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WsfrMonotoneAnchor989;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn head(key: &SigningKey, epoch: u64) -> WsfrTrustHead989 {
        let content = [
            b"CFMD/WSFR/REMOTE-ANCHOR-TEST/990".as_slice(),
            &epoch.to_le_bytes(),
        ]
        .concat();
        let mut bytes = content.clone();
        bytes.extend_from_slice(&key.sign(&content).to_bytes());
        WsfrTrustHead989::from_signed_snapshot(key.verifying_key().to_bytes(), epoch, &bytes)
            .unwrap()
    }

    #[test]
    fn cont990_remote_challenge_pending_and_stale_head_fail_closed() {
        let witness = SigningKey::from_bytes(&[201; 32]);
        let anchor_key = SigningKey::from_bytes(&[202; 32]);
        let responder = SigningKey::from_bytes(&[203; 32]);
        let dir = std::env::temp_dir().join(format!(
            "cfmd-cont990-anchor-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let old = head(&witness, 1);
        let next = head(&witness, 2);
        let mut admin =
            WsfrMonotoneAnchor989::bootstrap_admin989(&dir, anchor_key.clone(), old).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let authority = TcpWsfrAnchorReadServer990::from_listener(
            listener,
            &dir,
            anchor_key.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let endpoint = authority.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            for _ in 0..5 {
                authority.serve_one().unwrap();
            }
        });
        let verifier = TcpWsfrAnchorReadVerifier990::new(
            endpoint,
            Duration::from_secs(2),
            anchor_key.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        assert!(verifier.require_committed990(old).is_ok());
        assert!(
            TcpWsfrAnchorReadVerifier990::new(
                endpoint,
                Duration::from_secs(2),
                anchor_key.verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
            )
            .is_err()
        );
        let wrong_responder = TcpWsfrAnchorReadVerifier990::new(
            endpoint,
            Duration::from_secs(2),
            anchor_key.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
            SigningKey::from_bytes(&[204; 32])
                .verifying_key()
                .to_bytes(),
        )
        .unwrap();
        assert!(wrong_responder.require_committed990(old).is_err());
        admin.prepare989(old, next).unwrap();
        assert!(verifier.require_committed990(old).is_err());
        admin.confirm989(next).unwrap();
        assert!(verifier.require_committed990(old).is_err());
        assert!(verifier.require_committed990(next).is_ok());
        worker.join().unwrap();
        drop(admin);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cont991_two_rolled_back_witnesses_reject_cws2_with_surviving_cohort_anchor() {
        use crate::wsfr982::{
            SignedWsfrTransition982, WitnessReaderRegistry982, WsfrPhase982, WsfrSource982,
            WsfrTransitionKind982, WsfrTrustedIssuer983,
        };
        use crate::{TcpExternalFreshnessAuthority, TcpExternalFreshnessAuthorityServer};

        let issuer = SigningKey::from_bytes(&[171; 32]);
        let witnesses = [
            SigningKey::from_bytes(&[172; 32]),
            SigningKey::from_bytes(&[173; 32]),
        ];
        let anchors = [
            SigningKey::from_bytes(&[174; 32]),
            SigningKey::from_bytes(&[175; 32]),
        ];
        let responder = SigningKey::from_bytes(&[176; 32]);
        let source = WsfrSource982 {
            lineage: [177; 32],
            epoch: 2,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let root = std::env::temp_dir().join(format!(
            "cfmd-cont991-cohort-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let mut old_snapshots = Vec::new();
        let mut new_snapshots = Vec::new();
        let mut new_heads = Vec::new();
        let mut enrollment = Vec::new();
        for i in 0..2 {
            let wd = root.join(format!("witness-{i}"));
            let ad = root.join(format!("anchor-{i}"));
            let mut registry = WitnessReaderRegistry982::open(&wd, witnesses[i].clone()).unwrap();
            registry
                .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
                .unwrap();
            let old_head = registry.issuer_trust_head989().unwrap();
            old_snapshots.push(std::fs::read(wd.join(".cfmd-wsfr986-issuer-trust")).unwrap());
            registry
                .advance_issuer_trust986(Some(1), 2, &[], &[])
                .unwrap();
            let next_head = registry.issuer_trust_head989().unwrap();
            new_heads.push(next_head);
            new_snapshots.push(std::fs::read(wd.join(".cfmd-wsfr986-issuer-trust")).unwrap());
            drop(registry);
            let mut admin =
                WsfrMonotoneAnchor989::bootstrap_admin989(&ad, anchors[i].clone(), old_head)
                    .unwrap();
            admin.prepare989(old_head, next_head).unwrap();
            admin.confirm989(next_head).unwrap();
            drop(admin);
            enrollment.push(WsfrAnchorCohortEnrollment991 {
                witness_key: witnesses[i].verifying_key().to_bytes(),
                anchor_key: anchors[i].verifying_key().to_bytes(),
                authority_directory: ad,
            });
        }
        let invalid = TcpWsfrAnchorCohortReadServer991::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            vec![enrollment[0].clone(), enrollment[0].clone()],
            responder.clone(),
        );
        assert!(invalid.is_err());
        let server = TcpWsfrAnchorCohortReadServer991::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            enrollment,
            responder.clone(),
        )
        .unwrap();
        let anchor_endpoint = server.local_addr().unwrap();
        let anchor_worker = std::thread::spawn(move || {
            for _ in 0..8 {
                server.serve_one().unwrap();
            }
        });
        let mut source_workers = Vec::new();
        let mut witness_servers = Vec::new();
        let mut clients = Vec::new();
        let mut verifiers = Vec::new();
        for i in 0..2 {
            let verifier = TcpWsfrAnchorReadVerifier990::new(
                anchor_endpoint,
                Duration::from_secs(2),
                anchors[i].verifying_key().to_bytes(),
                witnesses[i].verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap();
            let source_server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                root.join(format!("source-anchor-{i}")),
                witnesses[i].verifying_key().to_bytes(),
                responder.clone(),
            )
            .unwrap();
            let source_endpoint = source_server.local_addr().unwrap();
            source_workers.push(std::thread::spawn(move || source_server.serve_one()));
            let source_verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
                source_endpoint,
                Duration::from_secs(2),
                witnesses[i].verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap();
            let server = TcpExternalFreshnessAuthorityServer::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                root.join(format!("witness-{i}")),
                witnesses[i].clone(),
            )
            .unwrap()
            .with_wsfr_remote_anchor990(verifier.clone())
            .unwrap()
            .with_wsfr_source_anchor992(source_verifier)
            .unwrap();
            clients.push(TcpExternalFreshnessAuthority::new(
                server.local_addr().unwrap(),
                Duration::from_secs(2),
                Duration::from_secs(2),
            ));
            witness_servers.push(server);
            verifiers.push(verifier);
        }
        let open =
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer).unwrap();
        let mut workers = witness_servers
            .into_iter()
            .map(|server| {
                std::thread::spawn(move || {
                    let first = server.serve_one();
                    let rollback = server.serve_one();
                    let partition = server.serve_one();
                    (first, rollback, partition)
                })
            })
            .collect::<Vec<_>>();
        for i in 0..2 {
            let receipt = clients[i]
                .wsfr982_transition(&open, witnesses[i].verifying_key().to_bytes())
                .unwrap();
            assert_eq!(receipt.phase, WsfrPhase982::Open);
        }
        for i in 0..2 {
            std::fs::write(
                root.join(format!("witness-{i}/.cfmd-wsfr986-issuer-trust")),
                &old_snapshots[i],
            )
            .unwrap();
        }
        for i in 0..2 {
            assert!(
                clients[i]
                    .wsfr982_transition(&open, witnesses[i].verifying_key().to_bytes())
                    .is_err()
            );
        }
        for i in 0..2 {
            std::fs::write(
                root.join(format!("witness-{i}/.cfmd-wsfr986-issuer-trust")),
                &new_snapshots[i],
            )
            .unwrap();
        }
        anchor_worker.join().unwrap();
        for i in 0..2 {
            assert!(verifiers[i].require_committed990(new_heads[i]).is_err());
            assert!(
                clients[i]
                    .wsfr982_transition(&open, witnesses[i].verifying_key().to_bytes())
                    .is_err()
            );
        }
        for worker in source_workers {
            worker.join().unwrap().unwrap();
        }
        for worker in workers.drain(..) {
            let (first, rollback, partition) = worker.join().unwrap();
            assert!(first.is_ok());
            assert!(rollback.is_err());
            assert!(partition.is_err());
        }
        for i in 0..2 {
            let registry = WitnessReaderRegistry982::open(
                root.join(format!("witness-{i}")),
                witnesses[i].clone(),
            )
            .unwrap();
            let state = registry.observe(source).unwrap().unwrap();
            assert_eq!(state.phase, WsfrPhase982::Open);
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn cont990_replayed_response_with_previous_nonce_is_rejected() {
        let witness = SigningKey::from_bytes(&[205; 32]);
        let anchor_key = SigningKey::from_bytes(&[206; 32]);
        let responder = SigningKey::from_bytes(&[207; 32]);
        let old = head(&witness, 1);
        let dir = std::env::temp_dir().join(format!(
            "cfmd-cont990-replay-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let admin =
            WsfrMonotoneAnchor989::bootstrap_admin989(&dir, anchor_key.clone(), old).unwrap();
        let signed = signed_anchor_bytes990(
            &dir,
            anchor_key.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
        )
        .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = listener.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            let mut old_response = Vec::new();
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = [0_u8; REQUEST_LEN];
                stream.read_exact(&mut request).unwrap();
                if old_response.is_empty() {
                    old_response.extend_from_slice(RESPONSE_MAGIC);
                    old_response.extend_from_slice(&request[4..36]);
                    old_response.extend_from_slice(&signed);
                    old_response.extend_from_slice(&responder.sign(&old_response).to_bytes());
                }
                stream.write_all(&old_response).unwrap();
            }
        });
        let verifier = TcpWsfrAnchorReadVerifier990::new(
            endpoint,
            Duration::from_secs(2),
            anchor_key.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
            SigningKey::from_bytes(&[207; 32])
                .verifying_key()
                .to_bytes(),
        )
        .unwrap();
        verifier.require_committed990(old).unwrap();
        assert!(verifier.require_committed990(old).is_err());
        worker.join().unwrap();
        drop(admin);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
