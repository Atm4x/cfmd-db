use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use kernel_auth::{
    AuthorityDigest, FreshnessAuthorityState, FreshnessCut, SignedFreshnessAuthority, TrustRootSet,
    freshness_authority_record_digest, sha256, verify_freshness_authority,
};

use crate::{
    DurabilityError, DurableRevisionStore, ExternalFreshnessAuthority, ReplicationClusterId,
    ReplicationPeerAuthPolicy, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
};

fn reject() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "independent source fence requires latest signed source-qualified monotone cut",
    }
}

fn lineage(cluster: ReplicationClusterId, source: ReplicationSourceIssue834) -> [u8; 32] {
    let mut bytes = b"CFMD/EXTERNAL-SOURCE-FENCE/974/LINEAGE/V1\0".to_vec();
    bytes.extend_from_slice(&cluster.0);
    bytes.extend_from_slice(&source.origin.raw().to_le_bytes());
    bytes.extend_from_slice(&source.branch.raw().to_le_bytes());
    sha256(&bytes).0
}

fn source_digest(source: ReplicationSourceIssue834) -> AuthorityDigest {
    let mut bytes = b"CFMD/EXTERNAL-SOURCE-FENCE/974/ISSUE/V1\0".to_vec();
    bytes.extend_from_slice(&source.origin.raw().to_le_bytes());
    bytes.extend_from_slice(&source.branch.raw().to_le_bytes());
    bytes.extend_from_slice(&source.membership_epoch.to_le_bytes());
    bytes.extend_from_slice(&source.source_generation.to_le_bytes());
    bytes.extend_from_slice(&source.checkpoint_revision.raw().to_le_bytes());
    bytes.extend_from_slice(&source.manifest_root.0);
    bytes.extend_from_slice(&source.semantic_digest.0);
    bytes.extend_from_slice(&source.physical_digest.0);
    bytes.extend_from_slice(&source.retained_suffix_digest.0);
    AuthorityDigest(sha256(&bytes).0)
}

fn read_verified(
    external: &mut dyn ExternalFreshnessAuthority,
    anchor_trust: &TrustRootSet,
    cluster: ReplicationClusterId,
    source: ReplicationSourceIssue834,
) -> Result<Option<(SignedFreshnessAuthority, FreshnessCut)>, DurabilityError> {
    let Some(signed) = external.read_signed(lineage(cluster, source))? else {
        return Ok(None);
    };
    verify_freshness_authority(anchor_trust, &signed).map_err(|_| reject())?;
    let FreshnessAuthorityState::DurableCut(cut) = signed.state else {
        return Err(reject());
    };
    if cut.store_id != lineage(cluster, source)
        || cut.trust_root_epoch != anchor_trust.epoch()
        || cut.generation == 0
        || cut.generation_digest.0 == [0; 32]
    {
        return Err(reject());
    }
    Ok(Some((signed, cut)))
}

/// Read a separately persisted signed freshness floor. A missing, unreachable,
/// rolled-back or competing floor denies admission; this is not an erasure permit.
pub fn verified_independent_source_floor_digest978(
    external: &mut dyn ExternalFreshnessAuthority,
    anchor_trust: &TrustRootSet,
    source_trust: &TrustRootSet,
    policy: &ReplicationPeerAuthPolicy,
    original: &SignedReplicationPeerEvidence,
) -> Result<AuthorityDigest, DurabilityError> {
    let source = *DurableRevisionStore::verify_foreign_signed_source_issue910(
        source_trust,
        policy,
        original,
    )?;
    let (signed, cut) =
        read_verified(external, anchor_trust, policy.cluster, source)?.ok_or_else(reject)?;
    if cut.deployment_policy_epoch != source.membership_epoch
        || cut.wal_lsn != source.source_generation
        || cut.wal_digest != AuthorityDigest(source.retained_suffix_digest.0)
        || cut.generation_digest != source_digest(source)
    {
        return Err(reject());
    }
    Ok(freshness_authority_record_digest(&signed))
}

pub fn verify_independent_source_floor974(
    external: &mut dyn ExternalFreshnessAuthority,
    anchor_trust: &TrustRootSet,
    source_trust: &TrustRootSet,
    policy: &ReplicationPeerAuthPolicy,
    original: &SignedReplicationPeerEvidence,
) -> Result<(), DurabilityError> {
    verified_independent_source_floor_digest978(
        external,
        anchor_trust,
        source_trust,
        policy,
        original,
    )
    .map(|_| ())
}

