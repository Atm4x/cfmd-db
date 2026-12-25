use kernel_auth::{Sha256Digest, TrustRootSet};

use super::ReplicationAuthorityJournal;
use crate::replication::codec::{KIND_HISTORICAL_TRUST_ANCHOR, KIND_HISTORICAL_TRUST_TRANSITION};
use crate::replication::historical_trust_journal::{
    encode_trust_anchor861, encode_trust_transition861,
};
use crate::replication::{
    HistoricalTrustAnchor861, HistoricalTrustTransition860, ReplicationPeerAuthPolicy, protocol,
    verify_historical_trust_chain861,
};
use crate::runtime::DurabilityError;

impl ReplicationAuthorityJournal {
    /// Writes the genesis claim to the *original* replication authority.
    /// `independently_pinned_roots` must come from outside the journal.
    pub(crate) fn record_historical_trust_anchor861(
        &mut self,
        independently_pinned_roots: &TrustRootSet,
        anchor: HistoricalTrustAnchor861,
    ) -> Result<(), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let roots = anchor.root_set()?;
        if roots != *independently_pinned_roots {
            return Err(protocol(
                "trust genesis does not match independently supplied roots",
            ));
        }
        verify_historical_trust_chain861(&roots, &anchor.policy, &[])?;
        if self.peer_auth_policy.as_ref() != Some(&anchor.policy) {
            return Err(protocol(
                "genesis is not the installed original peer-auth policy",
            ));
        }
        if let Some(previous) = &self.historical_trust_anchor861 {
            if previous == &anchor {
                return Ok(());
            }
            return Err(protocol("cannot replace already journaled trust genesis"));
        }
        let payload = encode_trust_anchor861(&anchor)?;
        self.append_frame(KIND_HISTORICAL_TRUST_ANCHOR, &payload)?;
        self.historical_trust_anchor861 = Some(anchor);
        Ok(())
    }

    pub(super) fn replay_historical_trust_anchor861(
        &mut self,
        anchor: HistoricalTrustAnchor861,
    ) -> Result<(), DurabilityError> {
        if self.historical_trust_anchor861.is_some()
            || !self.historical_trust_transitions861.is_empty()
        {
            return Err(protocol("duplicate historical trust genesis"));
        }
        let roots = anchor.root_set()?;
        verify_historical_trust_chain861(&roots, &anchor.policy, &[])?;
        if self.peer_auth_policy.as_ref() != Some(&anchor.policy) {
            return Err(protocol(
                "trust genesis disagrees with original policy journal",
            ));
        }
        self.historical_trust_anchor861 = Some(anchor);
        Ok(())
    }

    /// Atomic one-frame cross-signed transition. Updates the same peer-auth
    /// policy used by the ordinary authenticated-evidence publisher.
    pub(crate) fn record_historical_trust_transition861(
        &mut self,
        transition: HistoricalTrustTransition860,
        independently_pinned_roots: &TrustRootSet,
        independently_pinned_genesis_policy: &ReplicationPeerAuthPolicy,
        independently_pinned_previous_head: Sha256Digest,
    ) -> Result<Sha256Digest, DurabilityError> {
        if !self.verified_historical_trust_head861(
            independently_pinned_roots,
            independently_pinned_genesis_policy,
            independently_pinned_previous_head,
        ) {
            return Err(protocol(
                "trust rotation requires independently pinned previous history",
            ));
        }
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let verified = self.verify_next_historical_trust_transition861(&transition)?;
        let payload = encode_trust_transition861(&transition)?;
        self.append_frame(KIND_HISTORICAL_TRUST_TRANSITION, &payload)?;
        self.peer_auth_policy = Some(transition.policy.clone());
        self.historical_trust_transitions861.push(transition);
        Ok(verified)
    }

    fn verify_next_historical_trust_transition861(
        &self,
        transition: &HistoricalTrustTransition860,
    ) -> Result<Sha256Digest, DurabilityError> {
        let anchor = self
            .historical_trust_anchor861
            .as_ref()
            .ok_or_else(|| protocol("signed trust rotation requires original anchored genesis"))?;
        let roots = anchor.root_set()?;
        let previous = verify_historical_trust_chain861(
            &roots,
            &anchor.policy,
            &self.historical_trust_transitions861,
        )?;
        if self.peer_auth_policy.as_ref() != Some(&previous.policy) {
            return Err(protocol(
                "installed peer policy diverges from signed trust history",
            ));
        }
        if transition.rotation.current_epoch != previous.roots.epoch() {
            return Err(protocol(
                "historical trust transition is missing, repeated or competing",
            ));
        }
        if let Some(membership) = self.current_membership()
            && membership
                .members
                .iter()
                .any(|m| !transition.policy.peer_keys.contains_key(m))
        {
            return Err(protocol("signed trust policy excludes a current member"));
        }
        let mut all = self.historical_trust_transitions861.clone();
        all.push(transition.clone());
        let next = verify_historical_trust_chain861(&roots, &anchor.policy, &all)?;
        Ok(next.chain_digest)
    }

    pub(super) fn replay_historical_trust_transition861(
        &mut self,
        transition: HistoricalTrustTransition860,
    ) -> Result<(), DurabilityError> {
        self.verify_next_historical_trust_transition861(&transition)?;
        self.peer_auth_policy = Some(transition.policy.clone());
        self.historical_trust_transitions861.push(transition);
        Ok(())
    }

    /// A journaled anchor is not independent evidence. The caller must supply
    /// its *own* roots, genesis policy, and separately pinned expected head.
    pub(crate) fn verified_historical_trust_head861(
        &self,
        independently_pinned_roots: &TrustRootSet,
        independently_pinned_policy: &ReplicationPeerAuthPolicy,
        independently_pinned_head: Sha256Digest,
    ) -> bool {
        let Some(anchor) = &self.historical_trust_anchor861 else {
            return false;
        };
        if self.poisoned
            || anchor.policy != *independently_pinned_policy
            || anchor.root_set().ok().as_ref() != Some(independently_pinned_roots)
        {
            return false;
        }
        let Ok(verified) = verify_historical_trust_chain861(
            independently_pinned_roots,
            independently_pinned_policy,
            &self.historical_trust_transitions861,
        ) else {
            return false;
        };
        verified.chain_digest == independently_pinned_head
            && self.peer_auth_policy.as_ref() == Some(&verified.policy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replication::{
        ReplicaId, ReplicationClusterId, historical_policy_transition_message860,
    };
    use ed25519_dalek::{Signer, SigningKey};
    use kernel_auth::{key_id, sign_trust_rotation};
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_NUMBER: AtomicU64 = AtomicU64::new(0);

    fn policy(epoch: u64, signer: &SigningKey) -> ReplicationPeerAuthPolicy {
        ReplicationPeerAuthPolicy {
            cluster: ReplicationClusterId([91; 32]),
            trust_epoch: epoch,
            peer_keys: BTreeMap::from([(
                ReplicaId::new(3),
                key_id(signer.verifying_key().as_bytes()),
            )]),
        }
    }

    fn transition(
        previous: &ReplicationPeerAuthPolicy,
        next: ReplicationPeerAuthPolicy,
        old: &SigningKey,
        new: &SigningKey,
    ) -> HistoricalTrustTransition860 {
        let rotation = sign_trust_rotation(
            old,
            previous.trust_epoch,
            next.trust_epoch,
            vec![new.verifying_key().to_bytes()],
        )
        .unwrap();
        let message = historical_policy_transition_message860(previous, &next, &rotation).unwrap();
        HistoricalTrustTransition860 {
            rotation,
            policy: next,
            previous_signer: key_id(old.verifying_key().as_bytes()),
            previous_signature: old.sign(&message).to_bytes(),
            next_signer: key_id(new.verifying_key().as_bytes()),
            next_signature: new.sign(&message).to_bytes(),
        }
    }

    #[test]
    fn cont861_signed_trust_transitions_survive_original_wal_replay_and_compaction() {
        let old = SigningKey::from_bytes(&[31; 32]);
        let middle = SigningKey::from_bytes(&[32; 32]);
        let last = SigningKey::from_bytes(&[33; 32]);
        let roots = TrustRootSet::bootstrap(7, &[old.verifying_key().to_bytes()]).unwrap();
        let genesis = policy(7, &old);
        let anchor = HistoricalTrustAnchor861 {
            roots: vec![old.verifying_key().to_bytes()],
            policy: genesis.clone(),
        };
        let mut journal =
            ReplicationAuthorityJournal::open_single_file("cont861", &[], &[]).unwrap();
        journal
            .install_peer_auth_policy(genesis.clone(), &roots)
            .unwrap();
        let outsider = TrustRootSet::bootstrap(7, &[middle.verifying_key().to_bytes()]).unwrap();
        assert!(
            journal
                .record_historical_trust_anchor861(&outsider, anchor.clone())
                .is_err()
        );
        assert!(
            journal
                .record_historical_trust_anchor861(&roots, anchor.clone())
                .is_ok()
        );
        assert!(
            journal
                .record_historical_trust_anchor861(&roots, anchor.clone())
                .is_ok()
        );

        let genesis_head = verify_historical_trust_chain861(&roots, &genesis, &[])
            .unwrap()
            .chain_digest;
        let next = policy(8, &middle);
        let signed1 = transition(&genesis, next.clone(), &old, &middle);
        let mut wrong = signed1.clone();
        wrong.previous_signature[0] ^= 1;
        assert!(
            journal
                .record_historical_trust_transition861(wrong, &roots, &genesis, genesis_head)
                .is_err()
        );
        let head1 = journal
            .record_historical_trust_transition861(signed1.clone(), &roots, &genesis, genesis_head)
            .unwrap();
        let final_policy = policy(9, &last);
        let signed2 = transition(&next, final_policy.clone(), &middle, &last);
        let head2 = journal
            .record_historical_trust_transition861(signed2.clone(), &roots, &genesis, head1)
            .unwrap();
        assert_ne!(head1, head2);
        assert_eq!(journal.peer_auth_policy(), Some(&final_policy));
        assert!(journal.verified_historical_trust_head861(&roots, &genesis, head2));
        assert!(!journal.verified_historical_trust_head861(&roots, &genesis, head1));
        assert!(!journal.verified_historical_trust_head861(&outsider, &genesis, head2));
        assert!(
            journal
                .record_historical_trust_transition861(signed2.clone(), &roots, &genesis, head1)
                .is_err()
        );
        assert!(
            journal
                .record_historical_trust_transition861(signed1.clone(), &roots, &genesis, head2)
                .is_err()
        );
        assert!(
            journal
                .install_peer_auth_policy(
                    policy(10, &old),
                    &TrustRootSet::bootstrap(10, &[old.verifying_key().to_bytes()]).unwrap()
                )
                .is_err()
        );
        journal.test_semantic_snapshot_roundtrip().unwrap();

        let pending = journal.take_pending_single_file_frames();
        assert_eq!(pending.len(), 4); // original policy, genesis, two transitions
        journal.commit_single_file_frames(pending.clone());
        let replayed =
            ReplicationAuthorityJournal::open_single_file("cont861-replay", &[], &pending).unwrap();
        assert!(replayed.verified_historical_trust_head861(&roots, &genesis, head2));
        assert_eq!(replayed.peer_auth_policy(), Some(&final_policy));

        let mut duplicate = pending.clone();
        duplicate.push(pending.last().unwrap().clone());
        assert!(
            ReplicationAuthorityJournal::open_single_file("cont861-duplicate", &[], &duplicate)
                .is_err()
        );
        let mut reordered = pending;
        reordered.swap(2, 3);
        assert!(
            ReplicationAuthorityJournal::open_single_file("cont861-reordered", &[], &reordered)
                .is_err()
        );

        let path = std::env::temp_dir().join(format!(
            "cfmd-cont861-trust-{}-{}",
            std::process::id(),
            TEST_NUMBER.fetch_add(1, Ordering::Relaxed)
        ));
        {
            let mut on_disk = ReplicationAuthorityJournal::open_or_create(&path).unwrap();
            on_disk
                .install_peer_auth_policy(genesis.clone(), &roots)
                .unwrap();
            on_disk
                .record_historical_trust_anchor861(&roots, anchor)
                .unwrap();
            on_disk
                .record_historical_trust_transition861(signed1, &roots, &genesis, genesis_head)
                .unwrap();
            on_disk
                .record_historical_trust_transition861(signed2, &roots, &genesis, head1)
                .unwrap();
        }
        let opened = ReplicationAuthorityJournal::open_or_create(&path).unwrap();
        assert!(opened.verified_historical_trust_head861(&roots, &genesis, head2));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn cont861_canonical_trust_frame_rejects_truncation_trailing_and_signed_tamper() {
        let old = SigningKey::from_bytes(&[71; 32]);
        let new = SigningKey::from_bytes(&[72; 32]);
        let p = policy(12, &old);
        let anchor = HistoricalTrustAnchor861 {
            roots: vec![old.verifying_key().to_bytes()],
            policy: p.clone(),
        };
        let bytes = encode_trust_anchor861(&anchor).unwrap();
        assert_eq!(
            crate::replication::historical_trust_journal::decode_trust_anchor861(&bytes).unwrap(),
            anchor
        );
        assert!(
            crate::replication::historical_trust_journal::decode_trust_anchor861(
                &bytes[..bytes.len() - 1]
            )
            .is_err()
        );
        let mut extra = bytes.clone();
        extra.push(0);
        assert!(
            crate::replication::historical_trust_journal::decode_trust_anchor861(&extra).is_err()
        );
        let t = transition(&p, policy(13, &new), &old, &new);
        let bytes = encode_trust_transition861(&t).unwrap();
        assert_eq!(
            crate::replication::historical_trust_journal::decode_trust_transition861(&bytes)
                .unwrap(),
            t
        );
        assert!(
            crate::replication::historical_trust_journal::decode_trust_transition861(
                &bytes[..bytes.len() - 1]
            )
            .is_err()
        );
        let mut extra = bytes;
        extra.push(0);
        assert!(
            crate::replication::historical_trust_journal::decode_trust_transition861(&extra)
                .is_err()
        );
    }
}
