use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use kernel_auth::{Sha256Digest, sha256};

use crate::source_witness_intersection979::IndependentSourceWitness979;
use crate::{DurabilityError, ReplicationClusterId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceWitnessIdentity980 {
    pub endpoint: SocketAddr,
    pub epoch: u64,
    pub trust_root: Sha256Digest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiverWitnessEnrollment980 {
    pub cluster: ReplicationClusterId,
    identities: Vec<SourceWitnessIdentity980>,
    commitment: Sha256Digest,
}

fn reject() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "immutable source witness enrollment requires 2..32 unique trusted authorities",
    }
}

fn identity_key(identity: &SourceWitnessIdentity980) -> (SocketAddr, [u8; 32]) {
    (identity.endpoint, identity.trust_root.0)
}

impl ReceiverWitnessEnrollment980 {
    pub fn new(
        cluster: ReplicationClusterId,
        witnesses: &[IndependentSourceWitness979<'_>],
    ) -> Result<Self, DurabilityError> {
        let identities = witnesses
            .iter()
            .map(|w| SourceWitnessIdentity980 {
                endpoint: w.external.endpoint976(),
                epoch: w.trust.epoch(),
                trust_root: w.trust.identity_digest(),
            })
            .collect();
        Self::from_identities(cluster, identities)
    }

    fn from_identities(
        cluster: ReplicationClusterId,
        mut identities: Vec<SourceWitnessIdentity980>,
    ) -> Result<Self, DurabilityError> {
        if cluster.0 == [0; 32] || !(2..=32).contains(&identities.len()) {
            return Err(reject());
        }
        identities.sort_unstable_by_key(identity_key);
        let mut roots = BTreeSet::new();
        let mut endpoints = BTreeSet::new();
        for id in &identities {
            if id.epoch == 0
                || id.trust_root.0 == [0; 32]
                || id.endpoint.port() == 0
                || id.endpoint.ip().is_unspecified()
                || !roots.insert(id.trust_root.0)
                || !endpoints.insert(id.endpoint)
            {
                return Err(reject());
            }
        }
        let mut enrollment = Self {
            cluster,
            identities,
            commitment: Sha256Digest([0; 32]),
        };
        enrollment.commitment = sha256(&enrollment.canonical_bytes());
        Ok(enrollment)
    }

    pub fn matches(
        &self,
        witnesses: &[IndependentSourceWitness979<'_>],
        cluster: ReplicationClusterId,
    ) -> bool {
        Self::new(cluster, witnesses).is_ok_and(|present| present == *self)
    }

    pub(crate) fn matches_wsfr_identities982(
        &self,
        identities: Vec<SourceWitnessIdentity980>,
    ) -> bool {
        Self::from_identities(self.cluster, identities).is_ok_and(|present| present == *self)
    }

    #[must_use]
    pub fn witness_count(&self) -> usize {
        self.identities.len()
    }

    #[must_use]
    pub fn commitment(&self) -> Sha256Digest {
        self.commitment
    }

    fn canonical_bytes(&self) -> Vec<u8> {
        let mut bytes = b"CFMD/RECEIVER-WITNESS-ENROLLMENT/980/V1\0".to_vec();
        bytes.extend_from_slice(&self.cluster.0);
        bytes.push(self.identities.len() as u8);
        for id in &self.identities {
            bytes.extend_from_slice(&id.epoch.to_le_bytes());
            bytes.extend_from_slice(&id.trust_root.0);
            match id.endpoint.ip() {
                IpAddr::V4(ip) => {
                    bytes.push(4);
                    bytes.extend_from_slice(&ip.octets());
                    bytes.extend_from_slice(&[0; 12]);
                }
                IpAddr::V6(ip) => {
                    bytes.push(6);
                    bytes.extend_from_slice(&ip.octets());
                }
            }
            bytes.extend_from_slice(&id.endpoint.port().to_le_bytes());
        }
        bytes
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut bytes = vec![1];
        bytes.extend_from_slice(&self.cluster.0);
        bytes.push(self.identities.len() as u8);
        bytes.extend_from_slice(
            &self.canonical_bytes()[b"CFMD/RECEIVER-WITNESS-ENROLLMENT/980/V1\0".len() + 33..],
        );
        bytes.extend_from_slice(&self.commitment.0);
        bytes
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 34 + 2 * 59 + 32 || bytes[0] != 1 {
            return Err("invalid witness enrollment version");
        }
        let cluster = ReplicationClusterId(
            bytes[1..33]
                .try_into()
                .map_err(|_| "invalid witness cluster")?,
        );
        let count = bytes[33] as usize;
        if !(2..=32).contains(&count) || bytes.len() != 34 + count * 59 + 32 {
            return Err("invalid witness count or length");
        }
        let mut identities = Vec::with_capacity(count);
        for i in 0..count {
            let at = 34 + i * 59;
            let epoch = u64::from_le_bytes(bytes[at..at + 8].try_into().map_err(|_| "epoch")?);
            let trust_root = Sha256Digest(bytes[at + 8..at + 40].try_into().map_err(|_| "root")?);
            let ip = match bytes[at + 40] {
                4 if bytes[at + 45..at + 57].iter().all(|v| *v == 0) => IpAddr::V4(Ipv4Addr::new(
                    bytes[at + 41],
                    bytes[at + 42],
                    bytes[at + 43],
                    bytes[at + 44],
                )),
                6 => IpAddr::V6(Ipv6Addr::from(
                    <[u8; 16]>::try_from(&bytes[at + 41..at + 57]).map_err(|_| "ipv6")?,
                )),
                _ => return Err("invalid witness address"),
            };
            let port = u16::from_le_bytes(bytes[at + 57..at + 59].try_into().map_err(|_| "port")?);
            identities.push(SourceWitnessIdentity980 {
                endpoint: SocketAddr::new(ip, port),
                epoch,
                trust_root,
            });
        }
        let decoded = Self::from_identities(cluster, identities.clone())
            .map_err(|_| "duplicate or invalid witness")?;
        if decoded.identities != identities || bytes[34 + count * 59..] != decoded.commitment.0 {
            return Err("non-canonical or mismatched witness enrollment");
        }
        Ok(decoded)
    }
}
