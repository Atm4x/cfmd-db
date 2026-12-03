fn certified_finite_inverse_retry669(
    store: &DurableRevisionStore,
    transaction: ClientTransactionId,
    original_id: u128,
    original_target: RevisionId,
    original_count: usize,
    inverse_source: RevisionId,
    inverse_target: RevisionId,
) -> bool {
    let Some(committed) = store.transaction_intent(transaction) else {
        return false;
    };
    if committed.target_revision() != inverse_target {
        return false;
    }
    let Some(original) = store.revision_effect_record(kernel_change::RevisionEffectId(original_id))
    else {
        return false;
    };
    if original.target_revision != original_target || original.validate_identity().is_err() {
        return false;
    }
    let original_carrier = match &original.change {
        kernel_durability::DurableRevisionChange::RelationData {
            carrier_effect: Some(effect),
            ..
        } => effect,
        kernel_durability::DurableRevisionChange::MixedRevision {
            carrier_effect: Some(effect),
            model_delta,
            model_complement,
            ..
        } if durable_model_delta_is_empty(model_delta)
            && model_complement
                .as_deref()
                .is_none_or(durable_model_delta_is_empty) =>
        {
            effect
        }
        _ => return false,
    };
    let Ok(requirements) = original_carrier.inverse_requirements640() else {
        return false;
    };
    if requirements.is_empty() || requirements.len() != original_count {
        return false;
    }
    let Some(frontier) = store.revision_effect_frontier(inverse_target) else {
        return false;
    };
    if frontier.len() != 1 {
        return false;
    }
    let Some(inverse) = frontier
        .iter()
        .next()
        .and_then(|id| store.revision_effect_record(*id))
    else {
        return false;
    };
    if inverse.transaction_id != transaction
        || inverse.source_revision != inverse_source
        || inverse.target_revision != inverse_target
        || inverse.validate_identity().is_err()
    {
        return false;
    }
    let reverse_carrier = match &inverse.change {
        kernel_durability::DurableRevisionChange::RelationData {
            carrier_effect: Some(effect),
            ..
        } => effect,
        _ => return false,
    };
    if reverse_carrier.source_revision() != inverse_source
        || reverse_carrier.target_revision() != inverse_target
        || reverse_carrier.mutations().len() != requirements.len()
    {
        return false;
    }
    DurableRevisionEffectRecord::matches_historical_finite1217(&requirements, reverse_carrier, inverse_source, inverse_target)
}

