fn certified_mixed_head_source672(
    store: kernel_durability::CausalHistoryRead1237<'_>,
    original_effect_id: u128,
    original_target: RevisionId,
) -> Option<(kernel_types::SemanticRevision, Vec<kernel_semantics::CarrierInverseRequirement640>, DurableModelDelta, DurableModelDelta, kernel_durability::ClientIntentGuardDigest)> {
    let frontier = store.revision_effect_frontier(original_target)?;
    if frontier.len() != 1 || frontier.iter().next()?.0 != original_effect_id { return None; }
    let original = store.revision_effect_record(kernel_change::RevisionEffectId(original_effect_id))?;
    if original.target_revision != original_target || original.validate_identity().is_err()
        || original.source_revision.raw().checked_add(1) != Some(original_target.raw()) { return None; }
    let (semantic, carrier, forward, reverse) = match &original.change {
        kernel_durability::DurableRevisionChange::MixedRevision {
            semantic_revision, relation_mutations: _, carrier_effect: Some(carrier),
            model_delta, model_complement: Some(reverse),
        } if !carrier.is_empty() && !model_delta.is_empty() && !reverse.is_empty() =>
            (*semantic_revision, carrier, model_delta.clone(), (**reverse).clone()),
        _ => return None,
    };
    if carrier.source_revision() != original.source_revision
        || carrier.target_revision() != original_target { return None; }
    let requirements = carrier.inverse_requirements640().ok()?;
    if requirements.is_empty() || source_finite_inverse_edits669(&requirements).is_err() { return None; }
    let mut identity = b"cfmd.source-head-mixed-inverse.672\0".to_vec();
    identity.extend_from_slice(&original_effect_id.to_le_bytes());
    identity.extend_from_slice(&original.source_revision.raw().to_le_bytes());
    identity.extend_from_slice(&original_target.raw().to_le_bytes());
    let guard = kernel_durability::ClientIntentGuardDigest::canonical(&identity);
    Some((semantic, requirements, forward, reverse, guard))
}

