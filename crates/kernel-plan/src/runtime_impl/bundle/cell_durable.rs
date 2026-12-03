// The production durable store reserves the exact causal Arc before the
// runtime root is sealed. A standalone test WAL has no causal ledger; for
// that backend only, create a detached receipt using the same WAL descriptor.
// Such a receipt is never substituted for a store-owned production receipt.
fn prepare_history_receipt<D: RevisionDurability>(
    durability: &mut D,
    token: kernel_durability::DurablePrepareToken,
    prepared: &PreparedRuntimeRevisionTransition,
    expected_intent: kernel_durability::DurableTransactionIntent,
    expected_change: kernel_durability::DurableRevisionChange,
    expected_epoch: kernel_durability::IdempotencyEpoch,
) -> Result<std::sync::Arc<kernel_durability::DurableRevisionEffectRecord>, DurableRuntimeCommitError>
{
    if let Some(receipt) = durability
        .prepared_causal_receipt(token)
        .map_err(DurableRuntimeCommitError::PrepareDurability)?
    {
        if receipt.id != token.revision_effect_id()
            || receipt.transaction_id != token.transaction_id()
            || receipt.source_revision != prepared.descriptor().source_revision()
            || receipt.target_revision != prepared.descriptor().target_revision()
            || receipt.transaction_epoch != expected_epoch
            || receipt.intent != expected_intent
            || receipt.change != expected_change.canonical_causal_projection()
            || receipt.validate_identity().is_err()
        {
            return Err(DurableRuntimeCommitError::PrepareDurability(
                kernel_durability::DurabilityError::Protocol {
                    offset: 0,
                    reason: "prepared causal receipt differs from exact submitted WAL intent/change",
                },
            ));
        }
        return Ok(receipt);
    }
    let receipt = kernel_durability::DurableRevisionEffectRecord {
        atomic_group1213: None,
        id: token.revision_effect_id(),
        prerequisites: std::collections::BTreeSet::new(),
        transaction_epoch: expected_epoch,
        transaction_id: token.transaction_id(),
        intent: expected_intent,
        change: expected_change,
        source_revision: prepared.descriptor().source_revision(),
        target_revision: prepared.descriptor().target_revision(),
    };
    receipt.validate_identity().map_err(|reason| {
        DurableRuntimeCommitError::PrepareDurability(kernel_durability::DurabilityError::Protocol {
            offset: 0,
            reason,
        })
    })?;
    Ok(std::sync::Arc::new(receipt))
}

/// A COMMIT ACK can publish only the candidate sealed for the same WAL
/// PREPARE. A backend returning a mismatched receipt leaves the outcome
/// uncertain; callers must fail-stop instead of serving either revision.
fn admit_committed_root_receipt400(
    prepared: kernel_durability::DurablePrepareToken,
    committed: kernel_durability::DurableCommitReceipt,
    sealed_target: RevisionId,
    physical_target: RevisionId,
) -> Result<(), DurabilityError> {
    if sealed_target != physical_target
        || prepared.target_revision() != sealed_target
        || committed.target_revision() != sealed_target
        || committed.prepare_lsn() != prepared.prepare_lsn()
        || committed.commit_lsn() <= committed.prepare_lsn()
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "COMMIT receipt is not bound to the sealed PREPARE/root epoch",
        });
    }
    Ok(())
}

fn pass652_diag_durable_publish_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CFMD_PASS652_DIAG").is_some())
}

fn pass652_diag_durable_publish_stage(stage: &str, start: std::time::Instant) {
    if pass652_diag_durable_publish_enabled() {
        eprintln!(
            "CFMD_DIAG|layer=durable_publish|stage={stage}|us={:.3}",
            start.elapsed().as_secs_f64() * 1e6
        );
    }
}

