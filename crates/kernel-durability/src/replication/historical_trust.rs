use kernel_auth::{KeyId, Sha256Digest, SignedTrustRotation, TrustRootSet, sha256};

use super::codec::{authentication_receipt, encode_peer_auth_policy};
use super::{
    ReplicationAuthenticationReceipt, ReplicationPeerAuthPolicy, ReplicationPeerEvidence,
    ReplicationSourceIssue834, SignedReplicationPeerEvidence, protocol,
    replication_peer_evidence_signing_message,
};
use crate::runtime::DurabilityError;

const HISTORICAL_POLICY_DOMAIN: &[u8] = b"cfmd.replication.historical-trust-transition.860\0";
const HISTORICAL_CHAIN_DOMAIN: &[u8] = b"cfmd.replication.historical-trust-chain.860\0";

/// Cross-signed trust-root and peer-policy transition. This is an external
/// verification artifact, not a competing durable replication authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalTrustTransition860 {
    pub rotation: SignedTrustRotation,
    pub policy: ReplicationPeerAuthPolicy,
    pub previous_signer: KeyId,
    pub previous_signature: [u8; 64],
    pub next_signer: KeyId,
    pub next_signature: [u8; 64],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifiedHistoricalSourceIssue860 {
    pub issue: ReplicationSourceIssue834,
    pub receipt: ReplicationAuthenticationReceipt,
    pub policy_digest: Sha256Digest,
    pub chain_digest: Sha256Digest,
}

fn policy_digest860(policy: &ReplicationPeerAuthPolicy) -> Result<Sha256Digest, DurabilityError> {
    Ok(sha256(&encode_peer_auth_policy(policy)?))
}

fn check_policy_roots860(
    policy: &ReplicationPeerAuthPolicy,
    roots: &TrustRootSet,
) -> Result<(), DurabilityError> {
    if policy.cluster.0 == [0; 32]
        || policy.trust_epoch == 0
        || policy.trust_epoch != roots.epoch()
        || policy.peer_keys.is_empty()
        || policy.peer_keys.keys().any(|replica| replica.raw() == 0)
        || policy.peer_keys.values().any(|key| !roots.contains(*key))
    {
        return Err(protocol(
            "historical peer policy is not covered by pinned trust roots",
        ));
    }
    Ok(())
}

/// Domain-separated bytes jointly signed by one root from each epoch. An
/// independently pinned anchor policy and root set are required for verification.
pub fn historical_policy_transition_message860(
    previous: &ReplicationPeerAuthPolicy,
    next: &ReplicationPeerAuthPolicy,
    rotation: &SignedTrustRotation,
) -> Result<Vec<u8>, DurabilityError> {
    if previous.cluster.0 == [0; 32]
        || previous.cluster != next.cluster
        || previous.trust_epoch == 0
        || previous.trust_epoch.checked_add(1) != Some(next.trust_epoch)
        || rotation.current_epoch != previous.trust_epoch
        || rotation.next_epoch != next.trust_epoch
    {
        return Err(protocol(
            "historical policy rotation has a gap or changed cluster",
        ));
    }
    let mut message = HISTORICAL_POLICY_DOMAIN.to_vec();
    message.extend_from_slice(&policy_digest860(previous)?.0);
    message.extend_from_slice(&policy_digest860(next)?.0);
    message.extend_from_slice(&rotation.current_epoch.to_le_bytes());
    message.extend_from_slice(&rotation.next_epoch.to_le_bytes());
    message.extend_from_slice(&rotation.signer.0);
    message.extend_from_slice(&rotation.signature);
    let count = u32::try_from(rotation.next_verifying_keys.len())
        .map_err(|_| protocol("historical rotation key list is too long"))?;
    message.extend_from_slice(&count.to_le_bytes());
    for key in &rotation.next_verifying_keys {
        message.extend_from_slice(key);
    }
    Ok(message)
}

