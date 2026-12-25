use std::collections::BTreeSet;

use kernel_auth::{Sha256Digest, TrustRootSet, sha256};

use crate::source_external_fence974::{
    advance_independent_source_floor974, verified_independent_source_floor_digest978,
};
use crate::{
    DurabilityError, DurableRevisionStore, ReplicationPeerAuthPolicy,
    SignedReplicationPeerEvidence, TcpExternalFreshnessAuthority,
};

/// One independently signed, durable source witness. All enrolled witnesses are mandatory;
/// a missing, stale, duplicated, or unreachable witness never falls back to another.
pub struct IndependentSourceWitness979<'a> {
    pub external: &'a mut TcpExternalFreshnessAuthority,
    pub trust: &'a TrustRootSet,
}

/// Canonical, order-independent intersection of independently signed exact-source cuts.
/// The intersection is evidence for read admission only, not historical owner release
/// or an authorization to destroy the original source history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceWitnessIntersection979 {
    pub commitment: Sha256Digest,
    pub witness_count: u16,
}

impl SourceWitnessIntersection979 {
    #[must_use]
    pub const fn permits_source_unlink(&self) -> bool {
        false
    }
}

fn reject() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "source witness intersection requires multiple independent unanimous signed floors",
    }
}

fn validate_witnesses(
    witnesses: &[IndependentSourceWitness979<'_>],
) -> Result<(), DurabilityError> {
    if !(2..=32).contains(&witnesses.len()) {
        return Err(reject());
    }
    let mut roots = BTreeSet::new();
    let mut endpoints = BTreeSet::new();
    for witness in witnesses {
        let endpoint = witness.external.endpoint976();
        if witness.trust.epoch() == 0
            || witness.trust.identity_digest().0 == [0; 32]
            || endpoint.port() == 0
            || endpoint.ip().is_unspecified()
            || !roots.insert(witness.trust.identity_digest().0)
            || !endpoints.insert(endpoint)
        {
            return Err(reject());
        }
    }
    Ok(())
}

/// Admission is the intersection of all exact-source signed cuts. Sorting witness identities
/// makes the commitment independent of supplied order. Divergence is a hard failure.
pub fn verify_source_witness_intersection979(
    witnesses: &mut [IndependentSourceWitness979<'_>],
    source_trust: &TrustRootSet,
    policy: &ReplicationPeerAuthPolicy,
    original: &SignedReplicationPeerEvidence,
) -> Result<SourceWitnessIntersection979, DurabilityError> {
    validate_witnesses(witnesses)?;
    let _source = *DurableRevisionStore::verify_foreign_signed_source_issue910(
        source_trust,
        policy,
        original,
    )?;
    let mut participants = Vec::with_capacity(witnesses.len());
    for batch in witnesses.chunks_mut(4) {
        let observed = std::thread::scope(|scope| {
            let workers: Vec<_> = batch
                .iter_mut()
                .map(|witness| {
                    scope.spawn(move || {
                        let record_digest = verified_independent_source_floor_digest978(
                            witness.external,
                            witness.trust,
                            source_trust,
                            policy,
                            original,
                        )?;
                        Ok::<_, DurabilityError>((witness.trust.identity_digest(), record_digest))
                    })
                })
                .collect();
            let mut result = Ok(Vec::with_capacity(workers.len()));
            for worker in workers {
                let observation = worker.join().map_err(|_| reject()).and_then(|value| value);
                match (&mut result, observation) {
                    (Ok(values), Ok(value)) => values.push(value),
                    (Ok(_), Err(error)) => result = Err(error),
                    (Err(_), _) => {}
                }
            }
            result
        })?;
        participants.extend(observed);
    }
    participants.sort_unstable_by_key(|(root, _)| root.0);
    let mut bytes = b"CFMD/SOURCE-WITNESS-INTERSECTION/979/V1\0".to_vec();
    bytes.extend_from_slice(&policy.cluster.0);
    bytes.extend_from_slice(&crate::replication::codec::encode_signed_peer_evidence(
        original,
    )?);
    bytes.extend_from_slice(&(participants.len() as u16).to_le_bytes());
    for (root, digest) in participants {
        bytes.extend_from_slice(&root.0);
        bytes.extend_from_slice(&digest.0);
    }
    Ok(SourceWitnessIntersection979 {
        commitment: sha256(&bytes),
        witness_count: witnesses.len() as u16,
    })
}

/// Monotone all-witness publish. Partial CAS success intentionally leaves admission blocked;
/// a retry converges via idempotent CAS without rewinding any independent authority.
/// The issuer advances witnesses; a receiver never advances an obsolete floor on admission.
pub fn advance_source_witness_intersection979(
    witnesses: &mut [IndependentSourceWitness979<'_>],
    source_trust: &TrustRootSet,
    policy: &ReplicationPeerAuthPolicy,
    original: &SignedReplicationPeerEvidence,
) -> Result<SourceWitnessIntersection979, DurabilityError> {
    validate_witnesses(witnesses)?;
    DurableRevisionStore::verify_foreign_signed_source_issue910(source_trust, policy, original)?;
    for witness in witnesses.iter_mut() {
        advance_independent_source_floor974(
            witness.external,
            witness.trust,
            source_trust,
            policy,
            original,
        )?;
    }
    verify_source_witness_intersection979(witnesses, source_trust, policy, original)
}
