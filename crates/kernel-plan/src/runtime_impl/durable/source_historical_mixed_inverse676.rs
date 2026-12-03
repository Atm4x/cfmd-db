use kernel_semantics::{
    CarrierInverseRequirement640 as HistoryRequirement676, CarrierMutation as HistoryMutation676,
};

fn historical_mixed_dual_guard862(
    original: &kernel_durability::AuthenticatedBranchEffect852,
    child: &kernel_durability::ReplicationSourceIssue834,
    source: RevisionId,
    target: RevisionId,
    count: usize,
) -> kernel_durability::ClientIntentGuardDigest {
    let signed = kernel_durability::native_dual_signed_branch_inverse_guard857(
        original, child, source, target, count,
    );
    let mut bytes = b"cfmd.native-dual-signed-mixed-inverse.862\0".to_vec();
    bytes.extend_from_slice(&signed.0);
    kernel_durability::ClientIntentGuardDigest::canonical(&bytes)
}


fn historical_mixed_edits1222(obligations: Vec<kernel_durability::HistoricalMixedObligation1222>) -> Option<Vec<crate::SourceIssuedFiniteRelationEdit657>> {
    use kernel_durability::HistoricalMixedObligation1222 as Obligation;
    let mut grouped = BTreeMap::<SemanticId, crate::SourceIssuedFiniteRelationEdit657>::new();
    for obligation in obligations {
        let owner = match &obligation {
            Obligation::Retire { current } | Obligation::Replace { current, .. } => current.owner(),
            Obligation::Reinstate { previous } => previous.owner(),
        };
        let kernel_model::CarrierOwner::Relation(relation) = owner else { return None; };
        let edit = grouped.entry(relation).or_insert_with(|| crate::SourceIssuedFiniteRelationEdit657 { relation, removed: Vec::new(), updated: Vec::new(), created: Vec::new() });
        match obligation {
            Obligation::Retire { current } => edit.removed.push((current.occurrence(), current.relation_row()?.clone())),
            Obligation::Reinstate { previous } => edit.created.push(previous.relation_row()?.clone()),
            Obligation::Replace { current, restored, .. } => edit.updated.push((current.occurrence(), current.relation_row()?.clone(), restored)),
        }
    }
    Some(grouped.into_values().collect())
}

/// Certify exact historical transport, not endpoint row equivalence. Every
/// intervening mutation of a returning occurrence must be a complete, source-
/// and target-anchored Update chain ending at its original semantic content.
/// All reinstated occurrences must remain retired. Model writes must commute
/// at exact field, membership, and lifecycle coordinates, including container
/// presence; final cross-model constraints are checked on the combined state.
type HistoricalMixedCertificateI0005 = (
    kernel_types::SemanticRevision,
    Vec<HistoryRequirement676>,
    DurableModelDelta,
    DurableModelDelta,
    kernel_durability::ClientIntentGuardDigest,
    Vec<crate::SourceIssuedFiniteRelationEdit657>,
);

struct HistoricalMixedPinI0005 {
    semantic: kernel_types::SemanticRevision,
    requirements: Vec<HistoryRequirement676>,
    forward: DurableModelDelta,
    reverse: DurableModelDelta,
    guard: kernel_durability::ClientIntentGuardDigest,
    records: Vec<Arc<DurableRevisionEffectRecord>, cfmd_allocator::HistoryScratchAllocation>,
}

fn pin_historical_mixed_i0005(
    store: kernel_durability::CausalHistoryRead1237<'_>,
    original_effect_id: u128,
    original_target: RevisionId,
    inverse_source: RevisionId,
    original_count: usize,
) -> Option<HistoricalMixedPinI0005> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0005_mixed_history_pin");
    let (semantic, requirements, forward, reverse, _) = if original_count == 0 {
        let (semantic, forward, reverse, guard) =
            certified_head_model_inverse_source671(store, original_effect_id, original_target)?;
        (semantic, Vec::new(), forward, reverse, guard)
    } else {
        certified_mixed_head_source672(store, original_effect_id, original_target)?
    };
    if requirements.len() != original_count || inverse_source < original_target {
        return None;
    }
    let records = store.revision_transition_records_back_to_in1053(
        original_target, inverse_source, cfmd_allocator::HistoryScratchAllocation,
    ).ok()??;
    Some(HistoricalMixedPinI0005 { semantic, requirements, forward, reverse,
        guard: kernel_durability::native_historical_mixed_inverse_guard676(original_effect_id, original_target, inverse_source),
        records })
}