/// Fully recomputed trust chain. `anchor` must be independently pinned by the caller:
/// a stored journal anchor alone is never a global proof of root identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedHistoricalTrustChain861 {
    pub roots: TrustRootSet,
    pub policy: ReplicationPeerAuthPolicy,
    pub chain_digest: Sha256Digest,
}

pub fn verify_historical_trust_chain861(
    anchored_roots: &TrustRootSet,
    anchored_policy: &ReplicationPeerAuthPolicy,
    transitions: &[HistoricalTrustTransition860],
) -> Result<VerifiedHistoricalTrustChain861, DurabilityError> {
    check_policy_roots860(anchored_policy, anchored_roots)?;
    let mut policy = anchored_policy.clone();
    let mut roots = anchored_roots.clone();
    let mut transcript = HISTORICAL_CHAIN_DOMAIN.to_vec();
    transcript.extend_from_slice(&policy_digest860(&policy)?.0);
    transcript.extend_from_slice(&roots.identity_digest().0);

    for transition in transitions {
        let next_roots = roots
            .apply_rotation(&transition.rotation)
            .map_err(|_| protocol("historical trust-root rotation signature or epoch invalid"))?;
        check_policy_roots860(&transition.policy, &next_roots)?;
        let message = historical_policy_transition_message860(
            &policy,
            &transition.policy,
            &transition.rotation,
        )?;
        roots
            .verify_message(
                transition.previous_signer,
                &message,
                &transition.previous_signature,
            )
            .map_err(|_| protocol("historical policy lacks previous-root endorsement"))?;
        next_roots
            .verify_message(transition.next_signer, &message, &transition.next_signature)
            .map_err(|_| protocol("historical policy lacks next-root endorsement"))?;
        transcript.extend_from_slice(&sha256(&message).0);
        transcript.extend_from_slice(&transition.previous_signer.0);
        transcript.extend_from_slice(&transition.previous_signature);
        transcript.extend_from_slice(&transition.next_signer.0);
        transcript.extend_from_slice(&transition.next_signature);
        transcript.extend_from_slice(&next_roots.identity_digest().0);
        policy = transition.policy.clone();
        roots = next_roots;
    }

    Ok(VerifiedHistoricalTrustChain861 {
        roots,
        policy,
        chain_digest: sha256(&transcript),
    })
}

/// Verify a historical SourceIssue using an *independently pinned* anchor,
/// with mandatory cross-signed policy rotations. Does not assert native birth,
/// source-disk custody, foreign fsync or causal WAL retention closure.
pub fn verify_historical_signed_source_issue860(
    anchored_roots: &TrustRootSet,
    anchored_policy: &ReplicationPeerAuthPolicy,
    transitions: &[HistoricalTrustTransition860],
    signed: &SignedReplicationPeerEvidence,
) -> Result<VerifiedHistoricalSourceIssue860, DurabilityError> {
    let chain = verify_historical_trust_chain861(anchored_roots, anchored_policy, transitions)?;
    let policy = chain.policy;
    let roots = chain.roots;
    let ReplicationPeerEvidence::SourceIssue(issue) = signed.evidence else {
        return Err(protocol(
            "historical trust verification requires a signed source issue",
        ));
    };
    if signed.trust_epoch != roots.epoch()
        || issue.membership_epoch == 0
        || issue.source_generation == 0
        || issue.origin.raw() == 0
        || issue.branch.raw() == 0
        || [
            issue.manifest_root,
            issue.semantic_digest,
            issue.physical_digest,
            issue.retained_suffix_digest,
        ]
        .iter()
        .any(|digest| digest.0 == [0; 32])
        || policy.peer_keys.get(&issue.origin) != Some(&signed.signer)
    {
        return Err(protocol(
            "historical source issue is not authorized by anchored policy",
        ));
    }
    let message = replication_peer_evidence_signing_message(
        policy.cluster,
        signed.trust_epoch,
        signed.signer,
        &signed.evidence,
    )?;
    roots
        .verify_message(signed.signer, &message, &signed.signature)
        .map_err(|_| protocol("historical source issue signature invalid"))?;
    let receipt = authentication_receipt(signed)?;
    Ok(VerifiedHistoricalSourceIssue860 {
        issue,
        receipt,
        policy_digest: policy_digest860(&policy)?,
        chain_digest: chain.chain_digest,
    })
}

