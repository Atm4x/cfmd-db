struct HistoricalFinitePinI0005 {
    semantic: kernel_types::SemanticRevision,
    requirements: Vec<kernel_semantics::CarrierInverseRequirement640>,
    intervening: Vec<Arc<DurableRevisionEffectRecord>, cfmd_allocator::HistoryScratchAllocation>,
}

fn pin_historical_finite_i0005(
    store: kernel_durability::CausalHistoryRead1237<'_>,
    original_effect_id: u128,
    original_target: RevisionId,
    current_head: RevisionId,
    original_count: usize,
) -> Option<HistoricalFinitePinI0005> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0005_finite_history_pin");
    let original =
        store.revision_effect_record(kernel_change::RevisionEffectId(original_effect_id))?;
    if original.target_revision != original_target || original.validate_identity().is_err() {
        return None;
    }
    let (semantic, carrier) = match &original.change {
        kernel_durability::DurableRevisionChange::RelationData {
            semantic_revision, carrier_effect: Some(effect), ..
        } => (*semantic_revision, effect),
        kernel_durability::DurableRevisionChange::MixedRevision {
            semantic_revision, carrier_effect: Some(effect), model_delta, model_complement, ..
        } if durable_model_delta_is_empty(model_delta)
            && model_complement.as_deref().is_none_or(durable_model_delta_is_empty) =>
        {
            (*semantic_revision, effect)
        }
        _ => return None,
    };
    if carrier.source_revision() != original.source_revision
        || carrier.target_revision() != original_target
    {
        return None;
    }
    let requirements = carrier.inverse_requirements640().ok()?;
    if requirements.is_empty() || requirements.len() != original_count {
        return None;
    }
    let intervening = store.revision_transition_records_back_to_in1053(
        original_target, current_head, cfmd_allocator::HistoryScratchAllocation,
    ).ok()??;
    Some(HistoricalFinitePinI0005 { semantic, requirements, intervening })
}

fn certify_historical_finite_i0005(pin: HistoricalFinitePinI0005) -> Option<Vec<kernel_semantics::CarrierInverseRequirement640>> {
    DurableRevisionEffectRecord::certify_historical_finite1217(pin.semantic, pin.requirements, pin.intervening.iter().rev().map(AsRef::as_ref))
}

