use std::fs::File;
use std::io::Read;
use std::path::Path;

use kernel_auth::{Sha256Digest, TrustRootSet};
use kernel_change::RevisionEffectId;
use sha2::{Digest, Sha256};

use super::DurableRevisionStore;
use super::causal_ledger::causal_prerequisites_for_replicated_effect;
use super::semantic_deployment::install_intent_semantic_modules;
use crate::domain::DurableRevisionEffectRecord;
use crate::replication::{
    HistoricalTrustAnchor861, HistoricalTrustTransition860, ReplicaId, ReplicatedEffectEnvelope,
    ReplicationAuthenticationReceipt, ReplicationBranchHead, ReplicationBranchId,
    ReplicationCheckpointInstallAck828, ReplicationDecisionLock, ReplicationDecisionVote,
    ReplicationDependencyFrontier830, ReplicationEffectStage, ReplicationEffectVote,
    ReplicationIngestOutcome, ReplicationInstalledSource835, ReplicationJointMembershipCertificate,
    ReplicationLeaderCertificate, ReplicationLeaderVote, ReplicationMembership,
    ReplicationMembershipChange, ReplicationMembershipVote, ReplicationOriginalGenerationIssue833,
    ReplicationPeerAuthPolicy, ReplicationPublishedSourceMaterial830,
    ReplicationQuorumAvailability, ReplicationQuorumCertificate, ReplicationQuorumLoss,
    ReplicationRecoveryCertificate, ReplicationRetentionPins827, ReplicationSourceIssue834,
    ReplicationTermPromise, SignedReplicationPeerEvidence, VerifiedHistoricalSourceIssue860,
    verify_historical_signed_source_issue860,
};
use crate::replication_transport::{
    MAX_ANTI_ENTROPY_LOCKS, ReplicationAntiEntropyChunk, ReplicationAntiEntropyRequest,
    ReplicationAntiEntropySummary, ReplicationFailureDetector, ReplicationTransportIngress,
    ReplicationTransportPayload, SignedReplicationTransportFrame, replication_anti_entropy_summary,
    validate_replication_anti_entropy_chunk,
};
use crate::runtime::DurabilityError;

