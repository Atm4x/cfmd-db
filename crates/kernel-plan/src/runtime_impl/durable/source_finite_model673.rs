impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Commit one source-certified finite Carrier edit together with a nonrelation model delta.
    /// Both effects are authenticated against the same HEAD and published in one WAL transaction.
    pub fn commit_source_issued_finite_model673(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        model_delta: &DurableModelDelta,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if effect.is_empty()
            || model_delta.is_empty()
            || effect.source_revision().raw().checked_add(1) != Some(effect.target_revision().raw())
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let guard = kernel_durability::native_source_issued_finite_model_guard673(
            transaction_id, effect.source_revision(), effect.target_revision(),
        );
        self.commit_finite_model_prepared1118(transaction_id, effect, model_delta, guard, None, || {})
    }

    #[cfg(test)]
    pub(crate) fn test_commit_finite_model_prepared1118(
        &self, transaction_id: ClientTransactionId, effect: &kernel_semantics::CarrierCommitEffect,
        model_delta: &DurableModelDelta, after_candidate: impl FnOnce(),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let guard = kernel_durability::native_source_issued_finite_model_guard673(
            transaction_id, effect.source_revision(), effect.target_revision(),
        );
        self.commit_finite_model_prepared1118(transaction_id, effect, model_delta, guard, None, after_candidate)
    }

    fn check_finite_model_head1118(
        store: &DurableRevisionStore, transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect, model_delta: &DurableModelDelta,
        guard: kernel_durability::ClientIntentGuardDigest,
        expected_complement: Option<&DurableModelDelta>,
    ) -> Result<Option<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
        if let Some(committed) = store.transaction_intent(transaction_id) {
            let same = committed.target_revision() == effect.target_revision()
                && matches!(committed.borrowed_client_intent(),
                    kernel_durability::DurableClientIntentView::MixedRevision {
                        delta, guard: actual, ..
                    } if delta == model_delta && actual == Some(guard))
                && store
                    .revision_effect_frontier(effect.target_revision())
                    .is_some_and(|frontier| {
                        frontier.len() == 1
                            && frontier
                                .iter()
                                .next()
                                .and_then(|id| store.revision_effect_record(*id))
                                .is_some_and(|record| {
                                    record.validate_identity().is_ok()
                                        && record.transaction_id == transaction_id
                                        && record.source_revision == effect.source_revision()
                                        && record.target_revision == effect.target_revision()
                                        && matches!(&record.change,
                                kernel_durability::DurableRevisionChange::MixedRevision {
                                    carrier_effect: Some(saved), model_delta: saved_delta,
                                    model_complement: Some(complement), ..
                                } if saved.matches_submitted_intent1110(effect) && saved_delta == model_delta
                                    && !complement.is_empty()
                                    && expected_complement.is_none_or(|expected| expected == complement.as_ref()))
                                })
                    });
            return if same {
                Ok(Some(DurableRuntimeCommitOutcome::AlreadyCommitted {
                    target_revision: committed.target_revision(),
                }))
            } else {
                Err(DurableRuntimeCommitError::TransactionIdConflict {
                    transaction_id,
                    committed_target: committed.target_revision(),
                    requested_target: effect.target_revision(),
                })
            };
        }
        if store.requires_recovery() || store.durable_head() != effect.source_revision() {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        Ok(None)
    }

    fn commit_finite_model_prepared1118(
        &self, transaction_id: ClientTransactionId, effect: &kernel_semantics::CarrierCommitEffect,
        model_delta: &DurableModelDelta, guard: kernel_durability::ClientIntentGuardDigest,
        expected_complement: Option<&DurableModelDelta>,
        after_candidate: impl FnOnce(),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let lock_error = |_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned);
        let coordinates = effect.mutations().len().saturating_add(migration_model_coordinates1090(model_delta));
        let (source, lineage, query_pin) = {
            let mut store = self.durability.lock_supported1098().map_err(lock_error)?;
            if let Some(outcome) = Self::check_finite_model_head1118(&store, transaction_id, effect, model_delta, guard, expected_complement)? {
                return Ok(outcome);
            }
            if !store.preflight_finite_effect1101(coordinates) {
                store.park1098();
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            let births = self.rowless_births.lock().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
            let lineage = births.as_ref().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let source = self.cell.snapshot()?.root;
            if source.revision.id() != effect.source_revision() || !Arc::ptr_eq(&source.physical, &lineage.head) {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            (source, lineage.clone(), store.pin_query_preview1118(true))
        };
        let current = source.revision.non_relation_view();
        let complement = model_delta.complement_from_nonrelation(current);
        if complement.is_empty() || !model_delta.certifies_canonical_pair1063(&complement, current)
            || expected_complement.is_some_and(|expected| expected != &complement) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some() {
            let mut successor = source.revision.clone_non_relation_state();
            model_delta.apply_to_nonrelation(successor.non_relation_mut());
            if DurableModelDelta::between_nonrelation(current, successor.view()) != *model_delta {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            complement.apply_to_nonrelation(successor.non_relation_mut());
            if !DurableModelDelta::between_nonrelation(current, successor.view()).is_empty() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
        }
        let transition = Some((model_delta, &complement));
        let candidate = RuntimeRevisionCell::prepare_finite_transition1118(
            Arc::clone(&source), &lineage, transaction_id, effect, &self.registry, Some(guard), transition,
        );
        let query_preview = match (&candidate, query_pin) {
            (Ok(candidate), Some(pin)) => pin.compute_change_i0002(&candidate.publication.expected_change, &source.revision, &candidate.publication.prepared.candidate.revision, None),
            _ => None,
        };
        after_candidate();
        let mut store = self.durability.lock_supported1098().map_err(lock_error)?;
        if let Some(outcome) = Self::check_finite_model_head1118(&store, transaction_id, effect, model_delta, guard, expected_complement)? {
            return Ok(outcome);
        }
        if !store.preflight_finite_effect1101(coordinates) {
            store.park1098();
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        if candidate.is_ok() && !store.install_query_preview1118(query_preview, true) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let mut births = self.rowless_births.lock().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        let live = births.as_mut().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if !Arc::ptr_eq(&self.cell.snapshot()?.root, &source) || !live.same_authority1086(&lineage) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let result = self.cell.publish_finite_transition1118(candidate?, &self.registry, transition, &mut store, live);
        drop(births);
        if result.as_ref().is_err_and(admission_exhausted1098) {
            store.park1098();
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let receipt = result?;
        self.notify_finite_commit1102(effect);
        Ok(DurableRuntimeCommitOutcome::Committed(receipt))
    }
}