/// CAS a new signed original source into the existing external freshness
/// authority. This is a monotone witness, never an alternate source issuer.
pub fn advance_independent_source_floor974(
    external: &mut dyn ExternalFreshnessAuthority,
    anchor_trust: &TrustRootSet,
    source_trust: &TrustRootSet,
    policy: &ReplicationPeerAuthPolicy,
    original: &SignedReplicationPeerEvidence,
) -> Result<bool, DurabilityError> {
    let source = *DurableRevisionStore::verify_foreign_signed_source_issue910(
        source_trust,
        policy,
        original,
    )?;
    let current = read_verified(external, anchor_trust, policy.cluster, source)?;
    let (serial, previous, expected) = match current {
        Some((signed, cut)) => {
            if cut.deployment_policy_epoch == source.membership_epoch
                && cut.wal_lsn == source.source_generation
                && cut.generation_digest == source_digest(source)
                && cut.wal_digest == AuthorityDigest(source.retained_suffix_digest.0)
            {
                return Ok(false);
            }
            if source.membership_epoch < cut.deployment_policy_epoch
                || (source.membership_epoch == cut.deployment_policy_epoch
                    && source.source_generation <= cut.wal_lsn)
            {
                return Err(reject());
            }
            (
                cut.generation.checked_add(1).ok_or_else(reject)?,
                Some(cut.generation_digest),
                Some(freshness_authority_record_digest(&signed)),
            )
        }
        None => (1, None, None),
    };
    let cut = FreshnessCut {
        store_id: lineage(policy.cluster, source),
        generation: serial,
        previous_generation: previous,
        generation_digest: source_digest(source),
        wal_lsn: source.source_generation,
        wal_digest: AuthorityDigest(source.retained_suffix_digest.0),
        trust_root_epoch: anchor_trust.epoch(),
        deployment_policy_epoch: source.membership_epoch,
    };
    let signed =
        external.compare_and_set_signed(expected, FreshnessAuthorityState::DurableCut(cut))?;
    verify_freshness_authority(anchor_trust, &signed).map_err(|_| reject())?;
    if signed.state != FreshnessAuthorityState::DurableCut(cut) {
        return Err(reject());
    }
    Ok(true)
}

/// Receiver-owned bootstrap binding stored in the original replication authority.
/// This is a stable trust identity, not a proof that the remote host cannot roll back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceiverExternalEnrollment976 {
    pub cluster: ReplicationClusterId,
    pub endpoint: SocketAddr,
    pub anchor_epoch: u64,
    pub anchor_identity: kernel_auth::Sha256Digest,
}

impl ReceiverExternalEnrollment976 {
    pub fn new(
        cluster: ReplicationClusterId,
        endpoint: SocketAddr,
        trust: &TrustRootSet,
    ) -> Result<Self, DurabilityError> {
        if trust.epoch() == 0 || endpoint.port() == 0 || endpoint.ip().is_unspecified() {
            return Err(reject());
        }
        Ok(Self {
            cluster,
            endpoint,
            anchor_epoch: trust.epoch(),
            anchor_identity: trust.identity_digest(),
        })
    }

    pub fn matches(
        &self,
        external: &crate::TcpExternalFreshnessAuthority,
        trust: &TrustRootSet,
        cluster: ReplicationClusterId,
    ) -> bool {
        self.cluster == cluster
            && self.endpoint == external.endpoint976()
            && self.anchor_epoch == trust.epoch()
            && self.anchor_identity == trust.identity_digest()
    }
}

pub(crate) fn encode_enrollment976(value: ReceiverExternalEnrollment976) -> Vec<u8> {
    let mut b = Vec::with_capacity(92);
    b.push(1);
    b.extend_from_slice(&value.cluster.0);
    b.extend_from_slice(&value.anchor_epoch.to_le_bytes());
    b.extend_from_slice(&value.anchor_identity.0);
    match value.endpoint.ip() {
        IpAddr::V4(ip) => {
            b.push(4);
            b.extend_from_slice(&ip.octets());
            b.extend_from_slice(&[0; 12]);
        }
        IpAddr::V6(ip) => {
            b.push(6);
            b.extend_from_slice(&ip.octets());
        }
    }
    b.extend_from_slice(&value.endpoint.port().to_le_bytes());
    b
}

pub(crate) fn decode_enrollment976(
    bytes: &[u8],
) -> Result<ReceiverExternalEnrollment976, &'static str> {
    if bytes.len() != 92 || bytes[0] != 1 {
        return Err("receiver external enrollment format");
    }
    let cluster = ReplicationClusterId(bytes[1..33].try_into().map_err(|_| "external cluster")?);
    let anchor_epoch = u64::from_le_bytes(
        bytes[33..41]
            .try_into()
            .map_err(|_| "external anchor epoch")?,
    );
    let anchor_identity = kernel_auth::Sha256Digest(
        bytes[41..73]
            .try_into()
            .map_err(|_| "external anchor identity")?,
    );
    let ip = match bytes[73] {
        4 if bytes[78..90].iter().all(|v| *v == 0) => {
            IpAddr::V4(Ipv4Addr::new(bytes[74], bytes[75], bytes[76], bytes[77]))
        }
        6 => IpAddr::V6(Ipv6Addr::from(
            <[u8; 16]>::try_from(&bytes[74..90]).map_err(|_| "external ipv6")?,
        )),
        _ => return Err("external endpoint family"),
    };
    let port = u16::from_le_bytes([bytes[90], bytes[91]]);
    if port == 0
        || ip.is_unspecified()
        || anchor_epoch == 0
        || anchor_identity.0 == [0; 32]
        || cluster.0 == [0; 32]
    {
        return Err("external enrollment contains empty authority");
    }
    Ok(ReceiverExternalEnrollment976 {
        cluster,
        endpoint: SocketAddr::new(ip, port),
        anchor_epoch,
        anchor_identity,
    })
}