impl RuntimeRevisionCell {
    /// Commits one runtime revision through the durable logical WAL boundary.
    ///
    /// The exact ordering is:
    ///
    /// 1. build the detached runtime candidate;
    /// 2. durably append PREPARE;
    /// 3. acquire the exclusive freshness seal;
    /// 4. durably append COMMIT;
    /// 5. publish the already-sealed runtime root infallibly.
    ///
    /// A stale transition discovered at step 3 leaves only an uncommitted
    /// durable PREPARE, which recovery ignores. If the COMMIT durability call
    /// returns an error, the runtime root is not published and the caller must
    /// treat the durable outcome as uncertain until WAL recovery.
    #[cfg(test)]
    pub(crate) fn commit_revision_durable<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        request: &RevisionTransitionRequest<'_>,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let prepared = self.prepare_revision(request)?;
        self.commit_prepared_durable(transaction_id, prepared, request.registry, durability)
    }

    pub(crate) fn commit_full_revision_durable<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        request: &FullRevisionTransitionRequest<'_>,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let prepared = self.prepare_full_revision(request)?;
        self.commit_prepared_durable(transaction_id, prepared, request.registry, durability)
    }

    pub(crate) fn commit_schema_migration_durable<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        request: &FullRevisionTransitionRequest<'_>,
        migration_program: &kernel_transport::SchemaMigrationProgram,
        migration_complement: &DurableMigrationComplement,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let prepared = self.prepare_full_revision(request)?;
        let mut descriptor = DurableRevisionDescriptor::schema_migration_program(
            transaction_id,
            prepared.descriptor().source_revision(),
            prepared.descriptor().target().id(),
            migration_program.clone(),
            migration_complement.clone(),
            request.registry,
        )
        .map_err(DurabilityError::Encode)
        .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        descriptor.physical_transition = Some(prepared.durable_physical_transition187()?);
        let durable_prepare = durability
            .prepare_deferred_owned(descriptor)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        if let Some(receipt) = durability
            .prepared_causal_receipt(durable_prepare)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?
        {
            let program_matches = matches!(
                &receipt.intent,
                kernel_durability::DurableTransactionIntent::SchemaMigration {
                    source_revision,
                    target_revision,
                    program,
                    migration_complement: complement,
                    ..
                } if *source_revision == prepared.descriptor().source_revision()
                    && *target_revision == prepared.descriptor().target_revision()
                    && program == migration_program
                    && complement == migration_complement
            );
            if receipt.id != durable_prepare.revision_effect_id()
                || receipt.transaction_id != transaction_id
                || receipt.source_revision != prepared.descriptor().source_revision()
                || receipt.target_revision != prepared.descriptor().target_revision()
                || !program_matches
                || receipt.validate_identity().is_err()
            {
                return Err(DurableRuntimeCommitError::PrepareDurability(
                    DurabilityError::Protocol {
                        offset: 0,
                        reason: "schema migration causal receipt differs from canonical transport",
                    },
                ));
            }
        }
        let prepared = prepared.bind_committed_schema_migration_history_effect(
            durable_prepare.revision_effect_id().0,
            migration_program,
        );
        let sealed = prepared.seal(self)?;
        let durable = match durability.durably_commit(durable_prepare) {
            Ok(durable) => durable,
            Err(error) => {
                sealed.require_recovery();
                return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
            }
        };
        if let Err(error) = admit_committed_root_receipt400(
            durable_prepare,
            durable,
            sealed.target_revision(),
            sealed.candidate.physical.revision(),
        ) {
            sealed.require_recovery();
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
        }
        let _ = sealed.publish();
        Ok(DurableRuntimeCommitReceipt {
            durable,
            publication: RuntimePublicationEffect::Rebuilt,
        })
    }

    pub(crate) fn commit_revision_and_materializations_durable<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        request: &RevisionAndMaterializationsTransitionRequest<'_>,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let prepared = self.prepare_revision_and_materializations(request)?;
        self.commit_prepared_durable(transaction_id, prepared, request.registry, durability)
    }

    pub(crate) fn commit_prepared_durable<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        prepared: PreparedRuntimeRevisionTransition,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.commit_prepared_durable_guarded(transaction_id, prepared, None, registry, durability)
    }

    fn commit_prepared_durable_guarded<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        prepared: PreparedRuntimeRevisionTransition,
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let total_start = std::time::Instant::now();
        let stage_start = std::time::Instant::now();
        let mut durable_descriptor = prepared
            .durable_descriptor_from_candidate362(transaction_id, registry)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        durable_descriptor.intent = durable_descriptor
            .intent
            .with_client_guard_digest(client_guard_digest)
            .with_causal_observations(prepared.descriptor().causal_observations().iter().map(
                |coordinate| {
                    durable_causal_observation(
                        coordinate,
                        prepared
                            .descriptor()
                            .causal_observation_exact_value(coordinate),
                        prepared
                            .descriptor()
                            .causal_observation_preservation_rule(coordinate),
                    )
                },
            ))
            .with_causal_observation_groups(
                prepared
                    .descriptor()
                    .causal_observation_groups()
                    .iter()
                    .filter_map(durable_causal_observation_group),
            )
            .with_relational_causal_observations(
                prepared
                    .descriptor()
                    .relational_causal_observations()
                    .iter()
                    .map(durable_relational_causal_observation),
            );
        pass652_diag_durable_publish_stage("build_durable_descriptor", stage_start);
        let stage_start = std::time::Instant::now();
        durable_descriptor.physical_transition = Some(prepared.durable_physical_transition187()?);
        let expected_causal = (
            durable_descriptor.intent.clone(),
            durable_descriptor.change.clone(),
            durable_descriptor.idempotency_epoch,
        );
        let durable_prepare = durability
            .prepare_deferred_owned(durable_descriptor)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        pass652_diag_durable_publish_stage("durably_prepare", stage_start);
        let stage_start = std::time::Instant::now();
        let history_receipt =
            prepare_history_receipt(
                durability, durable_prepare, &prepared,
                expected_causal.0, expected_causal.1, expected_causal.2,
            )?;
        let prepared = prepared.bind_committed_history_effect(
            durable_prepare.revision_effect_id().0,
            registry,
            history_receipt,
        )?;
        pass652_diag_durable_publish_stage("bind_committed_history_effect", stage_start);
        let stage_start = std::time::Instant::now();
        let sealed = prepared.seal(self)?;
        pass652_diag_durable_publish_stage("seal", stage_start);
        let stage_start = std::time::Instant::now();
        let durable = match durability.durably_commit(durable_prepare) {
            Ok(durable) => durable,
            Err(error) => {
                sealed.require_recovery();
                return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
            }
        };
        if let Err(error) = admit_committed_root_receipt400(
            durable_prepare,
            durable,
            sealed.target_revision(),
            sealed.candidate.physical.revision(),
        ) {
            sealed.require_recovery();
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
        }
        pass652_diag_durable_publish_stage("durably_commit", stage_start);
        let rebuilt = matches!(
            sealed.descriptor().change(),
            RevisionCommitChange::FullRevision
                | RevisionCommitChange::FullRevisionAndMaterializations { .. }
        );
        let stage_start = std::time::Instant::now();
        let output_deltas = sealed.publish();
        pass652_diag_durable_publish_stage("publish", stage_start);
        pass652_diag_durable_publish_stage("total", total_start);
        Ok(DurableRuntimeCommitReceipt {
            durable,
            publication: if rebuilt {
                RuntimePublicationEffect::Rebuilt
            } else {
                RuntimePublicationEffect::Incremental(output_deltas)
            },
        })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Keep explicit semantic and durability inputs at this boundary."
    )]
    fn commit_prepared_relation_residual_durable<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        prepared: PreparedRuntimeRevisionTransition,
        client_mutations: Vec<DurableRelationMutation>,
        client_semantic_revision: kernel_types::SemanticRevision,
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let mut durable_descriptor = prepared
            .durable_descriptor_from_candidate362(transaction_id, registry)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let realized_mutations = match &durable_descriptor.change {
            DurableRevisionChange::RelationData {
                relation_mutations, ..
            } => relation_mutations.clone(),
            _ => {
                return Err(DurableRuntimeCommitError::PrepareDurability(
                    DurabilityError::Protocol {
                        offset: 0,
                        reason: "relation residual publication requires relation-data change",
                    },
                ));
            }
        };
        durable_descriptor.intent = DurableTransactionIntent::relation_data_residual(
            durable_descriptor.source_revision,
            prepared.candidate.revision(),
            client_semantic_revision,
            client_mutations,
            realized_mutations,
            registry,
        )
        .map_err(DurabilityError::Encode)
        .map_err(DurableRuntimeCommitError::PrepareDurability)?
        .with_client_guard_digest(client_guard_digest)
        .with_causal_observations(prepared.descriptor().causal_observations().iter().map(
            |coordinate| {
                durable_causal_observation(
                    coordinate,
                    prepared
                        .descriptor()
                        .causal_observation_exact_value(coordinate),
                    prepared
                        .descriptor()
                        .causal_observation_preservation_rule(coordinate),
                )
            },
        ))
        .with_causal_observation_groups(
            prepared
                .descriptor()
                .causal_observation_groups()
                .iter()
                .filter_map(durable_causal_observation_group),
        )
        .with_relational_causal_observations(
            prepared
                .descriptor()
                .relational_causal_observations()
                .iter()
                .map(durable_relational_causal_observation),
        );
        durable_descriptor.physical_transition = Some(prepared.durable_physical_transition187()?);
        let expected_causal = (
            durable_descriptor.intent.clone(),
            durable_descriptor.change.clone(),
            durable_descriptor.idempotency_epoch,
        );
        let durable_prepare = durability
            .prepare_deferred_owned(durable_descriptor)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let history_receipt =
            prepare_history_receipt(
                durability, durable_prepare, &prepared,
                expected_causal.0, expected_causal.1, expected_causal.2,
            )?;
        let prepared = prepared.bind_committed_history_effect(
            durable_prepare.revision_effect_id().0,
            registry,
            history_receipt,
        )?;
        let sealed = prepared.seal(self)?;
        let durable = match durability.durably_commit(durable_prepare) {
            Ok(durable) => durable,
            Err(error) => {
                sealed.require_recovery();
                return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
            }
        };
        if let Err(error) = admit_committed_root_receipt400(
            durable_prepare,
            durable,
            sealed.target_revision(),
            sealed.candidate.physical.revision(),
        ) {
            sealed.require_recovery();
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
        }
        let output_deltas = sealed.publish();
        Ok(DurableRuntimeCommitReceipt {
            durable,
            publication: RuntimePublicationEffect::Incremental(output_deltas),
        })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Keep explicit semantic and durability inputs at this boundary."
    )]
    pub(crate) fn commit_prepared_mixed_residual_durable<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        prepared: PreparedRuntimeRevisionTransition,
        client_relation_mutations: Vec<DurableRelationMutation>,
        client_model_delta: DurableModelDelta,
        client_semantic_revision: kernel_types::SemanticRevision,
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let mut durable_descriptor = prepared
            .durable_descriptor_from_candidate362(transaction_id, registry)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let (_realized_semantic_revision, realized_relation_mutations) =
            match &durable_descriptor.change {
                DurableRevisionChange::MixedRevision {
                    semantic_revision,
                    relation_mutations,
                    ..
                } => (*semantic_revision, relation_mutations.clone()),
                _ => {
                    return Err(DurableRuntimeCommitError::PrepareDurability(
                        DurabilityError::Protocol {
                            offset: 0,
                            reason: "mixed residual publication requires mixed revision change",
                        },
                    ));
                }
            };
        durable_descriptor.intent = DurableTransactionIntent::mixed_revision_residual(
            durable_descriptor.source_revision,
            prepared.candidate.revision(),
            client_semantic_revision,
            client_relation_mutations,
            client_model_delta,
            realized_relation_mutations,
            registry,
        )
        .map_err(DurabilityError::Encode)
        .map_err(DurableRuntimeCommitError::PrepareDurability)?
        .with_client_guard_digest(client_guard_digest)
        .with_causal_observations(prepared.descriptor().causal_observations().iter().map(
            |coordinate| {
                durable_causal_observation(
                    coordinate,
                    prepared
                        .descriptor()
                        .causal_observation_exact_value(coordinate),
                    prepared
                        .descriptor()
                        .causal_observation_preservation_rule(coordinate),
                )
            },
        ))
        .with_causal_observation_groups(
            prepared
                .descriptor()
                .causal_observation_groups()
                .iter()
                .filter_map(durable_causal_observation_group),
        )
        .with_relational_causal_observations(
            prepared
                .descriptor()
                .relational_causal_observations()
                .iter()
                .map(durable_relational_causal_observation),
        );
        durable_descriptor.physical_transition = Some(prepared.durable_physical_transition187()?);
        let expected_causal = (
            durable_descriptor.intent.clone(),
            durable_descriptor.change.clone(),
            durable_descriptor.idempotency_epoch,
        );
        let durable_prepare = durability
            .prepare_deferred_owned(durable_descriptor)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let history_receipt =
            prepare_history_receipt(
                durability, durable_prepare, &prepared,
                expected_causal.0, expected_causal.1, expected_causal.2,
            )?;
        let prepared = prepared.bind_committed_history_effect(
            durable_prepare.revision_effect_id().0,
            registry,
            history_receipt,
        )?;
        let sealed = prepared.seal(self)?;
        let durable = match durability.durably_commit(durable_prepare) {
            Ok(durable) => durable,
            Err(error) => {
                sealed.require_recovery();
                return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
            }
        };
        if let Err(error) = admit_committed_root_receipt400(
            durable_prepare,
            durable,
            sealed.target_revision(),
            sealed.candidate.physical.revision(),
        ) {
            sealed.require_recovery();
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
        }
        let output_deltas = sealed.publish();
        Ok(DurableRuntimeCommitReceipt {
            durable,
            publication: RuntimePublicationEffect::Incremental(output_deltas),
        })
    }

    fn commit_coherent_resolution_durable<D: RevisionDurability, I>(
        &self,
        transaction_id: ClientTransactionId,
        resolution: PreparedCoherentResolutionTransition<I>,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.commit_prepared_durable(transaction_id, resolution.prepared, registry, durability)
    }

    pub(crate) fn commit_multi_parent_resolution_prepared_durable<D: RevisionDurability>(
        &self,
        transaction_id: ClientTransactionId,
        prepared: PreparedRuntimeRevisionTransition,
        causal_parents: Vec<RevisionId>,
        registry: &kernel_semantics::SemanticRegistry,
        durability: &mut D,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        let mut durable_descriptor = prepared
            .descriptor()
            .durable_resolution_descriptor(
                prepared.candidate.revision(),
                transaction_id,
                causal_parents,
                registry,
            )
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        durable_descriptor.physical_transition = Some(prepared.durable_physical_transition187()?);
        let expected_causal = (
            durable_descriptor.intent.clone(),
            durable_descriptor.change.clone(),
            durable_descriptor.idempotency_epoch,
        );
        let durable_prepare = durability
            .prepare_deferred_owned(durable_descriptor)
            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let history_receipt =
            prepare_history_receipt(
                durability, durable_prepare, &prepared,
                expected_causal.0, expected_causal.1, expected_causal.2,
            )?;
        let prepared = prepared.bind_committed_history_effect(
            durable_prepare.revision_effect_id().0,
            registry,
            history_receipt,
        )?;
        let sealed = prepared.seal(self)?;
        let durable = match durability.durably_commit(durable_prepare) {
            Ok(durable) => durable,
            Err(error) => {
                sealed.require_recovery();
                return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
            }
        };
        if let Err(error) = admit_committed_root_receipt400(
            durable_prepare,
            durable,
            sealed.target_revision(),
            sealed.candidate.physical.revision(),
        ) {
            sealed.require_recovery();
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
        }
        let output_deltas = sealed.publish();
        Ok(DurableRuntimeCommitReceipt {
            durable,
            publication: RuntimePublicationEffect::Incremental(output_deltas),
        })
    }

    fn checkpoint_durable(
        &self,
        durability: &mut DurableRevisionStore,
    ) -> Result<DurableGenerationReceipt, DurableRuntimeCheckpointError> {
        let mut state = self
            .root
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        let RuntimeRevisionCellState::Serving(live) = &*state else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into());
        };
        if durability.durable_head() != live.revision.id() {
            return Err(PhysicalExecutionError::DurableHeadMismatch.into());
        }
        let materialization_specs = live.durable_materialization_specs();
        let physical_artifact_specs = live.durable_physical_artifact_specs();
        let artifact_cores = live.durable_artifact_cores()?;
        let image = live.durable_physical_checkpoint188()?;
        let causal = live.durable_causal_checkpoint416(&image, durability.semantic_registry())?;
        let publication = if let Some(causal) = &causal {
            durability.rotate_checkpoint_with_causal_output416(
                live.revision(), &materialization_specs, &physical_artifact_specs,
                &artifact_cores, &image, causal,
            )
        } else {
            durability.rotate_checkpoint_with_exact_physical188(
                live.revision(), &materialization_specs, &physical_artifact_specs,
                &artifact_cores, &image,
            )
        };
        match publication {
            Ok(receipt) => Ok(receipt),
            Err(error) => {
                if durability.requires_recovery() {
                    *state = RuntimeRevisionCellState::RecoveryRequired;
                    Err(DurableRuntimeCheckpointError::DurabilityUncertain(error))
                } else {
                    Err(DurableRuntimeCheckpointError::Durability(error))
                }
            }
        }
    }

}