fn certify_historical_mixed_i0005(pin: HistoricalMixedPinI0005) -> Option<HistoricalMixedCertificateI0005> {
    let HistoricalMixedPinI0005 { semantic, requirements, forward, reverse, guard, records } = pin;
    let obligations = kernel_durability::certify_historical_mixed1222(semantic, &requirements, &forward, &reverse, records.iter().rev().map(AsRef::as_ref))?;
    let edits = historical_mixed_edits1222(obligations)?;
    Some((semantic, requirements, forward, reverse, guard, edits))
}

fn certified_historical_mixed_source676(
    store: &DurableRevisionStore,
    original_effect_id: u128,
    original_target: RevisionId,
    inverse_source: RevisionId,
    original_count: usize,
) -> Option<HistoricalMixedCertificateI0005> {
    certify_historical_mixed_i0005(pin_historical_mixed_i0005(
        store.causal_history_read1237(), original_effect_id, original_target, inverse_source, original_count,
    )?)
}

fn certified_historical_mixed_retry676(
    store: &DurableRevisionStore,
    transaction_id: ClientTransactionId,
    original_effect_id: u128,
    original_target: RevisionId,
    original_count: usize,
    inverse_source: RevisionId,
    inverse_target: RevisionId,
    signed_guard: Option<kernel_durability::ClientIntentGuardDigest>,
) -> bool {
    let Some((semantic, requirements, forward, reverse, historical_guard, edits)) =
        certified_historical_mixed_source676(
            store,
            original_effect_id,
            original_target,
            inverse_source,
            original_count,
        )
    else {
        return false;
    };
    let guard = signed_guard.unwrap_or(historical_guard);
    let Some(intent) = store.transaction_intent(transaction_id) else {
        return false;
    };
    if intent.target_revision() != inverse_target
        || !matches!(intent.borrowed_client_intent(),
        kernel_durability::DurableClientIntentView::MixedRevision {
            semantic_revision, delta, guard: actual, ..
        } if semantic_revision == semantic && delta == &reverse && actual == Some(guard))
    {
        return false;
    }
    let Some(record) = store
        .revision_effect_frontier(inverse_target)
        .filter(|frontier| frontier.len() == 1)
        .and_then(|frontier| frontier.iter().next())
        .and_then(|id| store.revision_effect_record(*id))
    else {
        return false;
    };
    if record.validate_identity().is_err()
        || record.transaction_id != transaction_id
        || record.source_revision != inverse_source
        || record.target_revision != inverse_target
    {
        return false;
    }
    let kernel_durability::DurableRevisionChange::MixedRevision {
        carrier_effect,
        model_delta,
        model_complement: Some(complement),
        relation_mutations,
        ..
    } = &record.change
    else {
        return false;
    };
    if model_delta != &reverse || complement.as_ref() != &forward {
        return false;
    }
    if requirements.is_empty() {
        return relation_mutations.is_empty()
            && carrier_effect.as_ref().is_none_or(|carrier| carrier.is_empty());
    }
    let Some(carrier) = carrier_effect else { return false; };
    if carrier.source_revision() != inverse_source
        || carrier.target_revision() != inverse_target
        || carrier.mutations().len() != requirements.len()
    {
        return false;
    }
    let mut remaining = requirements;
    for mutation in carrier.mutations() {
        let index = remaining.iter().position(|step| match (step, mutation) {
            (
                HistoryRequirement676::Retire { current },
                HistoryMutation676::Delete { source, old },
            ) => {
                source.revision == inverse_source
                    && source.owner == current.owner()
                    && source.occurrence == current.occurrence()
                    && old.owner() == current.owner()
                    && old.occurrence() == current.occurrence()
                    && old.relation_row() == current.relation_row()
                    && old.semantic_coordinates() == current.semantic_coordinates()
            }
            (HistoryRequirement676::Reinstate { previous }, HistoryMutation676::Create { new }) => {
                new.owner() == previous.owner()
                    && new.relation_row() == previous.relation_row()
                    && new.occurrence() != previous.occurrence()
                    && new.source_revision() == inverse_target
            }
            (
                HistoryRequirement676::Replace { current, previous },
                HistoryMutation676::Update { source, old, new },
            ) => {
                source.revision == inverse_source
                    && source.owner == current.owner()
                    && source.occurrence == current.occurrence()
                    && old.owner() == current.owner()
                    && old.occurrence() == current.occurrence()
                    && edits.iter().any(|edit| edit.updated.iter().any(|(handle, old_row, new_row)| {
                        edit.relation == match current.owner() {
                            kernel_model::CarrierOwner::Relation(id) => id,
                            _ => return false,
                        }
                            && *handle == current.occurrence()
                            && old.relation_row() == Some(old_row)
                            && new.relation_row() == Some(new_row)
                    }))
                    && new.owner() == previous.owner()
                    && new.occurrence() == previous.occurrence()
            }
            _ => false,
        });
        let Some(index) = index else {
            return false;
        };
        remaining.swap_remove(index);
    }
    remaining.is_empty()
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    pub fn commit_source_historical_mixed_inverse676(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_historical_mixed_with_signed_source862(
            transaction_id, original_effect_id, original_target, original_count, None,
        )
    }

    /// Original nonempty mixed/model inverse, authenticated by both the
    /// parent's locally issued source and the child's independently signed
    /// exact pre-inverse checkpoint. This does not certify remote WAL fsync.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_source_historical_mixed_dual_signed_inverse862(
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
            original_effect_id, original_target, original_count, true,
        )?;
        if !self.authenticate_child_preinverse_source857(
            child_trust, child_issue, epoch, Some(transaction_id),
        )? {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        self.commit_source_historical_mixed_with_signed_source862(
            transaction_id, original_effect_id, original_target, original_count,
            Some((original, child_trust, *child_issue)),
        )
    }

    fn commit_source_historical_mixed_with_signed_source862(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
        signed: Option<(
            kernel_durability::AuthenticatedBranchEffect852,
            &kernel_auth::TrustRootSet,
            kernel_durability::ReplicationSourceIssue834,
        )>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let signed_guard = |source: RevisionId, target: RevisionId| {
            signed.as_ref().map(|(original, _, child)| {
                historical_mixed_dual_guard862(
                    original, child, source, target, original_count,
                )
            })
        };
        {
            let store = self.durability.lock_mode1098(signed.is_none()).map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if signed.as_ref().is_some_and(|(_, trust, child)| {
                !Self::source_fence_matches858(&store, trust, child, child.checkpoint_revision)
            }) {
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
                return if source.is_some_and(|source| {
                    signed.as_ref().is_none_or(|(_, _, child)| child.checkpoint_revision == source)
                        && certified_historical_mixed_retry676(
                            &store, transaction_id, original_effect_id, original_target,
                            original_count, source, target, signed_guard(source, target),
                        )
                }) {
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
        if signed.as_ref().is_some_and(|(_, _, child)| child.checkpoint_revision != source) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let target = source
            .raw()
            .checked_add(1)
            .map(RevisionId::new)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let history_pin = {
            let store = self.durability.lock_mode1098(signed.is_none()).map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if store.requires_recovery() || store.durable_head() != source {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            pin_historical_mixed_i0005(
                store.causal_history_read1237(), original_effect_id, original_target, source, original_count,
            ).ok_or(PhysicalExecutionError::StalePreparedTransition)?
        };
        let (semantic, requirements, forward, reverse, historical_guard, edits) =
            certify_historical_mixed_i0005(history_pin).ok_or(PhysicalExecutionError::StalePreparedTransition)?;
        if pinned.rowless_revision().semantic_context().revision() != semantic
            || !source_model_inverse_matches672(pinned.rowless_revision(), &forward, &reverse)
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        drop(pinned);
        if requirements.is_empty() {
            if signed.is_some() || !edits.is_empty() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            return self.commit_current_schema_intent_guarded432(
                transaction_id, source, semantic, &[], &reverse,
                Some(historical_guard), None, &[],
            );
        }
        let effect = self.issue_source_issued_finite_effect_with_model675(
            source, target, &edits, Some((&reverse, &forward)),
        )?;
        if signed.is_none() {
            return self.commit_finite_model_prepared1118(
                transaction_id, &effect, &reverse, historical_guard, Some(&forward), || {},
            );
        }
        let mut store = self.durability.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        if store.requires_recovery() || store.durable_head() != source
            || signed.as_ref().is_some_and(|(_, trust, child)| {
                !Self::source_fence_matches858(&store, trust, child, source)
            })
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let mut births = self.rowless_births.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let lineage = births.as_mut().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let receipt = self.cell.commit_source_issued_finite_model672(
            transaction_id, &effect, &reverse, &forward,
            signed_guard(source, target).unwrap_or(historical_guard),
            &self.registry, &mut *store, lineage,
        )?;
        let relations = edits.iter().map(|edit| edit.relation).collect::<Vec<_>>();
        self.revision_publication.notify_relations_published(&relations);
        Ok(DurableRuntimeCommitOutcome::Committed(receipt))
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Commits the native inverse through exactly one intervening SchemaBridge
    /// epoch with exact, untouched typed field and B1/Carrier coordinates.
    /// Local witnessed renames/conversions are admitted by the exact endpoint
    /// transport; drops, noninvertible changes and intervening writes remain
    /// fail-closed. This is not a general mixed historical rebase.
    pub fn commit_source_mixed_epoch_inverse865(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        migration_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let Some((epoch_forward, epoch_inverse)) = self
            .derive_source_mixed_epoch_inverse_transport866(
                original_effect_id, original_target, migration_target,
            )? else {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            };
        let target = migration_target.raw().checked_add(1).map(RevisionId::new)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let (requirements, forward, reverse, guard, semantic) = {
            let store = self.durability.lock_supported1098().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let (original_semantic, requirements, _, _, _) =
                certified_mixed_head_source672(store.causal_history_read1237(), original_effect_id, original_target)
                    .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
            if requirements.len() != original_count {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            let original = store.revision_effect_record(
                kernel_change::RevisionEffectId(original_effect_id)
            ).ok_or(PhysicalExecutionError::StalePreparedTransition)?;
            let migration = store.revision_effect_frontier(migration_target)
                .filter(|frontier| frontier.len() == 1)
                .and_then(|frontier| frontier.iter().next())
                .and_then(|id| store.revision_effect_record(*id))
                .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
            let semantic = match &migration.intent {
                kernel_durability::DurableTransactionIntent::SchemaMigration { program, .. } =>
                    program.target().revision(),
                _ => return Err(PhysicalExecutionError::StalePreparedTransition.into()),
            };
            if original_semantic == semantic {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            let forward = epoch_forward.clone();
            let reverse = epoch_inverse.clone();
            let guard = kernel_durability::native_epoch_mixed_inverse_guard865(
                transaction_id, original, migration, migration_target, target, original_count,
            ).ok_or(PhysicalExecutionError::StalePreparedTransition)?;
            if let Some(committed) = store.transaction_intent(transaction_id) {
                let valid_intent = matches!(committed.borrowed_client_intent(),
                    kernel_durability::DurableClientIntentView::MixedRevision {
                        semantic_revision, delta, guard: actual, ..
                    } if semantic_revision == semantic && delta == &reverse && actual == Some(guard));
                let valid_record = store.revision_effect_frontier(target)
                    .filter(|frontier| frontier.len() == 1)
                    .and_then(|frontier| frontier.iter().next())
                    .and_then(|id| store.revision_effect_record(*id))
                    .is_some_and(|record| {
                        matches!(&record.change,
                            kernel_durability::DurableRevisionChange::MixedRevision {
                                model_delta, model_complement: Some(complement),
                                carrier_effect: Some(carrier), ..
                            } if model_delta == &reverse && complement.as_ref() == &forward
                                && carrier.source_revision() == migration_target
                                && carrier.target_revision() == target
                                && carrier.mutations().len() == original_count)
                            && record.validate_identity().is_ok()
                            && record.transaction_id == transaction_id
                            && record.source_revision == migration_target
                            && record.target_revision == target
                    });
                return if committed.target_revision() == target && valid_intent && valid_record {
                    Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision: target })
                } else {
                    Err(DurableRuntimeCommitError::TransactionIdConflict {
                        transaction_id,
                        committed_target: committed.target_revision(), requested_target: target,
                    })
                };
            }
            if store.requires_recovery() || store.durable_head() != migration_target {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            (requirements, forward, reverse, guard, semantic)
        };
        let pinned = self.cell.snapshot()?;
        if pinned.revision_id() != migration_target
            || pinned.rowless_revision().semantic_context().revision() != semantic
            || !source_model_inverse_matches672(pinned.rowless_revision(), &forward, &reverse)
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        drop(pinned);
        let edits = if let Some(derived) = self.derive_source_mixed_epoch_row_inverse_edits869(
            original_effect_id, original_target, migration_target,
        )? { derived } else { source_finite_inverse_edits669(&requirements)? };
        let effect = self.issue_source_issued_finite_effect_with_model675(
            migration_target, target, &edits, Some((&reverse, &forward)),
        )?;
        self.commit_finite_model_prepared1118(
            transaction_id, &effect, &reverse, guard, Some(&forward), || {},
        )
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Derives the target-epoch model inverse from the two *original* source
    /// endpoints of a mixed effect, evaluated through one verified SchemaBridge.
    ///
    /// This is a computational transport, not another caller-provided proof.
    /// It permits a witnessed local rename or value conversion, but rejects
    /// dropping, splitting, merging, rounding collisions, changed ownership,
    /// non-field model deltas and changes to touched physical B1/Γ coordinates.
    /// Returning the exact forward and inverse deltas does not publish a WAL
    /// transaction; the target-epoch publisher must still validate and commit.
    pub fn derive_source_mixed_epoch_inverse_transport866(
        &self,
        original_effect_id: u128,
        original_target: RevisionId,
        migration_target: RevisionId,
    ) -> Result<Option<(DurableModelDelta, DurableModelDelta)>, DurableRuntimeCommitError> {
        let capture_phase = cfmd_allocator::AllocationPhase::start("ingress_i0006_epoch_model_archive_pin");
        let mut store = self.durability.lock_supported1098().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let Some(original) = store.revision_effect_record(
            kernel_change::RevisionEffectId(original_effect_id)
        ).cloned() else { return Ok(None); };
        let Some(migration_id) = store.revision_effect_frontier(migration_target)
            .filter(|frontier| frontier.len() == 1)
            .and_then(|frontier| frontier.iter().next()).copied()
        else { return Ok(None); };
        let Some(migration) = store.revision_effect_record(migration_id).cloned()
        else { return Ok(None); };
        if original.validate_identity().is_err() || migration.validate_identity().is_err()
            || original.target_revision != original_target
            || migration.source_revision != original_target
            || migration.target_revision != migration_target
            || migration_target.raw() != original_target.raw().saturating_add(1)
            || store.revision_effect_frontier(original_target)
                .is_none_or(|frontier| frontier.len() != 1
                    || !frontier.contains(&original.id))
        { return Ok(None); }
        let kernel_durability::DurableRevisionChange::MixedRevision {
            carrier_effect: Some(carrier), model_delta: forward,
            model_complement: Some(reverse), ..
        } = &original.change else { return Ok(None); };
        if carrier.is_empty() || forward.fields.is_empty()
            || forward.fields.len() != reverse.fields.len()
            || carrier.inverse_requirements640().is_err()
        { return Ok(None); }
        let mut forward_other = forward.clone();
        forward_other.fields.clear();
        let mut reverse_other = reverse.as_ref().clone();
        reverse_other.fields.clear();
        if !forward_other.is_empty() || !reverse_other.is_empty() {
            return Ok(None);
        }
        let kernel_durability::DurableTransactionIntent::SchemaMigration {
            program, migration_complement, ..
        } = &migration.intent else { return Ok(None); };
        if !matches!(migration.change, kernel_durability::DurableRevisionChange::SchemaMigration)
            || !migration_complement.retains_permanent_source_preimage718()
            || migration_complement.target_schema != program.target().schema.revision
        { return Ok(None); }
        let Some(read_archive) = store.pin_historical_epoch_material1280(migration.id)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
        else { return Ok(None); };
        drop(store);
        drop(capture_phase);
        let _replay_phase = cfmd_allocator::AllocationPhase::start("ingress_i0006_epoch_model_replay");
        let archive=read_archive().map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let Ok(source) = replay_archived_native_head789(&archive, migration.source_revision)
        else { return Ok(None); };
        let Ok(target) = replay_archived_native_head789(&archive, migration.target_revision)
        else { return Ok(None); };
        let source_revision = source.rowless_revision();
        let target_revision = target.rowless_revision();
        if source_revision.id() != original_target
            || target_revision.id() != migration_target
            || !source_model_inverse_matches672(source_revision, forward, reverse)
            || target_revision.semantic_context() != program.target()
        { return Ok(None); }
        let Ok(transport) = program.verify(
            source_revision.semantic_context(), archive.semantic_registry(),
        ) else { return Ok(None); };
        let source_pairs = forward.fields.iter().zip(&reverse.fields).map(|(post, pre)| {
            (post.field, post.owner, pre.value.clone(), post.value.clone())
        }).collect::<Vec<_>>();
        if forward.fields.iter().zip(&reverse.fields).any(|(post, pre)| {
            post.field != pre.field || post.owner != pre.owner
        }) { return Ok(None); }
        let Ok(target_pairs) = transport.transport_sparse_inverse_fields867(&source_pairs)
        else { return Ok(None); };
        let target_view = target_revision.non_relation_view();
        if target_pairs.iter().any(|(field, owner, _, post)|
            target_view.fields.get(&(*field, *owner)) != post.as_ref()
        ) { return Ok(None); }
        let transport = Arc::new(transport);
        let bridge = kernel_transport::SchemaBridge::from_shared_verified_transport(
            Arc::clone(&transport),
        );
        let mut touched_relations = BTreeSet::new();
        for mutation in carrier.mutations() {
            let owner = match mutation {
                HistoryMutation676::Create { new } => new.owner(),
                HistoryMutation676::Update { old, .. }
                | HistoryMutation676::Delete { old, .. } => old.owner(),
            };
            let kernel_model::CarrierOwner::Relation(relation) = owner else {
                return Ok(None);
            };
            touched_relations.insert(relation);
        }
        let needs_row_local = touched_relations.iter().any(|relation|
            matches!(transport.relation_slice(*relation),
                Some(kernel_transport::MigrationRelationSlice::RowLocal {
                    source_relation, target_relation,
                }) if source_relation == *relation && target_relation == *relation));
        let row_local_edits = if needs_row_local {
            self.derive_source_mixed_epoch_row_inverse_edits869(
                original_effect_id, original_target, migration_target,
            )?
        } else { None };
        for relation in touched_relations {
            let identity = bridge.transport_relation_identity_exact(relation).ok()
                == Some(relation)
                && source_revision.semantic_context().schema.relation(relation)
                    == target_revision.semantic_context().schema.relation(relation);
            if identity {
                let (Some(before), Some(after)) = (
                    source.physical.relation(relation), target.physical.relation(relation),
                ) else { return Ok(None); };
                let handles = before.occurrence().occurrence_handles_in_logical_order();
                if handles != after.occurrence().occurrence_handles_in_logical_order()
                    || handles.iter().any(|handle| before.row(*handle) != after.row(*handle))
                { return Ok(None); }
            } else if !matches!(transport.relation_slice(relation),
                Some(kernel_transport::MigrationRelationSlice::RowLocal {
                    source_relation, target_relation,
                }) if source_relation == relation && target_relation == relation)
                || row_local_edits.as_ref().is_none_or(|edits|
                    !edits.iter().any(|edit| edit.relation == relation))
            { return Ok(None); }
        }
        let mut inverse = DurableModelDelta::default();
        let mut forward = DurableModelDelta::default();
        for (field, owner, pre, post) in target_pairs {
            inverse.fields.push(kernel_durability::DurableFieldPatch {
                field, owner, value: pre,
            });
            forward.fields.push(kernel_durability::DurableFieldPatch {
                field, owner, value: post,
            });
        }
        if inverse.fields.len() != source_pairs.len() || forward.fields.len() != source_pairs.len()
            || inverse.is_empty() || forward.is_empty()
            || inverse.complement_from_nonrelation(target_view) != forward
        { return Ok(None); }
        Ok(Some((forward, inverse)))
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Derive row-local target-epoch inverse edits from the ORIGINAL retained
    /// source WAL and both reconstructed Physical/B1 roots. No caller supplies
    /// an old-to-new handle map and no generated certificate is persisted.
    /// This computes edits only; the canonical publisher independently
    /// reissues the effect and validates the pinned source and inverse guard.
    pub fn derive_source_mixed_epoch_row_inverse_edits869(
        &self,
        original_effect_id: u128,
        original_target: RevisionId,
        migration_target: RevisionId,
    ) -> Result<Option<Vec<crate::SourceIssuedFiniteRelationEdit657>>, DurableRuntimeCommitError> {
        let capture_phase = cfmd_allocator::AllocationPhase::start("ingress_i0006_epoch_row_archive_pin");
        let mut store = self.durability.lock_supported1098().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let Some(original) = store.revision_effect_record(
            kernel_change::RevisionEffectId(original_effect_id),
        ).cloned() else { return Ok(None); };
        let Some(migration) = store.revision_effect_frontier(migration_target)
            .filter(|frontier| frontier.len() == 1)
            .and_then(|frontier| frontier.iter().next())
            .and_then(|id| store.revision_effect_record(*id))
            .cloned() else { return Ok(None); };
        if original.validate_identity().is_err()
            || migration.validate_identity().is_err()
            || original.target_revision != original_target
            || migration.source_revision != original_target
            || migration.target_revision != migration_target
            || migration_target.raw() != original_target.raw().saturating_add(1)
            || store.revision_effect_frontier(original_target)
                .is_none_or(|frontier| frontier.len() != 1
                    || !frontier.contains(&original.id))
        { return Ok(None); }
        let kernel_durability::DurableRevisionChange::MixedRevision {
            carrier_effect: Some(carrier), model_delta, model_complement: Some(complement), ..
        } = &original.change else { return Ok(None); };
        if carrier.is_empty() || model_delta.is_empty() || complement.is_empty()
            || carrier.source_revision() != original.source_revision
            || carrier.target_revision() != original_target
        { return Ok(None); }
        let Ok(requirements) = carrier.inverse_requirements640() else { return Ok(None); };
        let kernel_durability::DurableTransactionIntent::SchemaMigration {
            program, migration_complement, ..
        } = &migration.intent else { return Ok(None); };
        if !matches!(migration.change, kernel_durability::DurableRevisionChange::SchemaMigration)
            || !migration_complement.retains_permanent_source_preimage718()
        { return Ok(None); }
        let Some(read_archive) = store.pin_historical_epoch_material1280(migration.id)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
        else { return Ok(None); };
        drop(store);
        drop(capture_phase);
        let _replay_phase = cfmd_allocator::AllocationPhase::start("ingress_i0006_epoch_row_replay");
        let archive=read_archive().map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let (Ok(source), Ok(target)) = (
            replay_archived_native_head789(&archive, original_target),
            replay_archived_native_head789(&archive, migration_target),
        ) else { return Ok(None); };
        if target.rowless_revision().semantic_context() != program.target() {
            return Ok(None);
        }
        let Ok(transport) = program.verify(source.rowless_revision().semantic_context(),
            archive.semantic_registry()) else { return Ok(None); };
        let mut grouped = BTreeMap::<SemanticId,
            Vec<kernel_semantics::CarrierInverseRequirement640>>::new();
        for requirement in requirements {
            let owner = match &requirement {
                HistoryRequirement676::Retire { current }
                | HistoryRequirement676::Replace { current, .. } => current.owner(),
                HistoryRequirement676::Reinstate { previous } => previous.owner(),
            };
            let kernel_model::CarrierOwner::Relation(relation) = owner else {
                return Ok(None);
            };
            grouped.entry(relation).or_default().push(requirement);
        }
        if grouped.is_empty() { return Ok(None); }
        let mut edits = Vec::new();
        for (source_relation, obligations) in grouped {
            let mut target_relation = None;
            for definition in transport.target().schema.relations() {
                if let Some(kernel_transport::MigrationRelationSlice::RowLocal {
                    source_relation: mapped_source, target_relation: mapped_target,
                }) = transport.relation_slice(definition.id)
                {
                    if mapped_source != source_relation { continue; }
                    if target_relation.replace(mapped_target).is_some() { return Ok(None); }
                }
            }
            let Some(target_relation) = target_relation else { return Ok(None); };
            let Ok(edit) = crate::DirectRelationSetRoot::transport_row_local_inverse_edits869(
                source.physical.as_ref(), target.physical.as_ref(), &transport,
                target_relation, &obligations, archive.semantic_registry(),
            ) else { return Ok(None); };
            edits.push(edit);
        }
        Ok(Some(edits))
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Certifies an original mixed effect's typed preimage across one genuine
    /// native SchemaBridge migration. This read-only proof does not authorize
    /// a cross-epoch inverse, commit, remote installation or WAL deletion.
    pub fn certify_source_mixed_schema_migration_preimages863(
        &self,
        original_effect_id: u128,
        original_target: RevisionId,
        migration_target: RevisionId,
    ) -> Result<bool, DurableRuntimeCommitError> {
        let mut store = self.durability.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let Some(original) = store.revision_effect_record(
            kernel_change::RevisionEffectId(original_effect_id)
        ).cloned() else { return Ok(false); };
        let Some(migration_id) = store.revision_effect_frontier(migration_target)
            .filter(|frontier| frontier.len() == 1)
            .and_then(|frontier| frontier.iter().next())
            .copied() else { return Ok(false); };
        let Some(migration) = store.revision_effect_record(migration_id).cloned()
        else { return Ok(false); };
        if original.validate_identity().is_err()
            || migration.validate_identity().is_err()
            || original.target_revision != original_target
            || migration.source_revision != original_target
            || migration.target_revision.raw() != original_target.raw().saturating_add(1)
            || store.revision_effect_frontier(original_target)
                .is_none_or(|frontier| frontier.len() != 1
                    || !frontier.contains(&original.id))
            || store.revision_effect_frontier(migration.target_revision)
                .is_none_or(|frontier| frontier.len() != 1
                    || !frontier.contains(&migration.id))
        {
            return Ok(false);
        }
        let kernel_durability::DurableRevisionChange::MixedRevision {
            carrier_effect: Some(carrier),
            model_delta,
            model_complement: Some(complement),
            ..
        } = &original.change else { return Ok(false); };
        if carrier.is_empty() || model_delta.is_empty() || complement.is_empty()
            || carrier.source_revision() != original.source_revision
            || carrier.target_revision() != original_target
            || carrier.inverse_requirements640().is_err()
        {
            return Ok(false);
        }
        let kernel_durability::DurableTransactionIntent::SchemaMigration {
            program, migration_complement, ..
        } = &migration.intent else { return Ok(false); };
        if !matches!(migration.change, kernel_durability::DurableRevisionChange::SchemaMigration)
            || !migration_complement.retains_permanent_source_preimage718()
            || migration_complement.target_schema != program.target().schema.revision
        {
            return Ok(false);
        }
        let Some(read_archive) = store.pin_historical_epoch_material1280(migration.id)
            .map_err(DurableRuntimeCommitError::PrepareDurability)? else { return Ok(false); };
        drop(store);
        let archive=read_archive().map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let Ok(source) = replay_archived_native_head789(&archive, migration.source_revision)
        else { return Ok(false); };
        let Ok(target) = replay_archived_native_head789(&archive, migration.target_revision)
        else { return Ok(false); };
        let source_revision = source.rowless_revision();
        let target_revision = target.rowless_revision();
        let source_context = source_revision.semantic_context();
        let target_context = target_revision.semantic_context();
        if source_revision.id() != migration.source_revision
            || target_revision.id() != migration.target_revision
            || migration_complement.source_schema != source_context.schema.revision
            || target_context != program.target()
        {
            return Ok(false);
        }
        let Ok(transport) = program.verify(source_context, archive.semantic_registry())
        else { return Ok(false); };
        let source_state = source_revision.clone_non_relation_state();
        let target_state = target_revision.clone_non_relation_state();
        if transport.transport_non_relation_state(&source_state).ok()
            != Some(target_state.clone())
            || !source_model_inverse_matches672(source_revision, model_delta, complement)
        {
            return Ok(false);
        }
        let source_view = source_state.view();
        let target_view = target_state.view();
        for patch in model_delta.fields.iter().chain(complement.fields.iter()) {
            if source_context.schema.field(patch.field).is_none()
                || source_context.schema.field(patch.field)
                    != target_context.schema.field(patch.field)
                || source_view.fields.get(&(patch.field, patch.owner))
                    != target_view.fields.get(&(patch.field, patch.owner))
            {
                return Ok(false);
            }
        }
        if source_view.carriers != target_view.carriers
            || source_view.lifecycle != target_view.lifecycle
        {
            return Ok(false);
        }
        let mut touched_relations = BTreeSet::new();
        for mutation in carrier.mutations() {
            let owner = match mutation {
                HistoryMutation676::Create { new } => new.owner(),
                HistoryMutation676::Update { old, .. }
                | HistoryMutation676::Delete { old, .. } => old.owner(),
            };
            let kernel_model::CarrierOwner::Relation(relation) = owner else {
                return Ok(false);
            };
            touched_relations.insert(relation);
        }
        let bridge = kernel_transport::SchemaBridge::from_shared_verified_transport(
            Arc::new(transport),
        );
        for relation in touched_relations {
            if bridge.transport_relation_identity_exact(relation).ok() != Some(relation)
                || source_context.schema.relation(relation)
                    != target_context.schema.relation(relation)
            {
                return Ok(false);
            }
            let Some(before) = source.physical.relation(relation) else { return Ok(false); };
            let Some(after) = target.physical.relation(relation) else { return Ok(false); };
            let source_handles = before.occurrence().occurrence_handles_in_logical_order();
            if source_handles != after.occurrence().occurrence_handles_in_logical_order()
                || source_handles.iter().any(|handle| before.row(*handle) != after.row(*handle))
            {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
