fn certified_head_model_inverse_source671(
    store: kernel_durability::CausalHistoryRead1237<'_>,
    original_effect_id: u128,
    original_target: RevisionId,
) -> Option<(
    kernel_types::SemanticRevision,
    DurableModelDelta,
    DurableModelDelta,
    kernel_durability::ClientIntentGuardDigest,
)> {
    let frontier = store.revision_effect_frontier(original_target)?;
    if frontier.len() != 1 || frontier.iter().next()?.0 != original_effect_id {
        return None;
    }
    let original =
        store.revision_effect_record(kernel_change::RevisionEffectId(original_effect_id))?;
    if original.target_revision != original_target
        || original.validate_identity().is_err()
        || original.source_revision.raw().checked_add(1) != Some(original_target.raw())
    {
        return None;
    }
    let (semantic, forward, reverse) = match &original.change {
        kernel_durability::DurableRevisionChange::MixedRevision {
            semantic_revision,
            relation_mutations,
            model_delta,
            model_complement: Some(complement),
            carrier_effect,
        } if relation_mutations.is_empty()
            && carrier_effect
                .as_ref()
                .is_none_or(|effect| effect.mutations().is_empty())
            && !model_delta.is_empty()
            && !complement.is_empty() =>
        {
            (
                *semantic_revision,
                model_delta.clone(),
                (**complement).clone(),
            )
        }
        _ => return None,
    };
    let mut identity = b"cfmd.source-head-model-inverse.671\0".to_vec();
    identity.extend_from_slice(&original_effect_id.to_le_bytes());
    identity.extend_from_slice(&original.source_revision.raw().to_le_bytes());
    identity.extend_from_slice(&original_target.raw().to_le_bytes());
    let guard = kernel_durability::ClientIntentGuardDigest::canonical(&identity);
    Some((semantic, forward, reverse, guard))
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    pub fn source_head_model_inverse671(
        &self,
    ) -> Result<Option<(u128, RevisionId)>, DurableRuntimeCommitError> {
        let pinned = self.cell.snapshot()?;
        let source = pinned.revision_id();
        let store = self
            .durability
            .lock_supported1098()
            .map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        if store.requires_recovery() || store.durable_head() != source {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let Some(frontier) = store.revision_effect_frontier(source) else {
            return Ok(None);
        };
        if frontier.len() != 1 {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let effect_id = frontier.iter().next().expect("single effect").0;
        Ok(
            certified_head_model_inverse_source671(store.causal_history_read1237(), effect_id, source)
                .map(|_| (effect_id, source)),
        )
    }

    /// Reverse one exact model-only HEAD transition through the existing source-issued
    /// mixed publisher. The canonical durable effect supplies both halves of the
    /// model delta; relation, schema and historical transitions are not admitted.
    pub fn commit_source_head_model_inverse671(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let inverse_target = original_target
            .raw()
            .checked_add(1)
            .map(RevisionId::new)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let (semantic, forward, reverse, guard) = {
            let store = self.durability.lock_supported1098().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let source =
                certified_head_model_inverse_source671(store.causal_history_read1237(), original_effect_id, original_target)
                    .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
            if let Some(committed) = store.transaction_intent(transaction_id) {
                let matches_intent = matches!(
                    committed.borrowed_client_intent(),
                    kernel_durability::DurableClientIntentView::MixedRevision {
                        semantic_revision, mutations, delta, guard: actual,
                    } if semantic_revision == source.0
                        && mutations.is_empty()
                        && delta == &source.2
                        && actual == Some(source.3)
                );
                let matches_effect = store.revision_effect_frontier(inverse_target)
                    .filter(|frontier| frontier.len() == 1)
                    .and_then(|frontier| frontier.iter().next())
                    .and_then(|id| store.revision_effect_record(*id))
                    .is_some_and(|record| {
                        record.validate_identity().is_ok()
                            && record.transaction_id == transaction_id
                            && record.source_revision == original_target
                            && record.target_revision == inverse_target
                            && matches!(&record.change,
                                kernel_durability::DurableRevisionChange::MixedRevision {
                                    relation_mutations, model_delta,
                                    model_complement: Some(complement), carrier_effect, ..
                                } if relation_mutations.is_empty()
                                    && carrier_effect.as_ref().is_none_or(|effect| effect.mutations().is_empty())
                                    && model_delta == &source.2
                                    && complement.as_ref() == &source.1)
                    });
                return if committed.target_revision() == inverse_target
                    && matches_intent
                    && matches_effect
                {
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
            if store.requires_recovery() || store.durable_head() != original_target {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            source
        };
        let pinned = self.cell.snapshot()?;
        if pinned.revision_id() != original_target
            || pinned.rowless_revision().semantic_context().revision() != semantic
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let current = pinned.rowless_revision().non_relation_view();
        let mut predecessor = pinned.rowless_revision().clone_non_relation_state();
        reverse.apply_to_nonrelation(predecessor.non_relation_mut());
        if DurableModelDelta::between_nonrelation(current, predecessor.view()) != reverse
            || forward.complement_from_nonrelation(predecessor.view()) != reverse
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let mut reconstructed = predecessor.clone();
        forward.apply_to_nonrelation(reconstructed.non_relation_mut());
        if !DurableModelDelta::between_nonrelation(reconstructed.view(), current).is_empty() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        drop(pinned);
        self.commit_current_schema_intent_guarded432(
            transaction_id,
            original_target,
            semantic,
            &[],
            &reverse,
            Some(guard),
            None,
            &[],
        )
    }
}