fn source_finite_inverse_edits669(
    requirements: &[kernel_semantics::CarrierInverseRequirement640],
) -> Result<Vec<crate::SourceIssuedFiniteRelationEdit657>, DurableRuntimeCommitError> {
    use kernel_semantics::CarrierInverseRequirement640 as Requirement;
    let mut grouped = BTreeMap::<SemanticId, crate::SourceIssuedFiniteRelationEdit657>::new();
    for step in requirements {
        let owner = match step {
            Requirement::Retire { current } => current.owner(),
            Requirement::Reinstate { previous } => previous.owner(),
            Requirement::Replace { current, previous } => {
                if current.owner() != previous.owner()
                    || current.occurrence() != previous.occurrence()
                {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
                current.owner()
            }
        };
        let kernel_model::CarrierOwner::Relation(relation) = owner else {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        };
        let entry =
            grouped
                .entry(relation)
                .or_insert_with(|| crate::SourceIssuedFiniteRelationEdit657 {
                    relation,
                    removed: Vec::new(),
                    updated: Vec::new(),
                    created: Vec::new(),
                });
        match step {
            Requirement::Retire { current } => entry.removed.push((
                current.occurrence(),
                current
                    .relation_row()
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
                    .clone(),
            )),
            Requirement::Reinstate { previous } => entry.created.push(
                previous
                    .relation_row()
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
                    .clone(),
            ),
            Requirement::Replace { current, previous } => entry.updated.push((
                current.occurrence(),
                current
                    .relation_row()
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
                    .clone(),
                previous
                    .relation_row()
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
                    .clone(),
            )),
        }
    }
    let edits = grouped.into_values().collect::<Vec<_>>();
    Ok(edits)
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Reverse any relation-only finite HEAD edge using the existing canonical
    /// B1/Γ issuer and WAL publisher. No model or historical rebase authority.
    pub fn commit_source_head_finite_inverse668(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_head_finite_inverse_with_received_fence921(
            transaction_id, original_effect_id, original_target, original_count, None,
        )
    }

    fn commit_source_head_finite_inverse_with_received_fence921(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
        received_fence: Option<(
            &kernel_auth::TrustRootSet,
            kernel_durability::ReplicationInstalledSource835,
        )>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let target = original_target
            .raw()
            .checked_add(1)
            .map(RevisionId::new)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        {
            let store = self.durability.lock_mode1098(received_fence.is_none()).map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if let Some(committed) = store.transaction_intent(transaction_id) {
                return if certified_finite_inverse_retry669(
                    &store,
                    transaction_id,
                    original_effect_id,
                    original_target,
                    original_count,
                    original_target,
                    target,
                ) {
                    Ok(DurableRuntimeCommitOutcome::AlreadyCommitted {
                        target_revision: committed.target_revision(),
                    })
                } else {
                    Err(DurableRuntimeCommitError::TransactionIdConflict {
                        transaction_id,
                        committed_target: committed.target_revision(),
                        requested_target: target,
                    })
                };
            }
        }
        let pinned = self.cell.snapshot()?;
        let head = self
            .source_head_inverse_requirements640(&pinned)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if head.effect_id != original_effect_id
            || head.target_revision != original_target
            || head.requirements.len() != original_count
            || head.requirements.is_empty()
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let edits = source_finite_inverse_edits669(&head.requirements)?;
        let effect = self.issue_source_issued_finite_effect657(original_target, target, &edits)?;
        if let Some((trust, installed)) = received_fence {
            self.commit_source_issued_finite_with_received_fence921(
                transaction_id, &effect, trust, installed, None,
            )
        } else {
            self.commit_source_issued_finite655(transaction_id, &effect)
        }
    }

    /// Continue an independently signed imported HEAD using the original
    /// P09/Γ inverse issuer and the sole durability WAL publisher. This
    /// authorizes a local inverse, never source WAL retirement or rejoin.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_verified_received_head_inverse920(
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
        if std::ptr::eq(self, original) || installed.source != *source
            || installed.installer == source.origin
            || original_target != source.checkpoint_revision
            || original_count == 0
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let qualified = original.replication_original_source_owner_closure917(trust, source)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
            .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
        if qualified.qualified_identity917
            .is_none_or(|identity| identity.source_issue != *source)
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let already_committed = {
            let receiver = self.durability.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if !receiver.replication_verified_installed_source835(trust, installed)
                || receiver.replication_native_source_birth_issue859(source)
            {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            let committed = receiver.transaction_intent(transaction_id).is_some();
            committed
        };
        // The receiver's canonical full decoder is intentionally unavailable
        // under an active Rowless writer lock. Reissue the same immutable
        // installation using its pinned native B1/Γ/Physical authority.
        if !already_committed && self.replication_native_installed_source835(
            trust, source, installed.installer, installed.retention_floor,
        ).map_err(DurableRuntimeCommitError::PrepareDurability)? != Some(*installed)
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let original_pin = original.snapshot()?;
        let original_head = original.source_head_inverse_requirements640(&original_pin)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
            .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
        if original_head.effect_id != original_effect_id
            || original_head.target_revision != original_target
            || original_head.requirements.len() != original_count
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        if !already_committed {
            let receiver_pin = self.snapshot()?;
            if receiver_pin.revision_id() != original_target {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            let receiver_head = self.source_head_inverse_requirements640(&receiver_pin)
                .map_err(DurableRuntimeCommitError::PrepareDurability)?
                .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
            if receiver_head != original_head {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
        }
        self.commit_source_head_finite_inverse_with_received_fence921(
            transaction_id, original_effect_id, original_target, original_count,
            Some((trust, *installed)),
        )
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    fn commit_source_head_relation_inverse643(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
        mode: SourceHeadInverseMode643,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        use kernel_semantics::CarrierInverseRequirement640;
        let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0006_specialized_inverse");
        let target = original_target.raw().checked_add(1)
            .map(RevisionId::new)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        {
            let store = self.durability.lock_supported1098().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if let Some(committed) = store.transaction_intent(transaction_id) {
                return if certified_head_inverse_retry643(
                    &store, transaction_id, original_effect_id, original_target,
                    original_count, target, mode,
                ) {
                    Ok(DurableRuntimeCommitOutcome::AlreadyCommitted {
                        target_revision: committed.target_revision(),
                    })
                } else {
                    Err(DurableRuntimeCommitError::TransactionIdConflict {
                        transaction_id, committed_target: committed.target_revision(), requested_target: target,
                    })
                };
            }
        }
        let pinned = self.cell.snapshot()?;
        let head = self.source_head_inverse_requirements640(&pinned)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if head.effect_id != original_effect_id || head.target_revision != original_target
            || head.requirements.len() != original_count
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        if head.requirements.is_empty() || head.requirements.iter().any(|step| {
            !matches!((mode, step),
                (SourceHeadInverseMode643::Retire | SourceHeadInverseMode643::Mixed,
                    CarrierInverseRequirement640::Retire { .. })
                | (SourceHeadInverseMode643::Reinstate | SourceHeadInverseMode643::Mixed,
                    CarrierInverseRequirement640::Reinstate { .. })
            )
        }) || (mode == SourceHeadInverseMode643::Mixed
            && (!head.requirements.iter().any(|step| matches!(step, CarrierInverseRequirement640::Retire { .. }))
                || !head.requirements.iter().any(|step| matches!(step, CarrierInverseRequirement640::Reinstate { .. }))))
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let edits = source_finite_inverse_edits669(&head.requirements)?;
        let effect = self.issue_source_issued_finite_effect657(original_target, target, &edits)?;
        let mut max_retired_slot = BTreeMap::<kernel_model::CarrierOwner, usize>::new();
        let mut expected_births = BTreeMap::<kernel_model::CarrierOwner, usize>::new();
        for step in &head.requirements {
            if let CarrierInverseRequirement640::Reinstate { previous } = step {
                let owner = previous.owner();
                max_retired_slot.entry(owner).and_modify(|slot| {
                    *slot = (*slot).max(previous.occurrence().slot);
                }).or_insert(previous.occurrence().slot);
                *expected_births.entry(owner).or_default() += 1;
            }
        }
        for mutation in effect.mutations() {
            if let kernel_semantics::CarrierMutation::Create { new } = mutation {
                let owner = new.owner();
                if !max_retired_slot.get(&owner).is_some_and(|old| new.occurrence().slot > *old) {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
                let count = expected_births.get_mut(&owner)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                *count = count.checked_sub(1).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            }
        }
        if expected_births.values().any(|count| *count != 0) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_source_issued_finite655(transaction_id, &effect)
    }
}