fn historical_finite_inverse_requirements669(
    store: &DurableRevisionStore,
    original_effect_id: u128,
    original_target: RevisionId,
    current_head: RevisionId,
    original_count: usize,
) -> Option<Vec<kernel_semantics::CarrierInverseRequirement640>> {
    certify_historical_finite_i0005(pin_historical_finite_i0005(
        store.causal_history_read1237(), original_effect_id, original_target, current_head, original_count,
    )?)
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Execute a historically independent non-HEAD relation inverse on an
    /// installed signed receiver. Source and receiver must independently
    /// derive identical exact occurrence/preimage obligations from their
    /// original immutable history. WAL PREPARE rechecks installed provenance
    /// and current membership atomically with the original publisher lock.
    /// Never transfers ownership or grants WAL-retirement permission.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_verified_received_historical_inverse921(
        &self,
        original: &Self,
        trust: &kernel_auth::TrustRootSet,
        source: &kernel_durability::ReplicationSourceIssue834,
        installed: &kernel_durability::ReplicationInstalledSource835,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let reject = || PhysicalExecutionError::StalePreparedTransition;
        if original_target == source.checkpoint_revision {
            return self.commit_verified_received_head_inverse920(
                original, trust, source, installed, transaction_id,
                original_effect_id, original_target, original_count,
            );
        }
        if std::ptr::eq(self, original)
            || installed.source != *source || installed.installer == source.origin
            || original_target > source.checkpoint_revision || original_count == 0
            || source.checkpoint_revision.raw().checked_add(1).is_none()
        {
            return Err(reject().into());
        }
        let qualified = original.replication_original_source_owner_closure917(trust, source)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
            .ok_or_else(reject)?;
        if qualified.qualified_identity917
            .is_none_or(|identity| identity.source_issue != *source)
        {
            return Err(reject().into());
        }
        let inverse_target = RevisionId::new(source.checkpoint_revision.raw() + 1);
        let guard = kernel_durability::native_historical_inverse_of_guard851(
            original_effect_id, original_target, source.checkpoint_revision, original_count,
        );
        {
            let receiver = self.durability.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if receiver.requires_recovery()
                || !receiver.replication_verified_installed_source835(trust, installed)
                || receiver.replication_native_source_birth_issue859(source)
            {
                return Err(reject().into());
            }
            if let Some(committed) = receiver.transaction_intent(transaction_id) {
                let certified = committed.target_revision() == inverse_target
                    && certified_finite_inverse_retry669(
                        &receiver, transaction_id, original_effect_id, original_target,
                        original_count, source.checkpoint_revision, inverse_target,
                    )
                    && receiver.revision_effect_frontier(inverse_target)
                        .filter(|frontier| frontier.len() == 1)
                        .and_then(|frontier| frontier.iter().next())
                        .and_then(|id| receiver.revision_effect_record(*id))
                        .is_some_and(|record| record.intent.client_guard_digest() == Some(guard));
                return if certified {
                    Ok(DurableRuntimeCommitOutcome::AlreadyCommitted {
                        target_revision: inverse_target,
                    })
                } else {
                    Err(DurableRuntimeCommitError::TransactionIdConflict {
                        transaction_id,
                        committed_target: committed.target_revision(),
                        requested_target: inverse_target,
                    })
                };
            }
        }
        if self.replication_native_installed_source835(
            trust, source, installed.installer, installed.retention_floor,
        ).map_err(DurableRuntimeCommitError::PrepareDurability)? != Some(*installed)
        {
            return Err(reject().into());
        }
        let original_head = original.snapshot()?;
        let receiver_head = self.snapshot()?;
        if original_head.revision_id() != source.checkpoint_revision
            || receiver_head.revision_id() != source.checkpoint_revision
        {
            return Err(reject().into());
        }
        let expected = {
            let store = original.durability.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if store.requires_recovery() || store.durable_head() != source.checkpoint_revision {
                return Err(reject().into());
            }
            historical_finite_inverse_requirements669(
                &store, original_effect_id, original_target,
                source.checkpoint_revision, original_count,
            ).ok_or_else(reject)?
        };
        {
            let store = self.durability.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if store.requires_recovery() || store.durable_head() != source.checkpoint_revision
                || historical_finite_inverse_requirements669(
                    &store, original_effect_id, original_target,
                    source.checkpoint_revision, original_count,
                ) != Some(expected.clone())
            {
                return Err(reject().into());
            }
        }
        let edits = source_finite_inverse_edits669(&expected)?;
        let issued = self.issue_source_issued_finite_effect657(
            source.checkpoint_revision, inverse_target, &edits,
        )?;
        self.commit_source_issued_finite_with_received_fence921(
            transaction_id, &issued, trust, *installed, Some(guard),
        )
    }

    pub fn commit_source_historical_finite_inverse669(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_historical_finite_with_branch_guard854(
            transaction_id, original_effect_id, original_target, original_count, None, None, None,
        )
    }

    /// Reuses the original signed parent issuer, immutable causal record and the
    /// child's own fork/membership ledger for both publication and later audit.
    /// This is local parent-to-child authority, not a signed inverse-child issuer.
    #[allow(clippy::too_many_arguments)]
    fn authenticate_parent_inverse_source855(
        &self,
        parent: &Self,
        parent_trust: &kernel_auth::TrustRootSet,
        parent_issue: &kernel_durability::ReplicationSourceIssue834,
        inverse_origin: kernel_durability::ReplicaId,
        inverse_branch: kernel_durability::ReplicationBranchId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
        require_mixed: bool,
    ) -> Result<(kernel_durability::AuthenticatedBranchEffect852, u64), DurableRuntimeCommitError> {
        let reject = || PhysicalExecutionError::StalePreparedTransition;
        if std::ptr::eq(self, parent)
            || inverse_origin.raw() == 0 || inverse_branch.raw() == 0
            || parent_issue.origin.raw() == 0 || parent_issue.branch.raw() == 0
        {
            return Err(reject().into());
        }
        // A signed generation is not, by itself, an arbitrary remote WAL
        // inclusion proof. Require the actual original first-party issuer.
        if parent.replication_native_source_issue834(
            parent_issue.origin, parent_issue.branch,
        ).map_err(DurableRuntimeCommitError::PrepareDurability)? != Some(*parent_issue) {
            return Err(reject().into());
        }
        let original = {
            let parent_store = parent.durability.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if parent_store.requires_recovery()
                || !parent_store.replication_verified_source_issue834(parent_trust, parent_issue)
            {
                return Err(reject().into());
            }
            let record = parent_store.revision_effect_record(
                kernel_change::RevisionEffectId(original_effect_id),
            ).ok_or_else(reject)?;
            if record.validate_identity().is_err() || record.target_revision != original_target
                || record.target_revision > parent_issue.checkpoint_revision
            {
                return Err(reject().into());
            }
            let effect = match &record.change {
                kernel_durability::DurableRevisionChange::RelationData {
                    carrier_effect: Some(effect), ..
                } if !require_mixed => effect,
                kernel_durability::DurableRevisionChange::MixedRevision {
                    carrier_effect: Some(effect), model_delta,
                    model_complement: Some(complement), ..
                } if require_mixed && !model_delta.is_empty() && !complement.is_empty() => effect,
                _ => return Err(reject().into()),
            };
            if effect.source_revision() != record.source_revision
                || effect.target_revision() != record.target_revision
                || effect.inverse_requirements640().ok()
                    .is_none_or(|requirements| requirements.len() != original_count)
            {
                return Err(reject().into());
            }
            let child_store = self.durability.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let fork = child_store.published_fork_parent845().ok_or_else(reject)?;
            if !fork.verify_origin(parent_trust)
                || fork.source() != Some(*parent_issue)
                || fork.fork_revision != parent_issue.checkpoint_revision
                || fork.causal_coverage_root > record.source_revision
                || child_store.revision_effect_record(record.id) != Some(record)
            {
                return Err(reject().into());
            }
            let membership = child_store.current_replication_membership()
                .ok_or_else(reject)?;
            let policy = child_store.replication_peer_auth_policy().ok_or_else(reject)?;
            if membership.epoch == 0 || !membership.members.contains(&inverse_origin)
                || policy.trust_epoch == 0 || !policy.peer_keys.contains_key(&inverse_origin)
            {
                return Err(reject().into());
            }
            (
                kernel_durability::AuthenticatedBranchEffect852 {
                    source: kernel_durability::ReplicatedSourceKey831 {
                        origin: parent_issue.origin, branch: parent_issue.branch,
                        membership_epoch: parent_issue.membership_epoch,
                        source_generation: parent_issue.source_generation,
                    },
                    manifest_root: parent_issue.manifest_root,
                    effect: record.id,
                    source_revision: record.source_revision,
                    target_revision: record.target_revision,
                },
                membership.epoch,
            )
        };
        Ok(original)
    }

    /// Publish a first-party native parent-to-fork inverse under G853.
    /// The child branch label remains a locally authenticated intention, not
    /// an independently signed child-generation or portable sibling authority.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_source_historical_finite_parent_inverse854(
        &self,
        transaction_id: ClientTransactionId,
        parent: &Self,
        parent_trust: &kernel_auth::TrustRootSet,
        parent_issue: &kernel_durability::ReplicationSourceIssue834,
        inverse_origin: kernel_durability::ReplicaId,
        inverse_branch: kernel_durability::ReplicationBranchId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let (original, epoch) = self.authenticate_parent_inverse_source855(
            parent, parent_trust, parent_issue, inverse_origin, inverse_branch,
            original_effect_id, original_target, original_count, false,
        )?;
        self.commit_source_historical_finite_with_branch_guard854(
            transaction_id, original_effect_id, original_target, original_count,
            Some((original, inverse_origin, inverse_branch, epoch)), None, None,
        )
    }

    /// Read-only after-publication local audit. Reissues the original parent's
    /// signed generation and checks the child's *original* durable causal
    /// records, exact inverse Carrier, preimage and G853 transaction guard.
    /// Verifies neither a separately signed child source nor remote WAL cut.
    #[allow(clippy::too_many_arguments)]
    pub fn verify_source_historical_finite_parent_inverse855(
        &self,
        transaction_id: ClientTransactionId,
        parent: &Self,
        parent_trust: &kernel_auth::TrustRootSet,
        parent_issue: &kernel_durability::ReplicationSourceIssue834,
        inverse_origin: kernel_durability::ReplicaId,
        inverse_branch: kernel_durability::ReplicationBranchId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<bool, DurableRuntimeCommitError> {
        let (original, epoch) = self.authenticate_parent_inverse_source855(
            parent, parent_trust, parent_issue, inverse_origin, inverse_branch,
            original_effect_id, original_target, original_count, false,
        )?;
        let pinned = self.cell.snapshot()?;
        let store = self.durability.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        if store.requires_recovery() || store.durable_head() != pinned.revision_id() {
            return Ok(false);
        }
        let Some(committed) = store.transaction_intent(transaction_id) else {
            return Ok(false);
        };
        let target = committed.target_revision();
        let Some(inverse) = store.revision_effect_frontier(target)
            .filter(|frontier| frontier.len() == 1)
            .and_then(|frontier| frontier.iter().next())
            .and_then(|id| store.revision_effect_record(*id)) else {
            return Ok(false);
        };
        let source = inverse.source_revision;
        let expected = kernel_durability::native_branch_inverse_of_guard853(
            &original, inverse_origin, inverse_branch, epoch, source, target, original_count,
        );
        Ok(inverse.intent.client_guard_digest() == Some(expected)
            && source.raw().checked_add(1) == Some(target.raw())
            && historical_finite_inverse_requirements669(
                &store, original_effect_id, original_target, source, original_count,
            ).is_some()
            && certified_finite_inverse_retry669(
                &store, transaction_id, original_effect_id, original_target,
                original_count, source, target,
            ))
    }

    /// Publish the finite parent-to-child inverse with a versioned guard that
    /// commits to both independently signed original source generations.
    /// Child's signed generation MUST be the exact pre-inverse checkpoint.
    /// This does not authenticate a remote copy of the later mutable WAL.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_source_historical_finite_dual_signed_inverse857(
        &self,
        transaction_id: ClientTransactionId,
        parent: &Self,
        parent_trust: &kernel_auth::TrustRootSet,
        parent_issue: &kernel_durability::ReplicationSourceIssue834,
        child_trust: &kernel_auth::TrustRootSet,
        child_issue: &kernel_durability::ReplicationSourceIssue834,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let (original, epoch) = self.authenticate_parent_inverse_source855(
            parent, parent_trust, parent_issue, child_issue.origin, child_issue.branch,
            original_effect_id, original_target, original_count, false,
        )?;
        if !self.authenticate_child_preinverse_source857(
            child_trust, child_issue, epoch, Some(transaction_id),
        )? {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        self.commit_source_historical_finite_with_branch_guard854(
            transaction_id, original_effect_id, original_target, original_count,
            Some((original, child_issue.origin, child_issue.branch, epoch)), Some(*child_issue),
            Some(child_trust),
        )
    }

    /// Verify both original signed journals, child checkpoint identity, and
    /// the exact G857 inverse WAL intent/Carrier after commit or cold replay.
    #[allow(clippy::too_many_arguments)]
    pub fn verify_source_historical_finite_dual_signed_inverse857(
        &self,
        transaction_id: ClientTransactionId,
        parent: &Self,
        parent_trust: &kernel_auth::TrustRootSet,
        parent_issue: &kernel_durability::ReplicationSourceIssue834,
        child_trust: &kernel_auth::TrustRootSet,
        child_issue: &kernel_durability::ReplicationSourceIssue834,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<bool, DurableRuntimeCommitError> {
        let (original, epoch) = self.authenticate_parent_inverse_source855(
            parent, parent_trust, parent_issue, child_issue.origin, child_issue.branch,
            original_effect_id, original_target, original_count, false,
        )?;
        if !self.authenticate_child_preinverse_source857(
            child_trust, child_issue, epoch, Some(transaction_id),
        )? {
            return Ok(false);
        }
        let pinned = self.cell.snapshot()?;
        let store = self.durability.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        if store.requires_recovery() || store.durable_head() != pinned.revision_id() {
            return Ok(false);
        }
        let Some(committed) = store.transaction_intent(transaction_id) else {
            return Ok(false);
        };
        let target = committed.target_revision();
        let Some(inverse) = store.revision_effect_frontier(target)
            .filter(|frontier| frontier.len() == 1)
            .and_then(|frontier| frontier.iter().next())
            .and_then(|id| store.revision_effect_record(*id)) else {
            return Ok(false);
        };
        let source = inverse.source_revision;
        let expected = kernel_durability::native_dual_signed_branch_inverse_guard857(
            &original, child_issue, source, target, original_count,
        );
        Ok(source == child_issue.checkpoint_revision
            && source.raw().checked_add(1) == Some(target.raw())
            && inverse.intent.client_guard_digest() == Some(expected)
            && historical_finite_inverse_requirements669(
                &store, original_effect_id, original_target, source, original_count,
            ).is_some()
            && certified_finite_inverse_retry669(
                &store, transaction_id, original_effect_id, original_target,
                original_count, source, target,
            ))
    }

    /// Verify a second, independently journal-admitted native checkpoint after
    /// an exact G857 inverse. The current source issuer must reproduce the
    /// post-inverse generation itself; a peer-provided signature alone cannot
    /// establish its physical lineage. This is only a local sealing witness,
    /// not foreign WAL inclusion, remote fsync or permission to cut retention.
    #[allow(clippy::too_many_arguments)]
    pub fn verify_source_historical_finite_postinverse_seal858(
        &self,
        transaction_id: ClientTransactionId,
        parent: &Self,
        parent_trust: &kernel_auth::TrustRootSet,
        parent_issue: &kernel_durability::ReplicationSourceIssue834,
        child_trust: &kernel_auth::TrustRootSet,
        child_issue: &kernel_durability::ReplicationSourceIssue834,
        post_issue: &kernel_durability::ReplicationSourceIssue834,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<bool, DurableRuntimeCommitError> {
        if post_issue.origin != child_issue.origin
            || post_issue.branch != child_issue.branch
            || post_issue.membership_epoch != child_issue.membership_epoch
            || post_issue.source_generation <= child_issue.source_generation
            || post_issue.checkpoint_revision <= child_issue.checkpoint_revision
        {
            return Ok(false);
        }
        if !self.verify_source_historical_finite_dual_signed_inverse857(
            transaction_id, parent, parent_trust, parent_issue, child_trust,
            child_issue, original_effect_id, original_target, original_count,
        )? {
            return Ok(false);
        }
        // Original source reissuance and the exact durable causal record are
        // observed under one store/births/Physical authority. A checkpoint
        // rotation at the same semantic revision cannot interleave here.
        let sealed = self.with_native_published_issuer833(|store, issuer| {
            if store.replication_native_source_issue834(
                issuer, post_issue.origin, post_issue.branch,
            )? != Some(*post_issue) {
                return Ok(Some(false));
            }
            let Some(transaction) = store.transaction_intent(transaction_id) else {
                return Ok(Some(false));
            };
            Ok(Some(!store.requires_recovery()
                && store.durable_head() == post_issue.checkpoint_revision
                && transaction.target_revision() > child_issue.checkpoint_revision
                && transaction.target_revision() <= post_issue.checkpoint_revision
                && store.replication_verified_source_issue834(child_trust, child_issue)
                && store.replication_verified_source_issue834(child_trust, post_issue)
                && store.revision_effect_frontier(transaction.target_revision())
                    .is_some_and(|frontier| frontier.iter().any(|id| {
                        store.revision_effect_record(*id).is_some_and(|effect| {
                            effect.transaction_id == transaction_id
                                && effect.source_revision == child_issue.checkpoint_revision
                                && effect.target_revision == transaction.target_revision()
                                && effect.validate_identity().is_ok()
                        })
                    }))))
        }).map_err(DurableRuntimeCommitError::PrepareDurability)?;
        Ok(sealed == Some(true))
    }

    /// Strengthens the G857 + postinverse C' audit with three historical
    /// first-party birth facts from the two original replication journals.
    /// This does not reinterpret old G857 records or authorize remote deletion.
    #[allow(clippy::too_many_arguments)]
    pub fn verify_source_historical_finite_postinverse_birth859(
        &self,
        transaction_id: ClientTransactionId,
        parent: &Self,
        parent_trust: &kernel_auth::TrustRootSet,
        parent_issue: &kernel_durability::ReplicationSourceIssue834,
        child_trust: &kernel_auth::TrustRootSet,
        child_issue: &kernel_durability::ReplicationSourceIssue834,
        post_issue: &kernel_durability::ReplicationSourceIssue834,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<bool, DurableRuntimeCommitError> {
        if !self.verify_source_historical_finite_postinverse_seal858(
            transaction_id, parent, parent_trust, parent_issue, child_trust,
            child_issue, post_issue, original_effect_id, original_target, original_count,
        )? {
            return Ok(false);
        }
        let parent_born = {
            let store = parent.durability.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            !store.requires_recovery() && store.replication_native_source_birth_issue859(parent_issue)
        };
        if !parent_born {
            return Ok(false);
        }
        let child = self.durability.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        Ok(!child.requires_recovery()
            && child.replication_native_source_birth_issue859(child_issue)
            && child.replication_native_source_birth_issue859(post_issue))
    }

    /// Require the signed child checkpoint to be original and local for the
    /// first publication; after the commit, recover only from immutable signed
    /// journal evidence plus the exact original transaction source revision.
    fn authenticate_child_preinverse_source857(
        &self,
        trust: &kernel_auth::TrustRootSet,
        issue: &kernel_durability::ReplicationSourceIssue834,
        epoch: u64,
        transaction: Option<ClientTransactionId>,
    ) -> Result<bool, DurableRuntimeCommitError> {
        if issue.origin.raw() == 0 || issue.branch.raw() == 0
            || issue.membership_epoch != epoch || issue.source_generation == 0
        {
            return Ok(false);
        }
        let committed = {
            let store = self.durability.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if store.requires_recovery()
                || !store.replication_verified_source_issue834(trust, issue)
                || store.published_fork_parent845().is_none()
            {
                return Ok(false);
            }
            transaction.and_then(|tx| store.transaction_intent(tx)).map(|intent| intent.target_revision())
        };
        if committed.is_some() {
            // A prior committed G857 is checked separately by its exact
            // original WAL transaction and guard, never by current reissue.
            return Ok(true);
        }
        let pinned = self.cell.snapshot()?;
        if pinned.revision_id() != issue.checkpoint_revision {
            return Ok(false);
        }
        Ok(self.replication_native_source_issue834(issue.origin, issue.branch)
            .map_err(DurableRuntimeCommitError::PrepareDurability)? == Some(*issue))
    }

    fn commit_source_historical_finite_with_branch_guard854(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
        branch_guard: Option<(
            kernel_durability::AuthenticatedBranchEffect852,
            kernel_durability::ReplicaId,
            kernel_durability::ReplicationBranchId,
            u64,
        )>,
        signed_child: Option<kernel_durability::ReplicationSourceIssue834>,
        child_trust: Option<&kernel_auth::TrustRootSet>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let expected_guard = |source: RevisionId| {
            branch_guard.as_ref().map_or_else(
                || kernel_durability::native_historical_inverse_of_guard851(
                    original_effect_id, original_target, source, original_count,
                ),
                |(original, origin, branch, epoch)| {
                    let target = RevisionId::new(source.raw() + 1);
                    if let Some(child) = signed_child.as_ref() {
                        kernel_durability::native_dual_signed_branch_inverse_guard857(
                            original, child, source, target, original_count,
                        )
                    } else {
                        kernel_durability::native_branch_inverse_of_guard853(
                            original, *origin, *branch, *epoch, source, target, original_count,
                        )
                    }
                },
            )
        };
        {
            let store = self.durability.lock_mode1098(branch_guard.is_none() && signed_child.is_none()).map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if let Some((issue, trust)) = signed_child.zip(child_trust)
                && !Self::source_fence_matches858(
                    &store, trust, &issue, issue.checkpoint_revision,
                )
            {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            if let Some(committed) = store.transaction_intent(transaction_id) {
                let target = committed.target_revision();
                let source = store
                    .revision_effect_frontier(target)
                    .filter(|frontier| frontier.len() == 1)
                    .and_then(|frontier| frontier.iter().next())
                    .and_then(|id| store.revision_effect_record(*id))
                    .map(|record| record.source_revision);
                let certified = source.is_some_and(|source| {
                    signed_child.is_none_or(|child| child.checkpoint_revision == source)
                        && historical_finite_inverse_requirements669(
                        &store,
                        original_effect_id,
                        original_target,
                        source,
                        original_count,
                    )
                    .is_some()
                        && certified_finite_inverse_retry669(
                            &store,
                            transaction_id,
                            original_effect_id,
                            original_target,
                            original_count,
                            source,
                            target,
                        )
                        && store.revision_effect_frontier(target)
                            .filter(|frontier| frontier.len() == 1)
                            .and_then(|frontier| frontier.iter().next())
                            .and_then(|id| store.revision_effect_record(*id))
                            .is_some_and(|record| {
                                let actual = record.intent.client_guard_digest();
                                if branch_guard.is_some() {
                                    actual == Some(expected_guard(source))
                                } else {
                                    actual.is_none() || actual == Some(expected_guard(source))
                                }
                            })
                });
                return if certified {
                    Ok(DurableRuntimeCommitOutcome::AlreadyCommitted {
                        target_revision: target,
                    })
                } else {
                    Err(DurableRuntimeCommitError::TransactionIdConflict {
                        transaction_id,
                        committed_target: target,
                        requested_target: target,
                    })
                };
            }
        }
        let pinned = self.cell.snapshot()?;
        let source = pinned.revision_id();
        if signed_child.is_some_and(|child| child.checkpoint_revision != source) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let target = source
            .raw()
            .checked_add(1)
            .map(RevisionId::new)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let history_pin = {
            let store = self.durability.lock_mode1098(branch_guard.is_none() && signed_child.is_none()).map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if store.requires_recovery() || store.durable_head() != source {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            pin_historical_finite_i0005(
                store.causal_history_read1237(),
                original_effect_id,
                original_target,
                source,
                original_count,
            ).ok_or(PhysicalExecutionError::StalePreparedTransition)?
        };
        let requirements = certify_historical_finite_i0005(history_pin)
            .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
        let edits = source_finite_inverse_edits669(&requirements)?;
        let effect = self.issue_source_issued_finite_effect657(source, target, &edits)?;
        self.commit_source_issued_finite_with_source_fence858(
            transaction_id, &effect, Some(expected_guard(source)),
            signed_child.zip(child_trust).map(|(issue, trust)| (trust, issue)), None,
        )
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Resolve a retained effect directly from the source journal. No caller-held
    /// HEAD ticket or full Revision is required. Undo and redo are both inverses
    /// of an explicit committed effect, with the same native publication law.
    pub fn commit_retained_inverse1041(
        &self,
        transaction_id: ClientTransactionId,
        effect_id: u128,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let (target, count, model, migration_cut) = {
            let mut store = self.durability.lock_supported1098().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let reject = || PhysicalExecutionError::InvalidRevisionTransition;
            let record = store.revision_effect_record(kernel_change::RevisionEffectId(effect_id))
                .ok_or_else(reject)?;
            let target = record.target_revision;
            if store.requires_recovery() || target <= store.causal_coverage_root()
                || record.validate_identity().is_err()
                || store.revision_effect_frontier(target).is_none_or(|frontier|
                    frontier.len() != 1 || !frontier.contains(&record.id))
            {
                return Err(reject().into());
            }
            let (carrier, model) = match &record.change {
                kernel_durability::DurableRevisionChange::RelationData {
                    carrier_effect: Some(carrier), ..
                } => (Some(carrier), false),
                kernel_durability::DurableRevisionChange::MixedRevision {
                    carrier_effect, model_delta, model_complement, relation_mutations, ..
                } if (carrier_effect.is_some() || relation_mutations.is_empty())
                    && (model_delta.is_empty() && model_complement.as_deref().is_none_or(DurableModelDelta::is_empty)
                        || !model_delta.is_empty() && model_complement.as_deref().is_some_and(|delta| !delta.is_empty()))
                    => (carrier_effect.as_ref(), !model_delta.is_empty()),
                _ => return Err(reject().into()),
            };
            let count = if let Some(carrier) = carrier {
                if carrier.source_revision() != record.source_revision || carrier.target_revision() != target {
                    return Err(reject().into());
                }
                carrier.inverse_requirements640().map_err(|_| reject())?.len()
            } else { 0 };
            if count == 0 && !model { return Err(reject().into()); }
            let inverse_source = if let Some(intent) = store.transaction_intent(transaction_id) {
                store.revision_effect_frontier(intent.target_revision())
                    .filter(|frontier| frontier.len() == 1)
                    .and_then(|frontier| frontier.iter().next())
                    .and_then(|id| store.revision_effect_record(*id))
                    .map(|record| record.source_revision)
                    .unwrap_or(store.durable_head())
            } else { store.durable_head() };
            let migration_cut = (model && count != 0 && target.raw().checked_add(1) == Some(inverse_source.raw()))
                .then(|| store.revision_effect_frontier(inverse_source))
                .flatten().filter(|frontier| frontier.len() == 1)
                .and_then(|frontier| frontier.iter().next())
                .and_then(|id| store.revision_effect_record(*id))
                .filter(|record| record.source_revision == target && matches!(&record.change,
                    kernel_durability::DurableRevisionChange::SchemaMigration))
                .map(|record| record.target_revision);
            if store.transaction_intent(transaction_id).is_none() {
                let guard = if let Some(cut) = migration_cut {
                    let migration = store.revision_effect_frontier(cut)
                        .and_then(|frontier| frontier.iter().next())
                        .and_then(|id| store.revision_effect_record(*id)).ok_or_else(reject)?;
                    let next = cut.raw().checked_add(1).map(RevisionId::new).ok_or_else(reject)?;
                    kernel_durability::native_epoch_mixed_inverse_guard865(
                        transaction_id, record, migration, cut, next, count,
                    ).ok_or_else(reject)?
                } else if model {
                    kernel_durability::native_historical_mixed_inverse_guard676(effect_id, target, inverse_source)
                } else {
                    kernel_durability::native_historical_inverse_of_guard851(
                        effect_id, target, inverse_source, count)
                };
                store.retire_matching_recovered_inverse1041(transaction_id, inverse_source, guard)
                    .map_err(DurableRuntimeCommitError::PrepareDurability)?;
            }
            (target, count, model, migration_cut)
        };
        if let Some(cut) = migration_cut {
            self.commit_source_mixed_epoch_inverse865(transaction_id, effect_id, target, cut, count)
        } else if model {
            self.commit_source_historical_mixed_inverse676(transaction_id, effect_id, target, count)
        } else {
            self.commit_source_historical_finite_inverse669(transaction_id, effect_id, target, count)
        }
    }
}