/// Checking a separately pinned chain head rejects otherwise valid alternate
/// signing histories. The pin must be obtained out of band; a signed history
/// alone cannot discover a conflicting history withheld by its issuer.
pub fn verify_historical_source_at_pinned_head860(
    anchored_roots: &TrustRootSet,
    anchored_policy: &ReplicationPeerAuthPolicy,
    transitions: &[HistoricalTrustTransition860],
    signed: &SignedReplicationPeerEvidence,
    independently_pinned_head: Sha256Digest,
) -> Result<VerifiedHistoricalSourceIssue860, DurabilityError> {
    let verified = verify_historical_signed_source_issue860(
        anchored_roots,
        anchored_policy,
        transitions,
        signed,
    )?;
    if verified.chain_digest != independently_pinned_head {
        return Err(protocol(
            "historical trust chain disagrees with independently pinned head",
        ));
    }
    Ok(verified)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replication::{ReplicaId, ReplicationBranchId, ReplicationClusterId};
    use ed25519_dalek::{Signer, SigningKey};
    use kernel_auth::{key_id, sign_trust_rotation};
    use kernel_types::RevisionId;
    use std::collections::BTreeMap;

    fn key(seed: u8) -> SigningKey {
        SigningKey::from_bytes(&[seed; 32])
    }

    fn policy(epoch: u64, cluster: u8, signer: &SigningKey) -> ReplicationPeerAuthPolicy {
        ReplicationPeerAuthPolicy {
            cluster: ReplicationClusterId([cluster; 32]),
            trust_epoch: epoch,
            peer_keys: BTreeMap::from([(
                ReplicaId::new(3),
                key_id(signer.verifying_key().as_bytes()),
            )]),
        }
    }

    fn transition(
        prior: &ReplicationPeerAuthPolicy,
        next: ReplicationPeerAuthPolicy,
        old: &SigningKey,
        new: &SigningKey,
    ) -> HistoricalTrustTransition860 {
        let rotation = sign_trust_rotation(
            old,
            prior.trust_epoch,
            next.trust_epoch,
            vec![new.verifying_key().to_bytes()],
        )
        .unwrap();
        let message = historical_policy_transition_message860(prior, &next, &rotation).unwrap();
        HistoricalTrustTransition860 {
            rotation,
            policy: next,
            previous_signer: key_id(old.verifying_key().as_bytes()),
            previous_signature: old.sign(&message).to_bytes(),
            next_signer: key_id(new.verifying_key().as_bytes()),
            next_signature: new.sign(&message).to_bytes(),
        }
    }

    fn signed_issue(epoch: u64, cluster: u8, key: &SigningKey) -> SignedReplicationPeerEvidence {
        let evidence = ReplicationPeerEvidence::SourceIssue(ReplicationSourceIssue834 {
            origin: ReplicaId::new(3),
            branch: ReplicationBranchId::new(15),
            membership_epoch: 1,
            source_generation: 8,
            checkpoint_revision: RevisionId::new(4),
            manifest_root: Sha256Digest([1; 32]),
            semantic_digest: Sha256Digest([2; 32]),
            physical_digest: Sha256Digest([3; 32]),
            retained_suffix_digest: Sha256Digest([4; 32]),
        });
        let signer = key_id(key.verifying_key().as_bytes());
        let message = replication_peer_evidence_signing_message(
            ReplicationClusterId([cluster; 32]),
            epoch,
            signer,
            &evidence,
        )
        .unwrap();
        SignedReplicationPeerEvidence {
            trust_epoch: epoch,
            signer,
            evidence,
            signature: key.sign(&message).to_bytes(),
        }
    }

    #[test]
    fn cont860_historical_trust_roots_accept_independent_anchor_and_reject_replay() {
        let a = key(21);
        let b = key(22);
        let c = key(23);
        let outsider = key(24);
        let anchored = TrustRootSet::bootstrap(5, &[a.verifying_key().to_bytes()]).unwrap();
        let p5 = policy(5, 33, &a);
        let p6 = policy(6, 33, &b);
        let p7 = policy(7, 33, &c);
        let t56 = transition(&p5, p6.clone(), &a, &b);
        let t67 = transition(&p6, p7, &b, &c);
        let issue = signed_issue(7, 33, &c);
        let verified = verify_historical_signed_source_issue860(
            &anchored,
            &p5,
            &[t56.clone(), t67.clone()],
            &issue,
        )
        .unwrap();
        assert_eq!(verified.receipt.trust_epoch, 7);
        assert_eq!(verified.issue.branch.raw(), 15);
        assert!(
            verify_historical_source_at_pinned_head860(
                &anchored,
                &p5,
                &[t56.clone(), t67.clone()],
                &issue,
                verified.chain_digest,
            )
            .is_ok()
        );
        assert!(
            verify_historical_source_at_pinned_head860(
                &anchored,
                &p5,
                &[t56.clone(), t67.clone()],
                &issue,
                Sha256Digest([0; 32]),
            )
            .is_err()
        );
        let other_anchored = TrustRootSet::bootstrap(
            5,
            &[
                a.verifying_key().to_bytes(),
                outsider.verifying_key().to_bytes(),
            ],
        )
        .unwrap();
        let alternate_anchor = verify_historical_signed_source_issue860(
            &other_anchored,
            &p5,
            &[t56.clone(), t67.clone()],
            &issue,
        )
        .unwrap();
        assert_ne!(alternate_anchor.chain_digest, verified.chain_digest);

        assert_eq!(
            verified.policy_digest,
            policy_digest860(&t67.policy).unwrap()
        );

        assert!(
            verify_historical_signed_source_issue860(&anchored, &p5, &[t67.clone()], &issue)
                .is_err()
        );
        assert!(
            verify_historical_signed_source_issue860(&anchored, &p5, &[t56.clone()], &issue)
                .is_err()
        );
        assert!(
            verify_historical_signed_source_issue860(
                &anchored,
                &p5,
                &[t56.clone(), t56.clone()],
                &issue
            )
            .is_err()
        );
        let mut tampered = t67.clone();
        tampered.policy.cluster = ReplicationClusterId([7; 32]);
        assert!(
            verify_historical_signed_source_issue860(
                &anchored,
                &p5,
                &[t56.clone(), tampered],
                &issue
            )
            .is_err()
        );
        let mut forged = t67.clone();
        forged.next_signature = outsider
            .sign(
                &historical_policy_transition_message860(&p6, &forged.policy, &forged.rotation)
                    .unwrap(),
            )
            .to_bytes();
        assert!(
            verify_historical_signed_source_issue860(
                &anchored,
                &p5,
                &[t56.clone(), forged],
                &issue
            )
            .is_err()
        );
        let mut forged = issue.clone();
        if let ReplicationPeerEvidence::SourceIssue(ref mut source) = forged.evidence {
            source.manifest_root = Sha256Digest([9; 32]);
        }
        assert!(
            verify_historical_signed_source_issue860(
                &anchored,
                &p5,
                &[t56.clone(), t67.clone()],
                &forged
            )
            .is_err()
        );
        let replay = signed_issue(7, 44, &c);
        assert!(
            verify_historical_signed_source_issue860(&anchored, &p5, &[t56, t67], &replay).is_err()
        );
    }
}