fn certified_mixed_inverse_retry672(
    store: &DurableRevisionStore,
    tx: ClientTransactionId,
    original_effect_id: u128,
    original_target: RevisionId,
    count: usize,
    target: RevisionId,
) -> bool {
    use kernel_semantics::{CarrierInverseRequirement640 as Requirement, CarrierMutation};
    let Some((semantic, requirements, forward, reverse, guard)) =
        certified_mixed_head_source672(store.causal_history_read1237(), original_effect_id, original_target) else { return false; };
    if requirements.len() != count { return false; }
    let Some(committed) = store.transaction_intent(tx) else { return false; };
    if committed.target_revision() != target || !matches!(committed.borrowed_client_intent(),
        kernel_durability::DurableClientIntentView::MixedRevision {
            semantic_revision, delta, guard: actual, ..
        } if semantic_revision == semantic && delta == &reverse && actual == Some(guard)
    ) { return false; }
    let Some(frontier) = store.revision_effect_frontier(target) else { return false; };
    if frontier.len() != 1 { return false; }
    let Some(record) = frontier.iter().next().and_then(|id| store.revision_effect_record(*id)) else { return false; };
    if record.transaction_id != tx || record.source_revision != original_target
        || record.target_revision != target || record.validate_identity().is_err() { return false; }
    let kernel_durability::DurableRevisionChange::MixedRevision {
        carrier_effect: Some(carrier), model_delta, model_complement: Some(complement), ..
    } = &record.change else { return false; };
    if model_delta != &reverse || complement.as_ref() != &forward
        || carrier.source_revision() != original_target || carrier.target_revision() != target
        || carrier.mutations().len() != requirements.len() { return false; }
    let mut seen = vec![false; requirements.len()];
    for mutation in carrier.mutations() {
        let Some((index, _)) = requirements.iter().enumerate().find(|(index, step)| {
            if seen[*index] { return false; }
            match (step, mutation) {
                (Requirement::Retire { current }, CarrierMutation::Delete { source, old }) =>
                    source.owner == current.owner() && source.occurrence == current.occurrence()
                    && old.owner() == current.owner() && old.occurrence() == current.occurrence()
                    && old.relation_row() == current.relation_row(),
                (Requirement::Reinstate { previous }, CarrierMutation::Create { new }) =>
                    new.owner() == previous.owner() && new.relation_row() == previous.relation_row()
                    && new.occurrence() != previous.occurrence(),
                (Requirement::Replace { current, previous }, CarrierMutation::Update { source, old, new }) =>
                    source.owner == current.owner() && source.occurrence == current.occurrence()
                    && old.owner() == current.owner() && old.occurrence() == current.occurrence()
                    && old.relation_row() == current.relation_row()
                    && new.owner() == previous.owner() && new.occurrence() == previous.occurrence()
                    && new.relation_row() == previous.relation_row(),
                _ => false,
            }
        }) else { return false; };
        seen[index] = true;
    }
    seen.into_iter().all(|value| value)
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    pub fn source_head_mixed_inverse672(
        &self,
    ) -> Result<Option<(u128, RevisionId, usize)>, DurableRuntimeCommitError> {
        let pinned = self.cell.snapshot()?;
        let revision = pinned.revision_id();
        let store = self.durability.lock_supported1098().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        if store.requires_recovery() || store.durable_head() != revision {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let Some(frontier) = store.revision_effect_frontier(revision) else { return Ok(None); };
        if frontier.len() != 1 { return Ok(None); }
        let id = frontier.iter().next().expect("one effect").0;
        Ok(certified_mixed_head_source672(store.causal_history_read1237(), id, revision)
            .filter(|(semantic, _, forward, reverse, _)| {
                pinned.rowless_revision().semantic_context().revision() == *semantic
                    && source_model_inverse_matches672(pinned.rowless_revision(), forward, reverse)
            })
            .map(|(_, steps, _, _, _)| (id, revision, steps.len())))
    }

    pub fn commit_source_head_mixed_inverse672(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let target = original_target.raw().checked_add(1).map(RevisionId::new)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let (semantic, requirements, forward, reverse, guard) = {
            let store = self.durability.lock_supported1098().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if let Some(committed) = store.transaction_intent(transaction_id) {
                return if certified_mixed_inverse_retry672(&store, transaction_id,
                    original_effect_id, original_target, original_count, target) {
                    Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision: target })
                } else {
                    Err(DurableRuntimeCommitError::TransactionIdConflict {
                        transaction_id, committed_target: committed.target_revision(),
                        requested_target: target,
                    })
                };
            }
            if store.requires_recovery() || store.durable_head() != original_target {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            certified_mixed_head_source672(store.causal_history_read1237(), original_effect_id, original_target)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
        };
        if requirements.len() != original_count { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        let source = self.cell.snapshot()?;
        if source.revision_id() != original_target
            || source.rowless_revision().semantic_context().revision() != semantic
            || !source_model_inverse_matches672(source.rowless_revision(), &forward, &reverse) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        drop(source);
        let edits = source_finite_inverse_edits669(&requirements)?;
        let effect = self.issue_source_issued_finite_effect_with_model675(
            original_target, target, &edits, Some((&reverse, &forward)),
        )?;
        self.commit_finite_model_prepared1118(
            transaction_id, &effect, &reverse, guard, Some(&forward), || {},
        )
    }
}

fn source_model_inverse_matches672(
    current: &kernel_revision::RowlessRevisionCandidate,
    forward: &DurableModelDelta,
    reverse: &DurableModelDelta,
) -> bool {
    let present = current.non_relation_view();
    let mut predecessor = current.clone_non_relation_state();
    reverse.apply_to_nonrelation(predecessor.non_relation_mut());
    if DurableModelDelta::between_nonrelation(present, predecessor.view()) != *reverse
        || forward.complement_from_nonrelation(predecessor.view()) != *reverse {
        return false;
    }
    let mut reconstructed = predecessor.clone();
    forward.apply_to_nonrelation(reconstructed.non_relation_mut());
    DurableModelDelta::between_nonrelation(reconstructed.view(), present).is_empty()
}