impl DurableRevisionStore {
    pub(super) fn with_durable_replication_mutation<T>(
        &mut self,
        mutation: impl FnOnce(
            &mut crate::replication::authority::ReplicationAuthorityJournal,
        ) -> Result<T, DurabilityError>,
    ) -> Result<T, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let outcome = mutation(&mut self.replication);
        let frames = self.replication.take_pending_single_file_frames();
        if let Err(error) = self
            .backend
            .persist_replication_frames(&mut self.wal, &frames)
        {
            self.poisoned = true;
            return Err(error);
        }
        if !frames.is_empty() {
            self.replication.commit_single_file_frames(frames);
        }
        outcome
    }

    #[must_use]
    pub fn replication_branch_head(
        &self,
        branch: ReplicationBranchId,
    ) -> Option<ReplicationBranchHead> {
        self.replication.branch_head(branch)
    }

    #[must_use]
    pub fn replication_published_branch_head(
        &self,
        branch: ReplicationBranchId,
    ) -> Option<ReplicationBranchHead> {
        self.replication.published_branch_head(branch)
    }

    #[must_use]
    pub fn current_replication_membership(&self) -> Option<&ReplicationMembership> {
        self.replication.current_membership()
    }

    /// Inspects the original replayed replication journal without modifying it.
    /// A zero count is not a grant of physical erasure: local retention must
    /// still pass the ordinary causal and historical-source certification.
    #[must_use]
    pub fn replication_retention_pins827(&self) -> ReplicationRetentionPins827 {
        self.replication.retention_pins827()
    }

    /// Generation-indexed evidence partition. Unattributed historical readers
    /// remain unresolved and the existing retention cut guard is unchanged.
    #[must_use]
    pub fn replication_dependency_frontier830(&self) -> ReplicationDependencyFrontier830 {
        self.replication.dependency_frontier830()
    }

    /// Original effect-birth accounting. Unknown legacy sources remain unresolved,
    /// and an attributed claim is not evidence of original native issuance.
    #[must_use]
    pub fn replication_source_frontier831(
        &self,
    ) -> crate::replication::ReplicatedSourceFrontier831 {
        self.replication.source_frontier831()
    }

    /// Original-journal causal antichain for a source generation, without a
    /// physical erasure permit. Descendant forks and merges are preserved.
    #[must_use]
    pub fn replication_causal_owner_frontier915(
        &self,
        source: crate::replication::ReplicatedSourceKey831,
    ) -> crate::replication::ReplicationCausalOwnerFrontier915 {
        self.replication.causal_owner_frontier915(source)
    }

    /// Authenticated branch-qualified effect from the original persisted
    /// replication journal. Unknown and legacy bindings remain unresolved.
    #[must_use]
    pub fn replication_authenticated_branch_effect852(
        &self,
        trust: &TrustRootSet,
        source: &ReplicationSourceIssue834,
        effect: RevisionEffectId,
    ) -> Option<crate::AuthenticatedBranchEffect852> {
        self.replication
            .authenticated_branch_effect852(trust, source, effect)
    }

    /// Verify one typed inverse-of marker against two original, separately
    /// authenticated journals and exact Carrier payload/owner evidence. This
    /// returns a non-publishing proof; cross-branch causal applicability and
    /// remote historical-material substitution remain independent obligations.
    #[must_use]
    pub fn replication_authenticated_inverse_of853(
        &self,
        original_trust: &TrustRootSet,
        original_issue: &ReplicationSourceIssue834,
        original_id: RevisionEffectId,
        inverse_store: &DurableRevisionStore,
        inverse_trust: &TrustRootSet,
        inverse_issue: &ReplicationSourceIssue834,
        inverse_id: RevisionEffectId,
    ) -> Option<crate::AuthenticatedBranchInverseOf853> {
        use kernel_semantics::{CarrierInverseRequirement640 as Requirement, CarrierMutation};
        let original = self.replication_authenticated_branch_effect852(
            original_trust,
            original_issue,
            original_id,
        )?;
        let inverse = inverse_store.replication_authenticated_branch_effect852(
            inverse_trust,
            inverse_issue,
            inverse_id,
        )?;
        if original == inverse {
            return None;
        }
        let source_record = self.replicated_effect_record(original_id)?;
        let inverse_record = inverse_store.replicated_effect_record(inverse_id)?;
        let source_carrier = match &source_record.change {
            crate::DurableRevisionChange::RelationData {
                carrier_effect: Some(effect),
                ..
            } => effect,
            _ => return None,
        };
        let inverse_carrier = match &inverse_record.change {
            crate::DurableRevisionChange::RelationData {
                carrier_effect: Some(effect),
                ..
            } => effect,
            _ => return None,
        };
        if source_carrier.source_revision() != original.source_revision
            || source_carrier.target_revision() != original.target_revision
            || inverse_carrier.source_revision() != inverse.source_revision
            || inverse_carrier.target_revision() != inverse.target_revision
        {
            return None;
        }
        let requirements = source_carrier.inverse_requirements640().ok()?;
        inverse_carrier.inverse_requirements640().ok()?;
        if requirements.is_empty() || requirements.len() != inverse_carrier.mutations().len() {
            return None;
        }
        if inverse_record.intent.client_guard_digest()
            != Some(crate::native_branch_inverse_of_guard853(
                &original,
                inverse.source.origin,
                inverse.source.branch,
                inverse.source.membership_epoch,
                inverse.source_revision,
                inverse.target_revision,
                requirements.len(),
            ))
        {
            return None;
        }
        let mut unmatched = inverse_carrier.mutations().to_vec();
        for requirement in &requirements {
            let found = unmatched
                .iter()
                .position(|mutation| match (requirement, mutation) {
                    (Requirement::Retire { current }, CarrierMutation::Delete { source, old }) => {
                        source.revision == inverse.source_revision
                            && source.owner == current.owner()
                            && source.occurrence == current.occurrence()
                            && old.owner() == current.owner()
                            && old.occurrence() == current.occurrence()
                            && old.relation_row() == current.relation_row()
                            && old.semantic_coordinates() == current.semantic_coordinates()
                    }
                    (Requirement::Reinstate { previous }, CarrierMutation::Create { new }) => {
                        new.source_revision() == inverse.target_revision
                            && new.owner() == previous.owner()
                            && new.occurrence() != previous.occurrence()
                            && new.relation_row() == previous.relation_row()
                            && new.semantic_coordinates() == previous.semantic_coordinates()
                    }
                    (
                        Requirement::Replace { current, previous },
                        CarrierMutation::Update { source, old, new },
                    ) => {
                        source.revision == inverse.source_revision
                            && source.owner == current.owner()
                            && source.occurrence == current.occurrence()
                            && old.owner() == current.owner()
                            && old.occurrence() == current.occurrence()
                            && old.relation_row() == current.relation_row()
                            && old.semantic_coordinates() == current.semantic_coordinates()
                            && new.source_revision() == inverse.target_revision
                            && new.owner() == previous.owner()
                            && new.relation_row() == previous.relation_row()
                            && new.semantic_coordinates() == previous.semantic_coordinates()
                    }
                    _ => false,
                });
            unmatched.swap_remove(found?);
        }
        if !unmatched.is_empty() {
            return None;
        }
        let preimages = requirements
            .iter()
            .map(|step| {
                let carrier = match step {
                    Requirement::Retire { current } => current,
                    Requirement::Reinstate { previous } | Requirement::Replace { previous, .. } => {
                        previous
                    }
                };
                Some(crate::AuthenticatedCarrierPreimage853 {
                    owner: carrier.owner(),
                    occurrence: carrier.occurrence(),
                    raw_row: carrier.relation_row()?.clone(),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(crate::AuthenticatedBranchInverseOf853 {
            original,
            inverse,
            original_carrier_steps: requirements.len(),
            preimages,
        })
    }

    /// Constructs a source identity from the current original published material,
    /// not from a caller-supplied revision/generation. This is an issuance
    /// candidate until a native first-issuer and peer post-fsync proof exists.
    pub fn replication_published_source_binding831(
        &self,
    ) -> Result<Option<crate::replication::ReplicatedSourceBinding831>, DurabilityError> {
        let Some(material) = self.replication_published_source_material830()? else {
            return Ok(None);
        };
        Ok(self.replication.current_membership().map(|membership| {
            crate::replication::ReplicatedSourceBinding831 {
                membership_epoch: membership.epoch,
                material,
            }
        }))
    }

    /// Composes an effect's birth-time source claim with *original published*
    /// directory material and the independently verified all-voter signed ACKs.
    /// Still not first-native-issuer, post-fsync or release authorization.
    pub fn replication_verified_source_binding831(
        &self,
        effect: RevisionEffectId,
        trust: &TrustRootSet,
    ) -> Result<bool, DurabilityError> {
        let Some(binding) = self
            .replication
            .effect_envelope(effect)
            .and_then(|envelope| envelope.source_binding)
        else {
            return Ok(false);
        };
        let Some(membership) = self.replication.current_membership() else {
            return Ok(false);
        };
        if membership.epoch != binding.membership_epoch {
            return Ok(false);
        }
        let Some(first_voter) = membership.members.iter().next() else {
            return Ok(false);
        };
        let Some(expected) = self.replication.checkpoint_install_ack828(
            binding.membership_epoch,
            *first_voter,
            binding.material.source_generation,
        ) else {
            return Ok(false);
        };
        if !binding.material.matches_ack(&expected) {
            return Ok(false);
        }
        self.replication_verified_published_source_coverage830(trust, &expected)
    }

    #[must_use]
    pub fn replication_effect_stage(
        &self,
        effect: RevisionEffectId,
    ) -> Option<ReplicationEffectStage> {
        self.replication.effect_stage(effect)
    }

    #[must_use]
    pub fn replicated_effect_envelope1044(
        &self,
        id: RevisionEffectId,
    ) -> Option<&ReplicatedEffectEnvelope> {
        self.replication.effect_envelope1044(id)
    }

    #[must_use]
    pub fn replicated_effect_record(
        &self,
        id: RevisionEffectId,
    ) -> Option<&DurableRevisionEffectRecord> {
        self.replication.effect(id)
    }

    #[must_use]
    pub fn replication_journal_path(&self) -> &Path {
        self.replication.path()
    }

    #[must_use]
    pub fn replication_receiver_external_enrollment976(
        &self,
    ) -> Option<crate::ReceiverExternalEnrollment976> {
        self.replication.enrolled_receiver_external976()
    }

    pub fn verify_receiver_external_enrollment976(
        &self,
        external: &crate::TcpExternalFreshnessAuthority,
        trust: &TrustRootSet,
        cluster: crate::ReplicationClusterId,
    ) -> Result<(), DurabilityError> {
        if self.requires_recovery()
            || self
                .replication
                .peer_auth_policy()
                .is_none_or(|p| p.cluster != cluster)
            || !self
                .replication
                .enrolled_receiver_external976()
                .is_some_and(|v| v.matches(external, trust, cluster))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "unregistered external receiver anchor identity",
            });
        }
        Ok(())
    }

    pub fn durably_pin_receiver_external_enrollment976(
        &mut self,
        external: &crate::TcpExternalFreshnessAuthority,
        anchor_trust: &TrustRootSet,
        cluster: crate::ReplicationClusterId,
    ) -> Result<bool, DurabilityError> {
        if self.requires_recovery() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "receiver enrollment requires recovered durable state",
            });
        }
        let pinned = crate::ReceiverExternalEnrollment976::new(
            cluster,
            external.endpoint976(),
            anchor_trust,
        )?;
        self.with_durable_replication_mutation(|journal| {
            journal.record_external_receiver_enrollment976(pinned)
        })
    }

    pub fn durably_pin_receiver_witness_enrollment980(
        &mut self,
        witnesses: &[crate::IndependentSourceWitness979<'_>],
        cluster: crate::ReplicationClusterId,
    ) -> Result<bool, DurabilityError> {
        if self.requires_recovery() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "recovered receiver required",
            });
        }
        let set = crate::ReceiverWitnessEnrollment980::new(cluster, witnesses)?;
        self.with_durable_replication_mutation(|journal| {
            journal.record_receiver_witness_enrollment980(set)
        })
    }

    pub fn verify_receiver_witness_enrollment980(
        &self,
        witnesses: &[crate::IndependentSourceWitness979<'_>],
        cluster: crate::ReplicationClusterId,
    ) -> Result<(), DurabilityError> {
        if self.requires_recovery()
            || !self
                .replication
                .enrolled_receiver_witnesses980()
                .is_some_and(|set| set.matches(witnesses, cluster))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "receiver's immutable witness identities do not match",
            });
        }
        Ok(())
    }

    pub fn durably_observe_source_witness_intersection980(
        &mut self,
        witnesses: &mut [crate::IndependentSourceWitness979<'_>],
        source_trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original: &SignedReplicationPeerEvidence,
    ) -> Result<crate::SourceWitnessIntersection979, DurabilityError> {
        self.verify_receiver_witness_enrollment980(witnesses, policy.cluster)?;
        self.verify_fenced_foreign_source_issue911(source_trust, policy, original)?;
        crate::verify_source_witness_intersection979(witnesses, source_trust, policy, original)
    }

    /// Persist an independently signed observed source floor in the ORIGINAL receiver
    /// authority. This detects a subsequently rolled-back remote server as long
    /// as the receiver's own original journal was not also rolled back.
    pub fn durably_observe_external_source_floor978(
        &mut self,
        external: &mut crate::TcpExternalFreshnessAuthority,
        anchor_trust: &TrustRootSet,
        source_trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original: &SignedReplicationPeerEvidence,
    ) -> Result<bool, DurabilityError> {
        self.verify_receiver_external_enrollment976(external, anchor_trust, policy.cluster)?;
        self.verify_fenced_foreign_source_issue911(source_trust, policy, original)?;
        let digest = crate::source_external_fence974::verified_independent_source_floor_digest978(
            external,
            anchor_trust,
            source_trust,
            policy,
            original,
        )?;
        let crate::replication::ReplicationPeerEvidence::SourceIssue(source) = original.evidence
        else {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "external observation requires original source issue",
            });
        };
        let observation =
            crate::replication::authority::observed_external_floor978::ObservedExternalFloor978 {
                source,
                signed_record_digest: digest,
                anchor_identity: anchor_trust.identity_digest(),
            };
        self.with_durable_replication_mutation(|journal| {
            journal.record_observed_external_floor978(observation)
        })
    }

    #[must_use]
    pub fn replication_observed_external_source_floor978(
        &self,
        origin: crate::ReplicaId,
        branch: crate::ReplicationBranchId,
    ) -> Option<crate::ReplicationSourceIssue834> {
        self.replication
            .observed_external_floor978(origin, branch)
            .map(|v| v.source)
    }

    pub fn replication_peer_auth_policy(&self) -> Option<&ReplicationPeerAuthPolicy> {
        self.replication.peer_auth_policy()
    }

    #[must_use]
    pub const fn replication_quorum_availability(&self) -> Option<ReplicationQuorumAvailability> {
        self.replication.quorum_availability()
    }

    #[must_use]
    pub fn replication_authentication_receipt(
        &self,
        proof_digest: Sha256Digest,
    ) -> Option<ReplicationAuthenticationReceipt> {
        self.replication.authentication_receipt(proof_digest)
    }

    /// Compact non-authoritative summary used to decide whether peers must
    /// exchange decision-lock frontier chunks before quorum recovery.
    pub fn replication_anti_entropy_summary(
        &self,
    ) -> Result<Option<ReplicationAntiEntropySummary>, DurabilityError> {
        let Some(membership) = self.replication.current_membership() else {
            return Ok(None);
        };
        let locks = self.replication.decision_lock_summaries();
        replication_anti_entropy_summary(
            membership.epoch,
            self.replication.current_consensus_term(),
            &locks,
        )
        .map(Some)
    }

    /// Returns one bounded, ordered lock-frontier chunk. Chunks carry no
    /// authority by themselves; they only drive authenticated reconciliation.
    pub fn replication_anti_entropy_chunk(
        &self,
        request: ReplicationAntiEntropyRequest,
    ) -> Result<ReplicationAntiEntropyChunk, DurabilityError> {
        let current = self
            .replication
            .current_membership()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "replication anti-entropy request has no membership",
            })?;
        if request.membership_epoch != current.epoch {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replication anti-entropy request uses stale membership",
            });
        }
        let requested = usize::try_from(request.max_locks).unwrap_or(usize::MAX);
        let limit = requested.min(MAX_ANTI_ENTROPY_LOCKS);
        if limit == 0 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replication anti-entropy request has zero chunk bound",
            });
        }
        let (locks, complete) = self
            .replication
            .decision_lock_summary_chunk(request.from_position, limit);
        Ok(ReplicationAntiEntropyChunk {
            membership_epoch: current.epoch,
            locks,
            complete,
        })
    }

    /// Activates or rotates authenticated peer evidence for replication.
    /// `TrustRootSet` remains the cryptographic authority owned by `kernel-auth`;
    /// this journal durably binds replica identities to key identities and a
    /// monotone trust epoch.
    pub fn durably_install_replication_peer_auth_policy(
        &mut self,
        policy: ReplicationPeerAuthPolicy,
        trust: &TrustRootSet,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.install_peer_auth_policy(policy, trust)
        })
    }

    /// Record the original authority's trust genesis, authenticated against an
    /// independently obtained `TrustRootSet` (never the journal alone).
    pub fn durably_record_replication_trust_genesis861(
        &mut self,
        independently_pinned_roots: &TrustRootSet,
        anchor: HistoricalTrustAnchor861,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|journal| {
            journal.record_historical_trust_anchor861(independently_pinned_roots, anchor)
        })
    }

    /// Atomically publish a two-sided Ed25519 trust transition and activate
    /// its successor policy in the existing original replication journal.
    pub fn durably_rotate_replication_trust861(
        &mut self,
        transition: HistoricalTrustTransition860,
        independently_pinned_roots: &TrustRootSet,
        independently_pinned_genesis_policy: &ReplicationPeerAuthPolicy,
        independently_pinned_previous_head: Sha256Digest,
    ) -> Result<Sha256Digest, DurabilityError> {
        self.with_durable_replication_mutation(|journal| {
            journal.record_historical_trust_transition861(
                transition,
                independently_pinned_roots,
                independently_pinned_genesis_policy,
                independently_pinned_previous_head,
            )
        })
    }

    /// Independently anchored verification of the original replayed chain;
    /// never a remote fsync, private-key custody or WAL deletion proof.
    #[must_use]
    pub fn replication_verified_pinned_trust_head861(
        &self,
        independently_pinned_roots: &TrustRootSet,
        independently_pinned_genesis_policy: &ReplicationPeerAuthPolicy,
        independently_pinned_head: Sha256Digest,
    ) -> bool {
        self.replication.verified_historical_trust_head861(
            independently_pinned_roots,
            independently_pinned_genesis_policy,
            independently_pinned_head,
        )
    }

    /// Independently re-verifies the origin's original source issue against durable
    /// peer policy and supplied trust roots, including after semantic compaction.
    /// This is not a remote installation or WAL-release certificate.
    #[must_use]
    pub fn replication_verified_installed_source835(
        &self,
        trust: &TrustRootSet,
        expected: &ReplicationInstalledSource835,
    ) -> bool {
        self.replication
            .verified_installed_source835(trust, expected)
    }

    /// Historical original source birth requires an exact, previously authenticated
    /// source issue plus its original native-birth WAL authority frame.
    #[must_use]
    pub fn replication_native_source_birth_issue859(
        &self,
        issue: &ReplicationSourceIssue834,
    ) -> bool {
        !self.poisoned && self.replication.native_source_birth_issue859(issue)
    }

    /// Historical original-journal birth witness, independent of a later trust-epoch rotation.
    /// It authenticates local publisher admission, not the location of a private signing key.
    pub fn replication_native_source_birth_witness859(
        &self,
        expected: &SignedReplicationPeerEvidence,
    ) -> bool {
        self.replication.has_native_source_birth859(expected)
    }

    /// Compose an independently anchored historical signature proof with the
    /// *exact* native-birth frame recovered from this original authority.
    /// Imported signed source evidence never satisfies the second requirement.
    /// This does not establish remote fsync, signer-key custody, or WAL release.
    pub fn replication_verified_historical_native_source_birth860(
        &self,
        anchored_roots: &TrustRootSet,
        anchored_policy: &ReplicationPeerAuthPolicy,
        transitions: &[HistoricalTrustTransition860],
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<Option<VerifiedHistoricalSourceIssue860>, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let verified = verify_historical_signed_source_issue860(
            anchored_roots,
            anchored_policy,
            transitions,
            signed,
        )?;
        if !self.replication.has_native_source_birth859(signed) {
            return Ok(None);
        }
        Ok(Some(verified))
    }

    /// Admit and durably mark one first-party source birth only after reissuing the
    /// complete Plan/Γ/Physical generation from this original durable store.
    /// The signed peer transport entry point cannot create a birth marker.
    pub fn durably_issue_native_source_birth859(
        &mut self,
        issuer: &dyn super::SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        signed: SignedReplicationPeerEvidence,
    ) -> Result<ReplicationAuthenticationReceipt, DurabilityError> {
        let crate::replication::ReplicationPeerEvidence::SourceIssue(issue) = &signed.evidence
        else {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native birth must contain original source issue",
            });
        };
        if self.replication_native_source_issue834(issuer, issue.origin, issue.branch)?
            != Some(*issue)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native birth does not equal current original Plan/Γ/Physical issuer",
            });
        }
        self.with_durable_replication_mutation(|journal| {
            journal.record_native_source_birth859(trust, signed)
        })
    }

    pub fn replication_verified_source_issue834(
        &self,
        trust: &TrustRootSet,
        expected: &ReplicationSourceIssue834,
    ) -> bool {
        self.replication.verified_source_issue834(trust, expected)
    }

    /// Cryptographically verifies all original signed checkpoint-install proofs using
    /// the supplied trust roots, including after cold replay and compaction.
    /// Never authorizes WAL release independently of local source/consumer fencing.
    #[must_use]
    pub fn replication_verified_checkpoint_install_coverage829(
        &self,
        trust: &TrustRootSet,
        expected: &ReplicationCheckpointInstallAck828,
    ) -> bool {
        self.replication
            .verified_checkpoint_install_coverage829(trust, expected)
    }

    /// Returns the commitment that the original publisher created before its
    /// atomic manifest rename. Every admitted Directory manifest has such a root.
    /// The source's original native/remote issuer requires separate verification.
    pub fn replication_original_generation_issue833(
        &self,
    ) -> Result<Option<ReplicationOriginalGenerationIssue833>, DurabilityError> {
        if self.poisoned || self.streaming_checkpoint.is_some() || self.backend.is_volatile() {
            return Ok(None);
        }
        if self.backend.is_single_file() {
            if self.durable_head != self.checkpoint.id() {
                return Ok(None);
            }
            let mut container = self.backend.single_file_source_reader856()?;
            let view = container.generation_view()?;
            if view.generation != self.generation || view.generation == 0 {
                return Ok(None);
            }
            container.audit_current_generation()?;
            let mut root = Sha256::new();
            root.update(b"CFMD-ORIGINAL-SINGLE-FILE-GENERATION-v1\0");
            root.update(view.sequence.to_le_bytes());
            root.update(view.generation.to_le_bytes());
            root.update(view.generation_offset.to_le_bytes());
            root.update(view.generation_len.to_le_bytes());
            root.update(view.generation_digest);
            root.update(view.parent_digest);
            root.update(view.journal_offset.to_le_bytes());
            root.update(view.journal_first_lsn.to_le_bytes());
            return Ok(Some(ReplicationOriginalGenerationIssue833 {
                generation: view.generation,
                checkpoint_revision: self.checkpoint.id(),
                published_head: self.checkpoint.id(),
                immutable_root: Sha256Digest(root.finalize().into()),
            }));
        }
        let directory = self.backend.directory_root()?;
        let manifest = super::manifest::read_current_manifest(directory)?;
        if manifest.generation != self.generation || manifest.base_revision != self.checkpoint.id()
        {
            return Ok(None);
        }
        Ok(Some(ReplicationOriginalGenerationIssue833 {
            generation: manifest.generation,
            checkpoint_revision: manifest.base_revision,
            published_head: manifest.published_head,
            immutable_root: super::manifest::issued_root833(directory, manifest.generation)?,
        }))
    }

    /// Composes the manifest-born local root with the exact pinned native
    /// Plan/Γ/Physical issuer. Neither certificate alone authorizes remote WAL
    /// release; foreign origin and remote fsync have separate trust boundaries.
    pub fn replication_native_generation_issue833(
        &self,
        issuer: &dyn super::SourceIssuedCheckpointLineage457,
    ) -> Result<Option<ReplicationOriginalGenerationIssue833>, DurabilityError> {
        let Some(material) = self.replication_native_published_source_material832(issuer)? else {
            return Ok(None);
        };
        Ok(self
            .replication_original_generation_issue833()?
            .filter(|issue| {
                issue.generation == material.source_generation
                    && issue.checkpoint_revision == material.checkpoint_revision
            }))
    }

    /// Constructs the canonical first-issue message from the *original* native
    /// Plan/Γ publisher. The caller supplies only its authorized logical
    /// origin/branch identity; generation, checkpoint and four commitments
    /// come exclusively from the already durable first-party source.
    /// A separate origin Ed25519 signature is still required before admission.
    pub fn replication_native_source_issue834(
        &self,
        issuer: &dyn super::SourceIssuedCheckpointLineage457,
        origin: ReplicaId,
        branch: ReplicationBranchId,
    ) -> Result<Option<ReplicationSourceIssue834>, DurabilityError> {
        let Some(membership) = self.replication.current_membership() else {
            return Ok(None);
        };
        if origin.raw() == 0 || branch.raw() == 0 || !membership.members.contains(&origin) {
            return Ok(None);
        }
        let Some(native) = self.replication_native_published_source_material832(issuer)? else {
            return Ok(None);
        };
        let Some(root) = self.replication_native_generation_issue833(issuer)? else {
            return Ok(None);
        };
        if root.generation != native.source_generation
            || root.checkpoint_revision != native.checkpoint_revision
        {
            return Ok(None);
        }
        Ok(Some(ReplicationSourceIssue834 {
            origin,
            branch,
            membership_epoch: membership.epoch,
            source_generation: native.source_generation,
            checkpoint_revision: native.checkpoint_revision,
            manifest_root: root.immutable_root,
            semantic_digest: native.semantic_digest,
            physical_digest: native.physical_digest,
            retained_suffix_digest: native.retained_suffix_digest,
        }))
    }

    /// Called on the installer's actual durable native store after it has
    /// published and read-verified the checkpoint and original suffix.
    /// It returns an unsigned installer transition for the installer to sign.
    /// No foreign fsync can be proven by invoking this on the origin's disk.
    pub fn replication_native_installed_source835(
        &self,
        issuer: &dyn super::SourceIssuedCheckpointLineage457,
        trust: &TrustRootSet,
        source: &ReplicationSourceIssue834,
        installer: ReplicaId,
        retention_floor: kernel_types::RevisionId,
    ) -> Result<Option<ReplicationInstalledSource835>, DurabilityError> {
        // The single-file issuer certifies an immutable checkpoint and an
        // empty semantic suffix, not the physical mutable WAL installation.
        // Remote/installer proof remains fail-closed until its own native cut.
        if self.backend.is_single_file() {
            return Ok(None);
        }
        let Some(membership) = self.replication.current_membership() else {
            return Ok(None);
        };
        if installer.raw() == 0
            || !membership.members.contains(&installer)
            || source.membership_epoch != membership.epoch
            || retention_floor.raw() == 0
            || retention_floor > source.checkpoint_revision
            || !self.replication_verified_source_issue834(trust, source)
        {
            return Ok(None);
        }
        let Some(local) =
            self.replication_native_source_issue834(issuer, source.origin, source.branch)?
        else {
            return Ok(None);
        };
        if local != *source {
            return Ok(None);
        }
        Ok(Some(ReplicationInstalledSource835 {
            installer,
            source: *source,
            retention_floor,
        }))
    }

    /// Binds an asserted remote tuple to the *published native directory* root,
    /// original metadata Physical/B1 image and the verified retained-WAL bytes.
    /// Missing native Physical, rowless-only or single-file issuance denies this
    /// stage until an equivalent original source-native reader is implemented.
    /// This is not a retention permit; provenance and rejoin are still required.
    pub fn replication_published_source_material830(
        &self,
    ) -> Result<Option<ReplicationPublishedSourceMaterial830>, DurabilityError> {
        self.replication_published_source_material_inner832(None)
    }

    /// Inspects the exact original published generation using a pinned native
    /// Plan/Γ/Physical issuer. The caller must own that issuer; this method
    /// does not authenticate foreign replicas or permit source retirement.
    pub fn replication_native_published_source_material832(
        &self,
        issuer: &dyn super::SourceIssuedCheckpointLineage457,
    ) -> Result<Option<ReplicationPublishedSourceMaterial830>, DurabilityError> {
        self.replication_published_source_material_inner832(Some(issuer))
    }

    fn replication_published_source_material_inner832(
        &self,
        issuer: Option<&dyn super::SourceIssuedCheckpointLineage457>,
    ) -> Result<Option<ReplicationPublishedSourceMaterial830>, DurabilityError> {
        if self.poisoned || self.streaming_checkpoint.is_some() || self.backend.is_volatile() {
            return Ok(None);
        }
        if self.backend.is_single_file() {
            return self.replication_single_file_published_source_material856(issuer);
        }
        let root = self.backend.directory_root()?;
        let manifest = super::manifest::read_current_manifest(root)?;
        if manifest.generation != self.generation
            || (manifest.published_head != self.durable_head
                && manifest.published_head != manifest.base_revision)
        {
            return Ok(None);
        }
        let (checkpoint, scan) = super::recovery::scan_published_generation_read_only(
            root,
            manifest,
            &self.semantic_registry,
        )?;
        if scan.durable_revision() != self.durable_head
            || scan.tail_status() != &crate::runtime::TailStatus::Clean
            || scan.next_lsn() != self.wal.next_lsn()
        {
            return Ok(None);
        }
        match (&self.checkpoint, issuer) {
            (super::CheckpointAuthority::Full(current), None) if current == &checkpoint => {}
            (super::CheckpointAuthority::Rowless { semantic, .. }, Some(native))
                if semantic.matches_full_checkpoint_semantics832(&checkpoint)
                    && native.source_revision() == checkpoint.id()
                    && native.semantic_context() == checkpoint.semantic_context() =>
            {
                native.certify_lineage457()?;
                for relation in checkpoint.semantic_context().schema.relations() {
                    let rows = checkpoint.state().model.relations.get_shared(&relation.id);
                    let mut expected = rows.into_iter().flat_map(|rows| rows.iter());
                    let mut matches = true;
                    native.visit_occurrences(relation.id, &mut |_, observed| {
                        if expected.next().is_none_or(|row| row.as_slice() != observed) {
                            matches = false;
                        }
                        Ok(())
                    })?;
                    if !matches || expected.next().is_some() {
                        return Ok(None);
                    }
                }
            }
            _ => return Ok(None),
        }
        let metadata = super::metadata_storage::read_published_metadata(root, manifest)?;
        let Some(physical) = metadata.physical_checkpoint.as_ref() else {
            return Ok(None);
        };
        if physical.validate().is_err()
            || self.physical_checkpoint.as_ref() != Some(physical)
            || metadata.causal_checkpoint416 != self.causal_checkpoint416
            || physical.revision != checkpoint.id()
            || physical.schema_revision != checkpoint.semantic_revision().schema
        {
            return Ok(None);
        }
        if let Some(native) = issuer {
            native.certify_physical_image457(physical)?;
            native.certify_artifact_cut458(&self.physical_artifact_specs, &self.artifact_cores)?;
        }
        let mut semantic_hasher = Sha256::new();
        crate::checkpoint::stream_revision(&checkpoint, &mut |bytes| {
            semantic_hasher.update(bytes);
            Ok(())
        })?;
        let semantic_digest = Sha256Digest(semantic_hasher.finalize().into());
        let mut physical_hasher = Sha256::new();
        physical_hasher.update(b"CFMD-PUBLISHED-PHYSICAL-v3\0");
        physical_hasher.update(physical.revision.raw().to_le_bytes());
        physical_hasher.update(physical.schema_revision.raw().to_le_bytes());
        physical_hasher.update((physical.relations.len() as u64).to_le_bytes());
        for relation in &physical.relations {
            relation.update_commitment1048(&mut physical_hasher);
        }
        let physical_digest = Sha256Digest(physical_hasher.finalize().into());
        let mut suffix_hasher = Sha256::new();
        let mut suffix = File::open(super::generation_layout::native_causal_path(
            root,
            manifest.generation,
        ))?;
        let mut buffer = [0_u8; 64 * 1024];
        loop {
            let read = suffix.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            suffix_hasher.update(&buffer[..read]);
        }
        // This publication may contain committed WAL frames after the CPH1
        // manifest: sign only a clean, fully replayable source, never a moving
        // suffix or an uncommitted tail. The mutable suffix is covered by its
        // exact digest in the original signed source issue.
        let (rechecked_checkpoint, rechecked_scan) =
            super::recovery::scan_published_generation_read_only(
                root,
                manifest,
                &self.semantic_registry,
            )?;
        if super::manifest::read_current_manifest(root)? != manifest
            || rechecked_checkpoint != checkpoint
            || rechecked_scan.durable_revision() != scan.durable_revision()
            || rechecked_scan.next_lsn() != scan.next_lsn()
            || rechecked_scan.tail_status() != &crate::runtime::TailStatus::Clean
            || rechecked_scan.committed() != scan.committed()
        {
            return Ok(None);
        }
        Ok(Some(ReplicationPublishedSourceMaterial830 {
            source_generation: manifest.generation,
            checkpoint_revision: checkpoint.id(),
            semantic_digest,
            physical_digest,
            retained_suffix_digest: Sha256Digest(suffix_hasher.finalize().into()),
        }))
    }

    /// Issue only a generation whose checkpoint is also the durable head: its
    /// original semantic WAL suffix is provably empty. Replication-authority
    /// frames appended after issuance do not alter this immutable source root.
    /// The sealed checkpoint is read and checked against a separately pinned
    /// Plan/Γ/Physical issuer. This does not certify a later mutable WAL tail.
    fn replication_single_file_published_source_material856(
        &self,
        issuer: Option<&dyn super::SourceIssuedCheckpointLineage457>,
    ) -> Result<Option<ReplicationPublishedSourceMaterial830>, DurabilityError> {
        let Some(issuer) = issuer else {
            return Ok(None);
        };
        if self.durable_head != self.checkpoint.id()
            || issuer.source_revision() != self.checkpoint.id()
            || issuer.semantic_context() != self.checkpoint.semantic_context()
        {
            return Ok(None);
        }
        let mut container = self.backend.single_file_source_reader856()?;
        let before = container.generation_view()?;
        if before.generation != self.generation || before.generation == 0 {
            return Ok(None);
        }
        issuer.certify_lineage457()?;
        let metadata = container
            .with_section_reader(
                crate::single_file::SingleFileSectionKind::Metadata,
                0,
                |reader, len| {
                    crate::metadata::decode_from_reader(reader, len)
                        .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                },
            )?
            .ok_or(DurabilityError::Corruption {
                offset: 0,
                reason: "single-file first-source original metadata missing",
            })?;
        let checkpoint = container.verify_source_native_checkpoint1074(issuer, Some(&metadata))?;
        if checkpoint.revision != self.checkpoint.id()
            || checkpoint.semantic_context != *self.checkpoint.semantic_context()
        {
            return Ok(None);
        }
        let Some(physical) = metadata.physical_checkpoint.as_ref() else {
            return Ok(None);
        };
        if physical.validate().is_err()
            || self.physical_checkpoint.as_ref() != Some(physical)
            || metadata.causal_checkpoint416 != self.causal_checkpoint416
            || metadata.fork_birth_parent845 != self.fork_birth_parent845
            || physical.revision != checkpoint.revision
            || physical.schema_revision != checkpoint.semantic_context.schema.revision
            || metadata.physical_artifacts != self.physical_artifact_specs
            || metadata.artifact_cores != self.artifact_cores
        {
            return Ok(None);
        }
        issuer.certify_physical_image457(physical)?;
        issuer.certify_artifact_cut458(&self.physical_artifact_specs, &self.artifact_cores)?;
        let semantic_digest = container
            .with_section_reader(
                crate::single_file::SingleFileSectionKind::Checkpoint,
                0,
                |reader, len| {
                    let mut h = Sha256::new();
                    h.update(b"CFMD-SINGLE-FILE-SEALED-CHECKPOINT-v1\0");
                    h.update(len.to_le_bytes());
                    let mut buffer = [0_u8; 64 * 1024];
                    loop {
                        let count = reader.read(&mut buffer)?;
                        if count == 0 {
                            break;
                        }
                        h.update(&buffer[..count]);
                    }
                    Ok(Sha256Digest(h.finalize().into()))
                },
            )?
            .ok_or(DurabilityError::Corruption {
                offset: 0,
                reason: "single-file original checkpoint section missing",
            })?;
        let mut physical_hasher = Sha256::new();
        physical_hasher.update(b"CFMD-PUBLISHED-PHYSICAL-v3\0");
        physical_hasher.update(physical.revision.raw().to_le_bytes());
        physical_hasher.update(physical.schema_revision.raw().to_le_bytes());
        physical_hasher.update((physical.relations.len() as u64).to_le_bytes());
        for relation in &physical.relations {
            relation.update_commitment1048(&mut physical_hasher);
        }
        let mut suffix = Sha256::new();
        suffix.update(b"CFMD-SINGLE-FILE-EMPTY-SEMANTIC-SUFFIX-v1\0");
        suffix.update(before.generation_digest);
        suffix.update(before.journal_first_lsn.to_le_bytes());
        suffix.update(checkpoint.revision.raw().to_le_bytes());
        if container.generation_view()? != before {
            return Ok(None);
        }
        Ok(Some(ReplicationPublishedSourceMaterial830 {
            source_generation: before.generation,
            checkpoint_revision: checkpoint.revision,
            semantic_digest,
            physical_digest: Sha256Digest(physical_hasher.finalize().into()),
            retained_suffix_digest: Sha256Digest(suffix.finalize().into()),
        }))
    }

    /// Remote cryptographic statements AND exact local published material.
    /// An authorized peer's synthetic content hashes cannot pass this gate.
    pub fn replication_verified_published_source_coverage830(
        &self,
        trust: &TrustRootSet,
        expected: &ReplicationCheckpointInstallAck828,
    ) -> Result<bool, DurabilityError> {
        if !self.replication_verified_checkpoint_install_coverage829(trust, expected) {
            return Ok(false);
        }
        Ok(self
            .replication_published_source_material830()?
            .is_some_and(|material| material.matches_ack(expected)))
    }

    #[must_use]
    pub fn replication_checkpoint_install_signed_evidence829(
        &self,
        membership_epoch: u64,
        voter: ReplicaId,
        source_generation: u64,
    ) -> Option<SignedReplicationPeerEvidence> {
        self.replication.checkpoint_install_signed_evidence829(
            membership_epoch,
            voter,
            source_generation,
        )
    }

    /// Read-only signed-ACK coverage. This does not authorize erasure.
    #[must_use]
    pub fn replication_signed_checkpoint_install_coverage828(
        &self,
        expected: &ReplicationCheckpointInstallAck828,
    ) -> bool {
        self.replication
            .has_signed_checkpoint_install_coverage828(expected)
    }

    #[must_use]
    pub fn replication_checkpoint_install_ack828(
        &self,
        membership_epoch: u64,
        voter: ReplicaId,
        source_generation: u64,
    ) -> Option<ReplicationCheckpointInstallAck828> {
        self.replication
            .checkpoint_install_ack828(membership_epoch, voter, source_generation)
    }

    /// Verifies and durably records signed peer evidence. For ordinary vote /
    /// promise evidence this also appends the corresponding semantic journal
    /// frame, so callers cannot accidentally downgrade a verified message into
    /// an unauthenticated assertion.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn durably_record_authenticated_replication_peer_evidence(
        &mut self,
        trust: &TrustRootSet,
        signed: SignedReplicationPeerEvidence,
    ) -> Result<ReplicationAuthenticationReceipt, DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.record_authenticated_peer_evidence(trust, signed)
        })
    }

    /// WAL-replayed high-water of successfully installed signed source transfers.
    #[must_use]
    pub fn replication_transport_committed_sequence913(
        &self,
        epoch: u64,
        sender: ReplicaId,
    ) -> Option<u64> {
        self.replication
            .transport_committed_sequence913(epoch, sender)
    }

    /// Persist a signed session commit in the ORIGINAL replication authority journal.
    /// Must be called after the native installer succeeds, before reporting success.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn durably_commit_replication_transport913(
        &mut self,
        trust: &TrustRootSet,
        signed: &SignedReplicationTransportFrame,
    ) -> Result<(), DurabilityError> {
        let policy = self.replication_transport_policy()?;
        let mut verifier = ReplicationTransportIngress::new();
        verifier.accept(&policy, trust, signed)?;
        self.with_durable_replication_mutation(|replication| {
            replication.commit_transport_session913(&signed.frame, &signed.signature)
        })
    }

    /// Administrator-authorized strict transport cutover into an empty independently
    /// provisioned lane. No high-water-only migration or implicit provisioning.
    pub fn durably_provision_transport_lane1015(
        &mut self,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<(), DurabilityError> {
        let pins = client.pins;
        if receiver.verifying_key().to_bytes() != pins.receiver_key {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "wrong transport receiver key",
            });
        }
        let q = crate::TransportSequenceQuery1014::new(&pins, 1, receiver)?;
        let reply = client.observe(&q)?;
        if reply.highwater != 0
            || reply.committed_head != [0; 32]
            || !reply.quiescent1015()
            || reply.record.is_some()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "strict transport provisioning requires empty independent lane",
            });
        }
        self.with_durable_replication_mutation(|j| j.provision_transport_lane1015(pins, &q, &reply))
    }

    /// Reattach only to the exact provisioned historical source lane. A single
    /// remote-ahead ordinary event permits explicit repair, never export.
    pub fn verify_source_custody_lane1026(
        &self,
        custody: &crate::SourceCustody1011,
        signed: &crate::SignedReplicationPeerEvidence,
        trust: &TrustRootSet,
        policy: &crate::ReplicationPeerAuthPolicy,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<bool, DurabilityError> {
        let deny = |reason| DurabilityError::Protocol { offset: 0, reason };
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let path = self.backend.directory_root()?;
        custody.verify_path(path)?;
        let pins = client.pins;
        let pin = crate::TransportHistoricalSourcePin1025::for_signed_source(
            path, policy, trust, signed,
        )?;
        pin.verify_lane(&pins)?;
        if self.replication_peer_auth_policy() != Some(policy)
            || !self.replication_native_source_birth_witness859(signed)
            || receiver.verifying_key().to_bytes() != pins.receiver_key
            || pins.cluster != policy.cluster.0
            || pins.epoch != policy.trust_epoch
            || policy.peer_keys.get(&ReplicaId::new(pins.sender))
                != Some(&kernel_auth::key_id(&pins.sender_key))
            || self
                .replication
                .transport_lane_pins1015(pins.epoch, ReplicaId::new(pins.sender))
                != Some(pins)
            || self.replication.current_membership().is_none_or(|m| {
                m.epoch != pins.membership_epoch
                    || !m.members.contains(&ReplicaId::new(pins.sender))
            })
        {
            return Err(deny(
                "source custody requires exact native birth and provisioned lane",
            ));
        }
        let checkpoint = self
            .replication
            .transport_checkpoint1015(pins.epoch, ReplicaId::new(pins.sender));
        let (sequence, head) =
            checkpoint.map_or((0, [0; 32]), |r| (r.proposal.sequence(), r.head()));
        let next = sequence
            .checked_add(1)
            .ok_or_else(|| deny("source custody sequence exhausted"))?;
        let query = match checkpoint {
            Some(r) => {
                crate::TransportSequenceQuery1014::from_checkpoint(&pins, next, r, receiver)?
            }
            None => crate::TransportSequenceQuery1014::new(&pins, next, receiver)?,
        };
        let remote = client.observe(&query)?;
        custody.verify_path(path)?;
        if !remote.quiescent1015() {
            return Err(deny("source custody lane has unresolved target"));
        }
        if remote.highwater == sequence && remote.committed_head == head && remote.record.is_none()
        {
            return Ok(true);
        }
        if remote.highwater == next
            && remote.record.as_ref().is_some_and(|r| {
                r.phase == crate::TransportSequencePhase1014::Ordinary
                    && r.proposal.sequence() == next
                    && r.previous_event() == head
                    && r.head() == remote.committed_head
                    && checkpoint.map_or(0, |p| p.index()).checked_add(1) == Some(r.index())
            })
        {
            return Ok(false);
        }
        Err(deny(
            "source custody lane is not exact or one recoverable event ahead",
        ))
    }

    /// Ordinary durable commit on a strict independent lane. A lost remote reply
    /// can be repaired only by the same signed frame at the exact next event.
    /// SourceIssue transfer cannot use this entry point to bypass target custody.
    pub fn durably_commit_replication_transport1015(
        &mut self,
        trust: &TrustRootSet,
        signed: &SignedReplicationTransportFrame,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<(), DurabilityError> {
        self.commit_transport_with_historical1025(trust, signed, client, receiver, None)
    }

    pub(super) fn commit_transport_with_historical1025(
        &mut self,
        trust: &TrustRootSet,
        signed: &SignedReplicationTransportFrame,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
        historical: Option<&crate::historical_ack1025::HistoricalAckProjection1025>,
    ) -> Result<(), DurabilityError> {
        use crate::{
            TransportSequenceAdmission1017, TransportSequencePhase1014, TransportSequenceQuery1014,
        };
        let denied = |reason| DurabilityError::Protocol { offset: 0, reason };
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let pins = client.pins;
        let frame = &signed.frame;
        if crate::historical_ack1025::historical_peer1025(signed).is_ok() != historical.is_some() {
            return Err(denied(
                "historical ACK requires exact native source preflight",
            ));
        }
        if self
            .replication
            .transport_lane_pins1015(frame.trust_epoch, frame.sender)
            != Some(pins)
            || receiver.verifying_key().to_bytes() != pins.receiver_key
            || self.replication.current_membership().is_none_or(|m| {
                m.epoch != pins.membership_epoch || !m.members.contains(&frame.sender)
            })
        {
            return Err(denied(
                "strict transport requires exact provisioned lane and receiver key",
            ));
        }
        if matches!(&frame.payload, ReplicationTransportPayload::PeerEvidence(peer)
            if matches!(&peer.evidence, crate::replication::ReplicationPeerEvidence::SourceIssue(_)))
        {
            return Err(denied("source issue requires independent target custody"));
        }
        let policy = self.replication_transport_policy()?;
        let mut verifier = ReplicationTransportIngress::new();
        verifier.accept(&policy, trust, signed)?;
        let checkpoint = self
            .replication
            .transport_checkpoint1015(frame.trust_epoch, frame.sender)
            .cloned();
        let (sequence, head) = checkpoint
            .as_ref()
            .map_or((0, [0; 32]), |r| (r.proposal.sequence(), r.head()));
        let make_query = || match &checkpoint {
            Some(r) => {
                TransportSequenceQuery1014::from_checkpoint(&pins, frame.sequence, r, receiver)
            }
            None => TransportSequenceQuery1014::new(&pins, frame.sequence, receiver),
        };
        if frame.sequence < sequence {
            return Err(denied("historical ordinary replay"));
        }
        let initial = client.observe(&make_query()?)?;
        if !initial.quiescent1015() {
            return Err(denied("independent transport lane has unresolved target"));
        }
        if frame.sequence == sequence {
            let exact = checkpoint
                .as_ref()
                .ok_or_else(|| denied("zero transport sequence"))?;
            if exact.phase != TransportSequencePhase1014::Ordinary
                || initial.highwater != sequence
                || initial.committed_head != head
                || initial.record.as_ref() != Some(exact)
                || initial.signed_frame1017()? != *signed
                || initial.evidence1019() != historical.map_or(&[][..], |proof| proof.bytes())
                || exact.proposal.frame_digest()
                    != super::owner_resource1011::transport_contract1011(signed)?
            {
                return Err(denied(
                    "ordinary transport retry differs from exact committed frame",
                ));
            }
            return Ok(());
        }
        let proposal = if let Some(proof) = historical {
            self.replication
                .preflight_joint_historical1025(&pins, signed, proof)?;
            TransportSequenceAdmission1017::new_historical_ack1025(
                &pins, head, signed, proof, receiver,
            )?
        } else {
            if matches!(&frame.payload, ReplicationTransportPayload::PeerEvidence(_)) {
                self.replication.preflight_joint_peer1018(&pins, signed)?;
            }
            TransportSequenceAdmission1017::new(&pins, head, signed, None, receiver)?
        };
        let record = if initial.highwater == sequence
            && initial.committed_head == head
            && initial.record.is_none()
        {
            client.propose(&proposal)?
        } else {
            initial
                .record
                .ok_or_else(|| denied("independent lane advanced without exact ordinary record"))?
        };
        if record.phase != TransportSequencePhase1014::Ordinary
            || &record.proposal != proposal.proposal()
            || record.previous_event() != head
            || checkpoint.as_ref().map_or(0, |r| r.index()).checked_add(1) != Some(record.index())
        {
            return Err(denied(
                "independent ordinary record is not exact next commit",
            ));
        }
        let confirmed = client.observe(&make_query()?)?;
        if !confirmed.quiescent1015()
            || confirmed.highwater != frame.sequence
            || confirmed.committed_head != record.head()
            || confirmed.record.as_ref() != Some(&record)
            || confirmed.preimage1017() != proposal.preimage()
            || confirmed.evidence1019() != proposal.evidence1019()
        {
            return Err(denied("independent ordinary commit lacks exact fresh head"));
        }
        if let Some(proof) = historical {
            self.with_durable_replication_mutation(|j| {
                j.commit_joint_historical1025(&pins, &record, signed, proof)
            })
        } else if matches!(&frame.payload, ReplicationTransportPayload::PeerEvidence(_)) {
            self.with_durable_replication_mutation(|j| {
                j.commit_joint_transport1018(&pins, &record, signed)
            })
        } else {
            self.with_durable_replication_mutation(|j| {
                j.commit_anchored_transport1015(&pins, &record)
            })
        }
    }

    /// Explicit repair of one already committed ordinary effect. The independent
    /// lane may have advanced; the local effect must still extend the exact
    /// retained committed prefix. This operation never proposes a remote event,
    /// publishes a target, or authorizes a Release.
    pub fn recover_next_ordinary_transport1016(
        &mut self,
        trust: &TrustRootSet,
        signed: &SignedReplicationTransportFrame,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<(), DurabilityError> {
        self.recover_retained_ordinary1017(
            trust,
            signed.frame.sequence,
            Some(signed),
            client,
            receiver,
            None,
        )
    }

    /// Explicit exact-next recovery from the independently retained canonical
    /// semantic frame. No caller-supplied preimage or new remote mutation is needed.
    /// Peer evidence and its exact transport checkpoint materialize atomically.
    pub fn recover_next_retained_ordinary_transport1017(
        &mut self,
        trust: &TrustRootSet,
        sequence: u64,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<(), DurabilityError> {
        self.recover_retained_ordinary1017(trust, sequence, None, client, receiver, None)
    }

    pub(super) fn recover_retained_ordinary1017(
        &mut self,
        trust: &TrustRootSet,
        requested: u64,
        expected: Option<&SignedReplicationTransportFrame>,
        client: &crate::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
        historical: Option<&crate::historical_ack1025::HistoricalAckProjection1025>,
    ) -> Result<(), DurabilityError> {
        use crate::{TransportSequencePhase1014, TransportSequenceQuery1014};
        let denied = |reason| DurabilityError::Protocol { offset: 0, reason };
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let pins = client.pins;
        let sender = ReplicaId::new(pins.sender);
        if self.replication.transport_lane_pins1015(pins.epoch, sender) != Some(pins)
            || receiver.verifying_key().to_bytes() != pins.receiver_key
            || self
                .replication
                .current_membership()
                .is_none_or(|m| m.epoch != pins.membership_epoch || !m.members.contains(&sender))
        {
            return Err(denied(
                "ordinary prefix repair requires exact provisioned lane and receiver key",
            ));
        }
        let checkpoint = self
            .replication
            .transport_checkpoint1015(pins.epoch, sender)
            .cloned();
        let (sequence, head, index) = checkpoint.as_ref().map_or((0, [0; 32], 0), |r| {
            (r.proposal.sequence(), r.head(), r.index())
        });
        if requested <= sequence {
            return Err(denied("ordinary prefix repair is not forward"));
        }
        let q = match &checkpoint {
            Some(r) => TransportSequenceQuery1014::from_checkpoint(&pins, requested, r, receiver)?,
            None => TransportSequenceQuery1014::new(&pins, requested, receiver)?,
        };
        let reply = client.observe(&q)?;
        let signed = reply.signed_frame1017()?;
        if crate::historical_ack1025::historical_peer1025(&signed).is_ok() != historical.is_some()
            || reply.evidence1019() != historical.map_or(&[][..], |proof| proof.bytes())
        {
            return Err(denied(
                "ordinary repair requires exact historical native source projection",
            ));
        }
        if expected.is_some_and(|v| v != &signed) {
            return Err(denied(
                "ordinary prefix repair retained signed frame differs",
            ));
        }
        let record = reply
            .record
            .ok_or_else(|| denied("ordinary prefix repair lacks committed record"))?;
        if record.phase != TransportSequencePhase1014::Ordinary
            || record.proposal.sequence() != requested
            || signed.frame.sequence != requested
            || record.proposal.previous() != head
            || record.previous_event() != head
            || index.checked_add(1) != Some(record.index())
            || record.proposal.frame_digest()
                != super::owner_resource1011::transport_contract1011(&signed)?
        {
            return Err(denied(
                "ordinary prefix repair would skip or substitute an effect",
            ));
        }
        let policy = self.replication_transport_policy()?;
        let mut verifier = ReplicationTransportIngress::new();
        verifier.accept(&policy, trust, &signed)?;
        if let Some(proof) = historical {
            self.replication
                .preflight_joint_historical1025(&pins, &signed, proof)?;
            self.with_durable_replication_mutation(|j| {
                j.commit_joint_historical1025(&pins, &record, &signed, proof)
            })
        } else if matches!(
            &signed.frame.payload,
            ReplicationTransportPayload::PeerEvidence(_)
        ) {
            self.with_durable_replication_mutation(|j| {
                j.commit_joint_transport1018(&pins, &record, &signed)
            })
        } else {
            self.with_durable_replication_mutation(|j| {
                j.commit_anchored_transport1015(&pins, &record)
            })
        }
    }

    /// Commit exact locally observed native publication and transport high-water
    /// in one durable journal frame. Only the native wire path calls this method.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub(super) fn durably_commit_transport_slot1012(
        &mut self,
        trust: &TrustRootSet,
        signed: &SignedReplicationTransportFrame,
        binding: &crate::wsfr_generation999::ExecutionBinding1011,
        target: [u8; 32],
        installed: [u8; 32],
        result: [u8; 32],
    ) -> Result<(), DurabilityError> {
        let policy = self.replication_transport_policy()?;
        let mut verifier = ReplicationTransportIngress::new();
        verifier.accept(&policy, trust, signed)?;
        if !matches!(&signed.frame.payload, ReplicationTransportPayload::PeerEvidence(peer)
            if matches!(&peer.evidence, crate::replication::ReplicationPeerEvidence::SourceIssue(issue)
                if issue.origin == signed.frame.sender))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transport slot requires signed source issue",
            });
        }
        let receipt = crate::replication::authority::TransportSlotReceipt1012 {
            epoch: signed.frame.trust_epoch,
            sender: signed.frame.sender,
            sequence: signed.frame.sequence,
            signature_digest: kernel_auth::sha256(&signed.signature),
            execution: binding.digest1012(),
            frame_digest: super::owner_resource1011::transport_contract1011(signed)?,
            target,
            installed,
            result,
        };
        self.with_durable_replication_mutation(|replication| {
            replication.commit_transport_slot1012(receipt)
        })
    }

    /// Authenticates one semantic transport frame against the durable peer policy and
    /// routes authority-bearing peer evidence into the replication journal.
    /// Advisory heartbeat/anti-entropy payloads never create durable authority.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn durably_accept_replication_transport_frame(
        &mut self,
        ingress: &mut ReplicationTransportIngress,
        trust: &TrustRootSet,
        signed: SignedReplicationTransportFrame,
    ) -> Result<Option<ReplicationAuthenticationReceipt>, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let policy = self.replication_transport_policy()?;
        let mut staged = ingress.clone();
        staged.accept(&policy, trust, &signed)?;
        let outcome = self.apply_accepted_replication_transport_frame(trust, signed)?;
        *ingress = staged;
        Ok(outcome)
    }

    /// Decodes the stateful physical wire lowering, authenticates the reconstructed
    /// semantic frame, and only then allows authority-bearing evidence to reach the
    /// durable replication journal.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn durably_accept_replication_transport_bytes(
        &mut self,
        ingress: &mut ReplicationTransportIngress,
        trust: &TrustRootSet,
        bytes: &[u8],
    ) -> Result<Option<ReplicationAuthenticationReceipt>, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let policy = self.replication_transport_policy()?;
        let mut staged = ingress.clone();
        let signed = staged.accept_wire(&policy, trust, bytes)?;
        let outcome = self.apply_accepted_replication_transport_frame(trust, signed)?;
        *ingress = staged;
        Ok(outcome)
    }

    fn replication_transport_policy(&self) -> Result<ReplicationPeerAuthPolicy, DurabilityError> {
        self.replication
            .peer_auth_policy()
            .cloned()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "replication transport has no durable peer auth policy",
            })
    }

    #[cfg(any(test, feature = "legacy-testkit"))]
    fn apply_accepted_replication_transport_frame(
        &mut self,
        trust: &TrustRootSet,
        signed: SignedReplicationTransportFrame,
    ) -> Result<Option<ReplicationAuthenticationReceipt>, DurabilityError> {
        if self.replication.strict_transport1015()
            && matches!(
                &signed.frame.payload,
                ReplicationTransportPayload::PeerEvidence(_)
            )
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "strict transport peer ingress requires atomic independent effect commit",
            });
        }
        let current_epoch = {
            let current =
                self.replication
                    .current_membership()
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "replication transport has no durable membership",
                    })?;
            if !current.members.contains(&signed.frame.sender) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "replication transport sender is not in current membership",
                });
            }
            current.epoch
        };
        match signed.frame.payload {
            ReplicationTransportPayload::PeerEvidence(peer) => self
                .with_durable_replication_mutation(|replication| {
                    replication.record_authenticated_peer_evidence(trust, peer)
                })
                .map(Some),
            ReplicationTransportPayload::AntiEntropySummary(summary) => {
                if summary.membership_epoch != current_epoch {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "replication anti-entropy summary uses stale membership",
                    });
                }
                Ok(None)
            }
            ReplicationTransportPayload::AntiEntropyRequest(request) => {
                if request.membership_epoch != current_epoch {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "replication anti-entropy request uses stale membership",
                    });
                }
                Ok(None)
            }
            ReplicationTransportPayload::AntiEntropyChunk(chunk) => {
                if chunk.membership_epoch != current_epoch {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "replication anti-entropy chunk uses stale membership",
                    });
                }
                validate_replication_anti_entropy_chunk(&chunk)?;
                Ok(None)
            }
            ReplicationTransportPayload::Heartbeat(heartbeat) => {
                if heartbeat.membership_epoch != current_epoch {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "replication heartbeat uses stale membership",
                    });
                }
                Ok(None)
            }
        }
    }

    /// Converts a local failure-detector observation into the existing durable
    /// quorum-loss safety fence. False suspicions may reduce liveness but cannot
    /// create authority; recovery still requires a separate authenticated quorum.
    pub fn durably_fence_replication_if_quorum_unreachable(
        &mut self,
        detector: &ReplicationFailureDetector,
        observed_term: u64,
    ) -> Result<bool, DurabilityError> {
        let membership =
            self.replication
                .current_membership()
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "replication failure detector has no durable membership",
                })?;
        let Some(loss) = detector.quorum_loss_observation(membership, observed_term) else {
            return Ok(false);
        };
        self.with_durable_replication_mutation(|replication| replication.mark_quorum_lost(loss))?;
        Ok(true)
    }

    /// Durably fences new consensus authority after local quorum-loss
    /// detection. Already-published state remains readable, while local effect
    /// durability may continue without becoming quorum/publication authority.
    pub fn durably_mark_replication_quorum_lost(
        &mut self,
        loss: ReplicationQuorumLoss,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| replication.mark_quorum_lost(loss))
    }

    /// Completes recovery only after an authenticated membership quorum reports
    /// a lock frontier reconciled with the local durable journal and the
    /// recovery term advances every known safety floor.
    pub fn durably_recover_replication_quorum(
        &mut self,
        certificate: &ReplicationRecoveryCertificate,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.recover_quorum(certificate)
        })
    }

    /// Durably ingests one already-ordered remote REIC effect without changing
    /// the single published revision head. Branch arrival is therefore never a
    /// second publication authority. The exact effect ontology is shared with
    /// local commits; only its lifecycle journal is separate from the linear
    /// transaction WAL.
    pub fn durably_ingest_replicated_effect(
        &mut self,
        envelope: ReplicatedEffectEnvelope,
    ) -> Result<ReplicationIngestOutcome, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if let Some(outcome) = self.replication.existing_ingest_outcome(&envelope)? {
            return Ok(outcome);
        }
        if self.revision_effects.contains_key(&envelope.effect.id) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replicated effect identity collides with local causal authority",
            });
        }
        if self
            .revision_effect_frontiers
            .contains_key(&envelope.effect.target_revision)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replicated target revision already belongs to local causal authority",
            });
        }
        if !envelope.effect.intent.is_exact() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replicated effect does not carry exact executable intent",
            });
        }
        let expected = causal_prerequisites_for_replicated_effect(
            &self.revision_effect_frontiers,
            &self.replication,
            &envelope.effect,
        )?;
        if expected != envelope.effect.prerequisites {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replicated effect prerequisites do not equal the authoritative causal cut",
            });
        }
        let mut provisional_registry = self.semantic_registry.clone();
        install_intent_semantic_modules(&mut provisional_registry, &envelope.effect.intent)?;
        let outcome =
            self.with_durable_replication_mutation(|replication| replication.ingest(envelope))?;
        self.semantic_registry = provisional_registry;
        Ok(outcome)
    }

    pub fn durably_retire_replication_branch(
        &mut self,
        branch: ReplicationBranchId,
        expected_head: RevisionEffectId,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.retire_branch(branch, expected_head)
        })
    }

    /// Durably installs a replication membership epoch. The first epoch is an
    /// explicit bootstrap; every later epoch must carry the previous epoch's
    /// configured quorum. Peer authentication is a caller/transport obligation,
    /// while this store enforces durable membership/threshold semantics.
    pub fn durably_install_replication_membership(
        &mut self,
        change: ReplicationMembershipChange,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| replication.install_membership(change))
    }

    /// Persists one already-authenticated peer vote for a replicated decision
    /// slot. The journal enforces vote-once for that membership epoch/position.
    pub fn durably_record_replicated_effect_vote(
        &mut self,
        vote: ReplicationEffectVote,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| replication.record_effect_vote(vote))
    }

    /// Persists one already-authenticated vote for the successor membership.
    /// One voter cannot durably support conflicting successors of one epoch.
    pub fn durably_record_replication_membership_vote(
        &mut self,
        vote: ReplicationMembershipVote,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.record_membership_vote(vote)
        })
    }

    #[must_use]
    pub fn replication_promised_term(
        &self,
        membership_epoch: u64,
        voter: ReplicaId,
    ) -> Option<u64> {
        self.replication.promised_term(membership_epoch, voter)
    }

    #[must_use]
    pub fn replication_leader_certificate(
        &self,
        membership_epoch: u64,
        term: u64,
    ) -> Option<&ReplicationLeaderCertificate> {
        self.replication.leader_certificate(membership_epoch, term)
    }

    #[must_use]
    pub fn replication_decision_lock(&self, position: u64) -> Option<&ReplicationDecisionLock> {
        self.replication.decision_lock(position)
    }

    pub fn durably_record_replication_term_promise(
        &mut self,
        promise: ReplicationTermPromise,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.record_term_promise(promise)
        })
    }

    pub fn durably_record_replication_leader_vote(
        &mut self,
        vote: ReplicationLeaderVote,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| replication.record_leader_vote(vote))
    }

    pub fn durably_certify_replication_leader(
        &mut self,
        certificate: ReplicationLeaderCertificate,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.certify_leader(certificate)
        })
    }

    pub fn durably_certify_replication_joint_membership(
        &mut self,
        certificate: ReplicationJointMembershipCertificate,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.certify_joint_membership(certificate)
        })
    }

    pub fn durably_record_replication_decision_vote(
        &mut self,
        vote: ReplicationDecisionVote,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| replication.record_decision_vote(vote))
    }

    pub fn durably_lock_replication_decision(
        &mut self,
        lock: ReplicationDecisionLock,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| replication.lock_decision(lock))
    }

    /// Advances one replicated effect from `LocalDurable` to `QuorumDurable`.
    pub fn durably_certify_replicated_effect_quorum(
        &mut self,
        certificate: ReplicationQuorumCertificate,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| {
            replication.certify_quorum(certificate)
        })
    }

    /// Marks one quorum-durable effect reader-publishable in branch order.
    /// This does not mutate the store's single linear `durable_head`.
    pub fn durably_publish_replicated_effect(
        &mut self,
        effect: RevisionEffectId,
    ) -> Result<(), DurabilityError> {
        self.with_durable_replication_mutation(|replication| replication.publish(effect))
    }
}
