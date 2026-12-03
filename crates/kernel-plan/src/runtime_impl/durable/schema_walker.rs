#[cfg(test)]
pub(crate) fn source_native_residual_rows408(
    physical: &crate::DirectRelationRoot,
    delta: &RelationDelta,
    target: RevisionId,
) -> Result<Vec<kernel_query::Row>, PhysicalExecutionError> {
    let receipt = physical.occurrence().derive_exact_occurrence_effect(target, delta)?;
    if !receipt.certifies(physical.occurrence(), target, delta) {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    source_native_residual_rows_from_positions410(physical, delta, receipt.removed_positions())
}

pub(crate) fn source_native_residual_rows_with_advance410(
    pinned: crate::direct_relation_root::RootPinnedRelationEpoch<'_>,
    delta: &RelationDelta,
    target: RevisionId,
    receipt: &kernel_query::RelationBaseDeltaAdvance,
) -> Result<Vec<kernel_query::Row>, PhysicalExecutionError> {
    pinned.certify_receipt(target, delta, receipt)?;
    if receipt.inserted_handles().len() != delta.inserted.len() {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    source_native_residual_rows_from_positions410(
        pinned.source(), delta, receipt.removed_positions(),
    )
}

fn source_native_residual_rows_from_positions410(
    physical: &crate::DirectRelationRoot,
    delta: &RelationDelta,
    removed_positions: &[usize],
) -> Result<Vec<kernel_query::Row>, PhysicalExecutionError> {
    if removed_positions.len() != delta.removed.len() {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    let expected_len = physical
        .logical_row_count()
        .checked_sub(removed_positions.len())
        .and_then(|remaining| remaining.checked_add(delta.inserted.len()))
        .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
    let mut output = Vec::with_capacity(expected_len);
    let mut rank = 0usize;
    let mut removed = removed_positions.iter().copied().peekable();
    physical.visit_logical_rows(&mut |row| {
        if removed.peek().copied() == Some(rank) {
            removed.next();
        } else {
            output.push(row.to_vec());
        }
        rank = rank.checked_add(1).ok_or(
            kernel_query::RelQueryError::InconsistentIncrementalDelta,
        )?;
        Ok(())
    })?;
    if removed.next().is_some() || rank != physical.logical_row_count() {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    output.extend(delta.inserted.iter().cloned());
    if output.len() != expected_len {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    Ok(output)
}

impl DurableRuntime {
    /// Test-only one-shot adapter over the prepared field publication path.
    #[cfg(test)]
    pub(crate) fn commit_schema_aware_field_intent(
        &self,
        transaction_id: ClientTransactionId,
        request: &SchemaAwareFieldTransitionRequest<'_>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if let Some(target_revision) = self.check_mixed_client_retry(
            transaction_id,
            request.formation_semantic_revision,
            &[],
            request.client_model_delta,
            request.client_guard_digest,
            request.formation_revision,
        )? {
            return Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision });
        }
        let prepared = self.prepare_schema_aware_field_publication(request, &BTreeSet::new())?;
        self.commit_prepared_schema_aware_publication(transaction_id, &prepared)
    }

    /// Prepares one exact field-only client intent for the exact current head. Field-value
    /// transport, causal certification and publication-authority transport share the same
    /// retained-epoch traversal. Carrier/lifecycle effects remain fail-closed.
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    pub fn prepare_schema_aware_field_publication(
        &self,
        request: &SchemaAwareFieldTransitionRequest<'_>,
        source_field_writes: &BTreeSet<(SemanticId, SemanticId)>,
    ) -> Result<PreparedSchemaAwarePublication, DurableRuntimeCommitError> {
        if !model_delta_is_field_only(request.client_model_delta) {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }
        if request.guard_observation.is_none() {
            return self.prepare_schema_aware_publication(
                request.formation_revision,
                request.formation_semantic_revision,
                &[],
                request.client_model_delta,
                &BTreeSet::new(),
                source_field_writes,
                request.client_guard_digest,
            );
        }
        if request
            .guard_observation
            .is_some_and(|guard| guard.source_revision() != request.formation_revision)
        {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }

        let head_snapshot = self.snapshot()?;
        let head_revision = head_snapshot.revision().id();
        if request.formation_revision > head_revision {
            return Err(
                DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: request.formation_revision,
                },
            );
        }
        let historical = head_snapshot.root().historical.clone();
        let retained_cache_epochs = historical
            .retained_schema_epochs
            .iter()
            .map(|(_, epoch)| epoch.clone())
            .collect::<Vec<_>>();
        let retained_epochs = historical
            .retained_schema_epochs
            .iter()
            .filter_map(|(_, epoch)| {
                (epoch.source_revision >= request.formation_revision
                    && epoch.target_revision <= head_revision)
                    .then_some(epoch.clone())
            })
            .collect::<Vec<_>>();
        let mut context = retained_epochs
            .first().map_or_else(|| head_snapshot.revision().semantic_context().clone(), |epoch| epoch.source_context.as_ref().clone());
        if context.revision() != request.formation_semantic_revision {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }
        drop(head_snapshot);
        self.prune_verified_schema_epoch_cache(&retained_cache_epochs);

        let mut realized = request.client_model_delta.clone();
        let mut field_writes = source_field_writes.clone();
        let guard_coordinates = request
            .guard_observation
            .map(|guard| guard.coordinates().iter().cloned().collect::<BTreeSet<_>>())
            .unwrap_or_default();
        if guard_coordinates
            .iter()
            .any(|coordinate| !matches!(coordinate, RuntimeHistoryCoordinate::Field { .. }))
        {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }

        let mut segment_source = request.formation_revision;
        let mut formation_seal: Option<SchemaEpochFormationSeal> = None;
        for epoch in retained_epochs {
            if epoch.source_context.as_ref() != &context {
                return Err(DurableRuntimeCommitError::Runtime(
                    PhysicalExecutionError::InvalidRevisionTransition,
                ));
            }

            let transport = self.verified_retained_schema_epoch_transport(&epoch, &context)?;
            let updates = realized
                .fields
                .iter()
                .map(|patch| (patch.field, patch.owner, patch.value.clone()))
                .collect::<Vec<_>>();
            let (target_updates, _boundary_inputs) = transport
                .transport_field_updates_from_root_exact(epoch.source_nonrelation.view().fields, &updates)
                .map_err(DurableRuntimeCommitError::MigrationTransport)?;

            let source_dependencies = if formation_seal.is_none() {
                guard_coordinates.clone()
            } else {
                BTreeSet::new()
            };
            certify_retained_epoch_field_segment(
                segment_source,
                &epoch.index,
                &realized,
                &source_dependencies,
                formation_seal.is_some(),
                epoch.source_revision,
            )?;
            if formation_seal.is_none() {
                formation_seal = Some(SchemaEpochFormationSeal {
                    formation_revision: request.formation_revision,
                    boundary_revision: epoch.source_revision,
                    semantic_revision: request.formation_semantic_revision,
                });
            }

            let mut fields_by_relation = BTreeMap::<SemanticId, BTreeSet<SemanticId>>::new();
            for (relation, field) in field_writes {
                fields_by_relation
                    .entry(relation)
                    .or_default()
                    .insert(field);
            }
            let mut next_field_writes = BTreeSet::new();
            for (relation, fields) in fields_by_relation {
                for target in transport
                    .transport_relation_write_footprint_exact(relation, &fields)
                    .map_err(DurableRuntimeCommitError::MigrationTransport)?
                {
                    next_field_writes.extend(
                        target
                            .target_columns
                            .into_iter()
                            .map(|field| (target.target_relation, field)),
                    );
                }
            }
            field_writes = next_field_writes;
            realized = DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields {
                fields: target_updates
                    .into_iter()
                    .map(
                        |(field, owner, value)| kernel_durability::DurableFieldPatch {
                            field,
                            owner,
                            value,
                        },
                    )
                    .collect(),
                ..Default::default()
            });
            context = transport.target().clone();
            segment_source = epoch.target_revision;
        }

        if formation_seal.is_some() {
            let snapshot = self.snapshot()?;
            let writes = realized.fields.iter().map(|patch| {
                (
                    RuntimeHistoryCoordinate::Field {
                        field: patch.field,
                        owner: patch.owner,
                    },
                    patch.value.clone(),
                )
            });
            match snapshot
                .certify_retroactive_exact_writes_against_causal_observations(
                    segment_source,
                    writes,
                )
                .map_err(|error| match error {
                    RuntimeHistoricalSnapshotError::Durability(error) => {
                        DurableRuntimeCommitError::PrepareDurability(error)
                    }
                    RuntimeHistoricalSnapshotError::Runtime(error) => {
                        DurableRuntimeCommitError::Runtime(error)
                    }
                    RuntimeHistoricalSnapshotError::Unavailable { revision } => {
                        DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision }
                    }
                    _ => DurableRuntimeCommitError::Runtime(
                        PhysicalExecutionError::InvalidRevisionTransition,
                    ),
                })? {
                RuntimeTransitionRebaseOutcome::Certified(_) => {}
                RuntimeTransitionRebaseOutcome::Conflict(conflict) => {
                    return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
                        conflict,
                    ));
                }
            }
        }

        let rebase_certificate = match self
            .certify_transition_rebase(segment_source, &[], Some(&realized), None)
            .map_err(|error| match error {
                RuntimeHistoricalSnapshotError::Durability(error) => {
                    DurableRuntimeCommitError::PrepareDurability(error)
                }
                RuntimeHistoricalSnapshotError::Runtime(error) => {
                    DurableRuntimeCommitError::Runtime(error)
                }
                RuntimeHistoricalSnapshotError::Unavailable { revision } => {
                    DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision }
                }
                _ => DurableRuntimeCommitError::Runtime(
                    PhysicalExecutionError::InvalidRevisionTransition,
                ),
            })? {
            RuntimeTransitionRebaseOutcome::Certified(certificate) => certificate,
            RuntimeTransitionRebaseOutcome::Conflict(conflict) => {
                return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
                    conflict,
                ));
            }
        };

        let final_snapshot = self.snapshot()?;
        if final_snapshot.revision().id() != head_revision
            || final_snapshot.revision().semantic_context() != &context
        {
            return Err(
                DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: head_revision,
                },
            );
        }
        let publication_guard = formation_seal
            .is_none()
            .then(|| {
                RuntimeGuardObservationFootprint::new(segment_source, guard_coordinates.clone())
            })
            .flatten();

        Ok(PreparedSchemaAwarePublication {
            formation_revision: request.formation_revision,
            formation_semantic_revision: request.formation_semantic_revision,
            authorized_head_revision: head_revision,
            intervening_effect_count: rebase_certificate.intervening_effect_count,
            relation_writes: BTreeSet::new(),
            field_writes,
            relation_authorizations: BTreeMap::new(),
            model_authority: model_authority_footprint(
                final_snapshot.revision().state(),
                &realized,
            ),
            client_guard_digest: request.client_guard_digest,
            source_model_delta: request.client_model_delta.clone(),
            current_model_delta: realized,
            publication_guard,
            source_mutations: Vec::new(),
            current_mutations: Vec::new(),
        })
    }
}

fn certify_formation_guard_at_boundary(
    source_revision: RevisionId,
    epoch: &RuntimeRetainedEpochIndex,
    boundary_fields: &kernel_model::ModelFields,
    proposed: &DurableModelDelta,
    observation: &RuntimeGuardObservationFootprint,
    boundary_revision: RevisionId,
) -> Result<(), DurableRuntimeCommitError> {
    let proposed_fields = proposed
        .fields
        .iter()
        .map(|patch| ((patch.owner, patch.field), patch.value.clone()))
        .collect::<BTreeMap<_, _>>();
    let candidate_value = |owner: kernel_types::EntityId, field: SemanticId| {
        proposed_fields
            .get(&(owner, field))
            .cloned()
            .unwrap_or_else(|| boundary_fields.get(&(field, owner)).cloned())
    };
    let mut blocked = BTreeSet::new();
    let mut effects = BTreeSet::new();

    for coordinate in observation.coordinates() {
        let field_coordinate = match coordinate {
            RuntimeHistoryCoordinate::Field { field, owner }
            | RuntimeHistoryCoordinate::ObjectField { field, owner, .. } => {
                Some((*owner, *field))
            }
            _ => None,
        };
        let exact = observation.exact_value(coordinate);
        let rule = observation.preservation_rule(coordinate);
        if let Some((owner, field)) = field_coordinate
            && (exact.is_some() || rule.is_some())
        {
            let candidate = candidate_value(owner, field);
            let exact_preserved = exact.is_some_and(|expected| candidate.as_ref() == Some(expected));
            let predicate_preserved = rule.is_some_and(|predicate| {
                candidate.as_ref().is_some_and(|value| {
                    kernel_validation::semantic_rule_matches(predicate, value).unwrap_or(false)
                })
            });
            if exact_preserved || predicate_preserved {
                continue;
            }
            blocked.insert(coordinate.clone());
            effects.extend(
                epoch
                    .actions_after(source_revision, coordinate)
                    .into_iter()
                    .map(|action| action.effect_id),
            );
            continue;
        }
        if let Some(indexed) = epoch.first_action_after(source_revision, coordinate) {
            blocked.insert(coordinate.clone());
            effects.insert(indexed.effect_id);
        }
    }

    for group in observation.joint_groups() {
        let mut candidate = BTreeMap::new();
        for field in group.observed_fields.keys() {
            if let Some(value) = candidate_value(group.owner, *field) {
                candidate.insert(*field, value);
            }
        }
        if !kernel_validation::semantic_rule_matches_fields(&group.predicate, &candidate)
            .unwrap_or(false)
        {
            for field in group.observed_fields.keys() {
                let coordinate = RuntimeHistoryCoordinate::Field {
                    field: *field,
                    owner: group.owner,
                };
                blocked.insert(coordinate.clone());
                effects.extend(
                    epoch
                        .actions_after(source_revision, &coordinate)
                        .into_iter()
                        .map(|action| action.effect_id),
                );
            }
        }
    }

    if blocked.is_empty() {
        return Ok(());
    }
    Err(DurableRuntimeCommitError::GuardDependencyConflict(
        RuntimeTransitionRebaseConflict {
            source_revision,
            current_revision: boundary_revision,
            conflicting_effects: effects.into_iter().collect(),
            coordination_effects: Vec::new(),
            coordinates: blocked.into_iter().collect(),
            opaque_effects: Vec::new(),
        },
    ))
}

fn model_authority_footprint(
    source: &kernel_model::DatabaseState,
    delta: &DurableModelDelta,
) -> RuntimeModelAuthorityFootprint {
    let mut footprint = RuntimeModelAuthorityFootprint::default();
    for patch in &delta.carriers {
        if source.model.carriers.contains_key(&patch.carrier) != patch.target_present {
            footprint.carrier_presence.insert(patch.carrier);
        }
        footprint
            .carrier_members
            .extend(patch.inserted.iter().chain(&patch.removed).map(|entity| (patch.carrier, *entity)));
    }
    footprint
        .lifecycle_entities
        .extend(delta.lifecycle_entities_inserted.iter().chain(&delta.lifecycle_entities_removed).copied());
    footprint
        .lifecycle_roots
        .extend(delta.lifecycle_roots_inserted.iter().chain(&delta.lifecycle_roots_removed).copied());
    for patch in &delta.lifecycle_keeps_alive {
        if source.lifecycle.keeps_alive.contains_key(&patch.parent) != patch.target_present {
            footprint.keeps_alive_presence.insert(patch.parent);
        }
        footprint.keeps_alive_edges.extend(
            patch.inserted.iter().chain(&patch.removed).map(|child| (patch.parent, *child)),
        );
    }
    footprint
}

fn model_delta_is_field_only(delta: &DurableModelDelta) -> bool {
    delta.carriers.is_empty()
        && delta.lifecycle_entities_inserted.is_empty()
        && delta.lifecycle_entities_removed.is_empty()
        && delta.lifecycle_roots_inserted.is_empty()
        && delta.lifecycle_roots_removed.is_empty()
        && delta.lifecycle_keeps_alive.is_empty()
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn certify_retained_epoch_field_segment(
    source_revision: RevisionId,
    epoch: &RuntimeRetainedEpochIndex,
    proposed: &DurableModelDelta,
    dependencies: &BTreeSet<RuntimeHistoryCoordinate>,
    enforce_causal_observations: bool,
    current_revision: RevisionId,
) -> Result<(), DurableRuntimeCommitError> {
    if epoch
        .lineage_floor
        .is_some_and(|floor| source_revision < floor)
    {
        return Err(
            DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: source_revision,
            },
        );
    }
    let proposed_coordinates = proposed
        .fields
        .iter()
        .map(|patch| RuntimeHistoryCoordinate::Field {
            field: patch.field,
            owner: patch.owner,
        })
        .collect::<BTreeSet<_>>();

    if enforce_causal_observations {
        let mut effects = BTreeSet::new();
        let mut blocked = BTreeSet::new();
        let proposed_fields = proposed
            .fields
            .iter()
            .map(|patch| ((patch.owner, patch.field), patch.value.clone()))
            .collect::<BTreeMap<_, _>>();
        let mut joint_groups = BTreeMap::<(u128, u32), RuntimeJointCausalObservationGroup>::new();
        for patch in &proposed.fields {
            let coordinate = RuntimeHistoryCoordinate::Field {
                field: patch.field,
                owner: patch.owner,
            };
            for observation in epoch.observations_after(source_revision, &coordinate) {
                let exact_preserved = patch.value.as_ref().is_some_and(|proposed| {
                    observation
                        .exact_value
                        .as_ref()
                        .is_some_and(|observed| observed == proposed)
                });
                let predicate_preserved = patch.value.as_ref().is_some_and(|proposed| {
                    observation.preservation_rule.as_ref().is_some_and(|rule| {
                        kernel_validation::semantic_rule_matches(rule, proposed).unwrap_or(false)
                    })
                });
                let has_scalar_certificate =
                    observation.exact_value.is_some() || observation.preservation_rule.is_some();
                if (has_scalar_certificate && !exact_preserved && !predicate_preserved)
                    || (!has_scalar_certificate && observation.joint_group_ids.is_empty())
                {
                    effects.insert(observation.effect_id);
                    blocked.insert(coordinate.clone());
                }
                for &group_id in &observation.joint_group_ids {
                    if let Some(group) =
                        epoch.joint_observation_group(observation.effect_id, group_id)
                    {
                        joint_groups
                            .entry((observation.effect_id, group_id))
                            .or_insert_with(|| group.clone());
                    }
                }
            }
        }
        for ((effect_id, _), group) in joint_groups {
            if !joint_causal_observation_preserved(&group, &proposed_fields) {
                effects.insert(effect_id);
                for field in group.observed_fields.keys() {
                    if proposed_fields.contains_key(&(group.owner, *field)) {
                        blocked.insert(RuntimeHistoryCoordinate::Field {
                            field: *field,
                            owner: group.owner,
                        });
                    }
                }
            }
        }
        if !effects.is_empty() {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
                RuntimeTransitionRebaseConflict {
                    source_revision,
                    current_revision,
                    conflicting_effects: Vec::new(),
                    coordination_effects: effects.into_iter().collect(),
                    coordinates: blocked.into_iter().collect(),
                    opaque_effects: Vec::new(),
                },
            ));
        }
    }

    for coordinate in &proposed_coordinates {
        if let Some(indexed) = epoch.first_action_after(source_revision, coordinate) {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
                RuntimeTransitionRebaseConflict {
                    source_revision,
                    current_revision,
                    conflicting_effects: vec![indexed.effect_id],
                    coordination_effects: Vec::new(),
                    coordinates: vec![coordinate.clone()],
                    opaque_effects: Vec::new(),
                },
            ));
        }
    }
    for coordinate in dependencies {
        if let Some(indexed) = epoch.first_action_after(source_revision, coordinate) {
            return Err(DurableRuntimeCommitError::GuardDependencyConflict(
                RuntimeTransitionRebaseConflict {
                    source_revision,
                    current_revision,
                    conflicting_effects: vec![indexed.effect_id],
                    coordination_effects: Vec::new(),
                    coordinates: vec![coordinate.clone()],
                    opaque_effects: Vec::new(),
                },
            ));
        }
    }
    Ok(())
}

fn non_field_model_delta(delta: &DurableModelDelta) -> DurableModelDelta {
    DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields {
        carriers: delta.carriers.clone(),
        lifecycle_entities_inserted: (delta.lifecycle_entities_inserted.clone()).into(),
        lifecycle_entities_removed: (delta.lifecycle_entities_removed.clone()).into(),
        lifecycle_roots_inserted: (delta.lifecycle_roots_inserted.clone()).into(),
        lifecycle_roots_removed: (delta.lifecycle_roots_removed.clone()).into(),
        lifecycle_keeps_alive: delta.lifecycle_keeps_alive.clone(),
        ..Default::default()
    })
}

fn certify_retained_epoch_model_coordinate_segment(
    source_revision: RevisionId,
    epoch: &RuntimeRetainedEpochIndex,
    semantic_context: &kernel_schema::SemanticContext,
    proposed: &DurableModelDelta,
    current_revision: RevisionId,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), DurableRuntimeCommitError> {
    let proposed = non_field_model_delta(proposed);
    if proposed == DurableModelDelta::default() {
        return Ok(());
    }
    let footprint = proposed_transition_footprint(
        source_revision,
        semantic_context,
        &[],
        Some(&proposed),
        None,
        registry,
    )
    .map_err(|error| match error {
        RuntimeHistoricalSnapshotError::Durability(error) => {
            DurableRuntimeCommitError::PrepareDurability(error)
        }
        RuntimeHistoricalSnapshotError::Runtime(error) => DurableRuntimeCommitError::Runtime(error),
        RuntimeHistoricalSnapshotError::Unavailable { revision } => {
            DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision }
        }
        _ => DurableRuntimeCommitError::Runtime(
            PhysicalExecutionError::InvalidRevisionTransition,
        ),
    })?;
    let mut conflicting_effects = BTreeSet::new();
    let mut coordination_effects = BTreeSet::new();
    let mut coordinates = BTreeSet::new();
    for (coordinate, proposed_action) in &footprint.writes {
        for observation in epoch.observations_after(source_revision, coordinate) {
            coordination_effects.insert(observation.effect_id);
            coordinates.insert(coordinate.clone());
        }
        for indexed in epoch.actions_after(source_revision, coordinate) {
            let left = BTreeMap::from([((), proposed_action.clone())]);
            let right = BTreeMap::from([((), indexed.action.clone())]);
            match kernel_change::infer_write_action_law(&left, &right) {
                kernel_change::PairRewriteLaw::StrongCommute
                | kernel_change::PairRewriteLaw::SameIdempotentIntent => {}
                kernel_change::PairRewriteLaw::Unknown => {
                    coordination_effects.insert(indexed.effect_id);
                    coordinates.insert(coordinate.clone());
                }
                kernel_change::PairRewriteLaw::DefiniteIntentConflict => {
                    conflicting_effects.insert(indexed.effect_id);
                    coordinates.insert(coordinate.clone());
                }
            }
        }
    }
    if !conflicting_effects.is_empty() || !coordination_effects.is_empty() {
        return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
            RuntimeTransitionRebaseConflict {
                source_revision,
                current_revision,
                conflicting_effects: conflicting_effects.into_iter().collect(),
                coordination_effects: coordination_effects.into_iter().collect(),
                coordinates: coordinates.into_iter().collect(),
                opaque_effects: Vec::new(),
            },
        ));
    }
    Ok(())
}

// Numeric-only client admission is permitted only for an unambiguous revision
// within the exact retained epoch authority. Full source-context admission is
// preferable and remains independent of this compatibility gate.
fn unique_numeric_schema_source<'a>(
    requested: kernel_types::SchemaRevisionId,
    head: &'a kernel_schema::SemanticContext,
    retained: impl IntoIterator<Item = &'a kernel_schema::SemanticContext>,
) -> bool {
    let mut unique = (head.schema.revision == requested).then_some(head);
    for candidate in retained {
        if candidate.schema.revision != requested {
            continue;
        }
        if unique.is_some_and(|source| source != candidate) {
            return false;
        }
        unique = Some(candidate);
    }
    true
}

#[cfg(test)]
mod numeric_source_tests {
    use super::*;

    #[test]
    fn rejects_equal_revision_numbers_with_distinct_semantic_contracts() {
        let original = kernel_schema::SemanticContext {
            schema: kernel_schema::Schema::new(kernel_types::SchemaRevisionId::new(11)),
            environment: kernel_schema::SemanticEnvironment::new(
                kernel_types::SemanticEnvId::new(12),
            ),
        };
        let mut changed = original.clone();
        changed.environment = kernel_schema::SemanticEnvironment::new(
            kernel_types::SemanticEnvId::new(13),
        );
        assert!(!unique_numeric_schema_source(
            original.schema.revision,
            &changed,
            [&original],
        ));
        assert!(unique_numeric_schema_source(
            original.schema.revision,
            &original,
            [&original],
        ));
        assert!(unique_numeric_schema_source(
            kernel_types::SchemaRevisionId::new(99),
            &original,
            [&changed],
        ));
    }
}

impl DurableRuntime {
    /// Compiles retained migration lineage into one current-world schema bridge.
    ///
    /// The bridge is certificate-only: it never reconstructs the historical source
    /// database state. `None` means retained lineage cannot prove a path from the
    /// requested source schema revision to the authoritative head.
    fn prune_verified_schema_epoch_cache(&self, epochs: &[Arc<RuntimeRetainedSchemaEpoch>]) {
        let retained = epochs
            .iter()
            .map(|epoch| epoch.source_context.revision())
            .collect::<BTreeSet<_>>();
        let mut cache = self
            .schema_bridge_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let before = cache.verified_epochs.len();
        cache
            .verified_epochs
            .retain(|revision, _| retained.contains(revision));
        if cache.verified_epochs.len() != before {
            cache.bridges.clear();
        }
    }

    fn cached_current_schema_bridge(
        &self,
        source_schema_revision: kernel_types::SchemaRevisionId,
        target_context: &kernel_schema::SemanticContext,
        authority: &Arc<()>,
        expected_source: Option<&kernel_schema::SemanticContext>,
    ) -> Option<CurrentSchemaBridge> {
        let mut cache = self
            .schema_bridge_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        cache.retarget(target_context);
        cache.bind_bridge_authority(authority);
        let cached = cache
            .bridges
            .get(&source_schema_revision)
            .filter(|bridge| {
                bridge.source_context().schema.revision == source_schema_revision
                    && bridge.target_context() == target_context
                    && expected_source.is_none_or(|source| bridge.source_context() == source)
            })
            .cloned();
        if cached.is_some() {
            cache.chain_cache_hits = cache.chain_cache_hits.saturating_add(1);
        } else {
            cache.bridges.remove(&source_schema_revision);
        }
        cached
    }

    fn verified_retained_schema_epoch_transport(
        &self,
        epoch: &RuntimeRetainedSchemaEpoch,
        source_context: &kernel_schema::SemanticContext,
    ) -> Result<Arc<kernel_transport::SchemaMigrationTransport>, DurableRuntimeCommitError> {
        let cache_key = source_context.revision();
        // Certification is a cold schema-lineage operation. Keep the cache lock across the
        // native verify so concurrent admissions cannot stampede the same missing epoch and
        // manufacture several equivalent certificates before one wins insertion. Hot callers
        // only clone the already interned Arc.
        let mut cache = self
            .schema_bridge_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let cached = cache
            .verified_epochs
            .get(&cache_key)
            .filter(|entry| {
                entry.source_context == *source_context && entry.program == epoch.program
            })
            .map(|entry| Arc::clone(&entry.transport));
        if let Some(transport) = cached {
            cache.epoch_cache_hits = cache.epoch_cache_hits.saturating_add(1);
            return Ok(transport);
        }

        let transport = Arc::new(
            epoch
                .program
                .verify(source_context, &self.registry)
                .map_err(DurableRuntimeCommitError::MigrationTransport)?,
        );
        cache.epoch_verification_builds = cache.epoch_verification_builds.saturating_add(1);
        cache.verified_epochs.insert(
            cache_key,
            CachedVerifiedSchemaEpoch {
                source_context: source_context.clone(),
                program: epoch.program.clone(),
                transport: Arc::clone(&transport),
            },
        );
        Ok(transport)
    }

    fn cache_current_schema_bridge(
        &self,
        source_schema_revision: kernel_types::SchemaRevisionId,
        target_context: &kernel_schema::SemanticContext,
        bridge: CurrentSchemaBridge,
        authority: &Arc<()>,
    ) -> CurrentSchemaBridge {
        let mut cache = self
            .schema_bridge_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        cache.retarget(target_context);
        cache.bind_bridge_authority(authority);
        cache.chain_builds = cache.chain_builds.saturating_add(1);
        cache.bridges.insert(source_schema_revision, bridge.clone());
        bridge
    }

    /// Resolves a current-world bridge for one fully identified immutable client language.
    /// Equal numeric schema revisions are insufficient to certify source identity.
    pub fn current_schema_bridge_from_context(
        &self,
        source_context: &kernel_schema::SemanticContext,
    ) -> Result<Option<CurrentSchemaBridge>, DurableRuntimeCommitError> {
        self.current_schema_bridge_for_source(source_context.schema.revision, Some(source_context))
    }

    pub fn current_schema_bridge(
        &self,
        source_schema_revision: kernel_types::SchemaRevisionId,
    ) -> Result<Option<CurrentSchemaBridge>, DurableRuntimeCommitError> {
        self.current_schema_bridge_for_source(source_schema_revision, None)
    }

    fn current_schema_bridge_for_source(
        &self,
        source_schema_revision: kernel_types::SchemaRevisionId,
        expected_source: Option<&kernel_schema::SemanticContext>,
    ) -> Result<Option<CurrentSchemaBridge>, DurableRuntimeCommitError> {
        let head = self.snapshot()?;
        let target_context = head.revision().semantic_context().clone();
        let authority = Arc::clone(&head.root().historical.retained_epoch_authority);
        if expected_source.is_none()
            && !unique_numeric_schema_source(
                source_schema_revision,
                &target_context,
                head.root()
                    .historical
                    .retained_schema_epochs
                    .iter()
                    .map(|(_, epoch)| epoch.source_context.as_ref()),
            )
        {
            return Ok(None);
        }
        if target_context.schema.revision == source_schema_revision
            && expected_source.is_none_or(|source| source == &target_context)
        {
            return Ok(CurrentSchemaBridge::new(
                target_context.clone(),
                target_context,
                Vec::new(),
            ));
        }

        // A cache hit is certified by the exact retained-proof incarnation of this
        // atomic runtime snapshot. Avoid cloning/pruning retained history on the hot path.
        if let Some(bridge) = self.cached_current_schema_bridge(
            source_schema_revision,
            &target_context,
            &authority,
            expected_source,
        ) {
            return Ok(Some(bridge));
        }

        let epochs = head
            .root()
            .historical
            .retained_schema_epochs
            .iter()
            .map(|(_, epoch)| epoch.clone())
            .collect::<Vec<_>>();
        drop(head);
        self.prune_verified_schema_epoch_cache(&epochs);
        let Some(start) = epochs
            .iter()
            .position(|epoch| {
                epoch.source_context.schema.revision == source_schema_revision
                    && expected_source.is_none_or(|source| source == epoch.source_context.as_ref())
            })
        else {
            return Ok(None);
        };
        let source_context = epochs[start].source_context.as_ref().clone();

        let mut context = source_context.clone();
        let mut steps = Vec::new();
        for epoch in epochs.into_iter().skip(start) {
            if epoch.source_context.as_ref() != &context {
                return Ok(None);
            }
            let transport = self.verified_retained_schema_epoch_transport(&epoch, &context)?;
            let bridge = kernel_transport::SchemaBridge::from_shared_verified_transport(transport);
            context = bridge.target().clone();
            steps.push(bridge);
            if context == target_context {
                // Cold verification deliberately released the initial root. Re-seal in O(1)
                // against the exact retained-proof incarnation before publishing this chain.
                // Any schema-epoch insertion/release or recovery changes the authority Arc.
                let final_snapshot = self.snapshot()?;
                let live_authority = &final_snapshot.root().historical.retained_epoch_authority;
                if final_snapshot.revision().semantic_context() != &target_context
                    || !Arc::ptr_eq(live_authority, &authority)
                {
                    return Ok(None);
                }
                drop(final_snapshot);

                let Some(current) = CurrentSchemaBridge::new(
                    source_context,
                    target_context.clone(),
                    steps,
                ) else {
                    return Ok(None);
                };
                return Ok(Some(self.cache_current_schema_bridge(
                    source_schema_revision,
                    &target_context,
                    current,
                    &authority,
                )));
            }
        }
        Ok(None)
    }

    /// Resolves the semantic formation world for a stale intent from retained epoch authority
    /// without reconstructing/materializing the historical database revision.
    pub fn schema_aware_formation_context_witness(
        &self,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
    ) -> Result<SchemaAwareFormationContextWitness, DurableRuntimeCommitError> {
        let head_snapshot = self.snapshot()?;
        let head_revision = head_snapshot.revision().id();
        if formation_revision > head_revision {
            return Err(
                DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: formation_revision,
                },
            );
        }
        let retained_epochs = head_snapshot
            .root()
            .historical
            .retained_schema_epochs
            .iter()
            .filter_map(|(_, epoch)| {
                (epoch.source_revision >= formation_revision
                    && epoch.target_revision <= head_revision)
                    .then_some(epoch.clone())
            })
            .collect::<Vec<_>>();
        let context = retained_epochs.first().map_or_else(
            || head_snapshot.revision().semantic_context().clone(),
            |epoch| epoch.source_context.as_ref().clone(),
        );
        if context.revision() != formation_semantic_revision {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }
        Ok(SchemaAwareFormationContextWitness {
            formation_revision,
            authorized_head_revision: head_revision,
            semantic_context: context,
            retained_epochs,
        })
    }

    fn certify_formation_relational_observations_at_boundary(
        &self,
        observations: &[RuntimeRelationalCausalObservation],
        boundary_revision: RevisionId,
        context: &kernel_schema::SemanticContext,
        index: &RuntimeRetainedEpochIndex,
    ) -> Result<(), DurableRuntimeCommitError> {
        certify_relational_capsules_against_history511(
            observations, boundary_revision, context, &self.registry,
            |source, boundary, relations| index.relation_deltas_between(source, boundary, relations),
            |revision| index.exact_effect_at(revision),
        )
    }

    /// Prepares one exact relation-data intent for the exact current head. Data transport,
    /// conflict certification and required publication authority are derived in one retained-epoch
    /// traversal. Grants are never transported; only the effect's required authority footprint is.
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    #[allow(
        clippy::too_many_arguments,
        reason = "Keep formation identity, mixed effect and authority footprint explicit at the kernel boundary."
    )]
    pub fn prepare_schema_aware_publication(
        &self,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        source_model_delta: &DurableModelDelta,
        source_relation_writes: &BTreeSet<SemanticId>,
        source_field_writes: &BTreeSet<(SemanticId, SemanticId)>,
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
    ) -> Result<PreparedSchemaAwarePublication, DurableRuntimeCommitError> {
        self.prepare_schema_aware_publication_with_formation_proof(
            formation_revision,
            formation_semantic_revision,
            mutations,
            source_model_delta,
            source_relation_writes,
            source_field_writes,
            client_guard_digest,
            None,
            &[],
        )
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Keep formation identity, exact effect and formation proof inputs explicit at the kernel boundary."
    )]
    pub fn prepare_schema_aware_publication_with_formation_proof(
        &self,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        source_model_delta: &DurableModelDelta,
        source_relation_writes: &BTreeSet<SemanticId>,
        source_field_writes: &BTreeSet<(SemanticId, SemanticId)>,
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        guard_observation: Option<&RuntimeGuardObservationFootprint>,
        relational_observations: &[RuntimeRelationalCausalObservation],
    ) -> Result<PreparedSchemaAwarePublication, DurableRuntimeCommitError> {
        let witness = self.schema_aware_formation_context_witness(
            formation_revision,
            formation_semantic_revision,
        )?;
        self.prepare_schema_aware_publication_with_witness_and_formation_proof(
            &witness,
            mutations,
            source_model_delta,
            source_relation_writes,
            source_field_writes,
            client_guard_digest,
            guard_observation,
            relational_observations,
        )
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    #[allow(
        clippy::too_many_arguments,
        reason = "Keep formation witness, mixed effect and authority footprint explicit at the kernel boundary."
    )]
    pub fn prepare_schema_aware_publication_with_witness(
        &self,
        witness: &SchemaAwareFormationContextWitness,
        mutations: &[RevisionRelationMutation<'_>],
        source_model_delta: &DurableModelDelta,
        source_relation_writes: &BTreeSet<SemanticId>,
        source_field_writes: &BTreeSet<(SemanticId, SemanticId)>,
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
    ) -> Result<PreparedSchemaAwarePublication, DurableRuntimeCommitError> {
        self.prepare_schema_aware_publication_with_witness_and_formation_proof(
            witness,
            mutations,
            source_model_delta,
            source_relation_writes,
            source_field_writes,
            client_guard_digest,
            None,
            &[],
        )
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    #[allow(
        clippy::too_many_arguments,
        reason = "Keep formation witness, mixed effect, authority footprint and proof material explicit at the kernel boundary."
    )]
    pub fn prepare_schema_aware_publication_with_witness_and_formation_proof(
        &self,
        witness: &SchemaAwareFormationContextWitness,
        mutations: &[RevisionRelationMutation<'_>],
        source_model_delta: &DurableModelDelta,
        source_relation_writes: &BTreeSet<SemanticId>,
        source_field_writes: &BTreeSet<(SemanticId, SemanticId)>,
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        guard_observation: Option<&RuntimeGuardObservationFootprint>,
        relational_observations: &[RuntimeRelationalCausalObservation],
    ) -> Result<PreparedSchemaAwarePublication, DurableRuntimeCommitError> {
        let formation_revision = witness.formation_revision;
        let formation_semantic_revision = witness.semantic_context.revision();
        if guard_observation
            .is_some_and(|observation| observation.source_revision() != formation_revision)
            || relational_observations.iter().any(|observation| {
                observation.observed_revision != formation_revision
                    || observation.capsule.revision() != formation_revision
            })
        {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }
        if (mutations.is_empty() && source_model_delta == &DurableModelDelta::default())
            || mutations
                .iter()
                .any(|mutation| !mutation.object_field_writes.is_empty())
        {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }

        let head_snapshot = self.snapshot()?;
        let head_revision = head_snapshot.revision().id();
        if formation_revision > head_revision || witness.authorized_head_revision != head_revision {
            return Err(
                DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: formation_revision,
                },
            );
        }
        let retained_cache_epochs = head_snapshot
            .root()
            .historical
            .retained_schema_epochs
            .iter()
            .map(|(_, epoch)| epoch.clone())
            .collect::<Vec<_>>();
        let retained_epochs = witness.retained_epochs.clone();
        let mut context = witness.semantic_context.clone();
        if context.revision() != formation_semantic_revision {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }
        drop(head_snapshot);
        self.prune_verified_schema_epoch_cache(&retained_cache_epochs);

        let source_mutations = mutations
            .iter()
            .map(|mutation| {
                (
                    mutation.relation,
                    mutation.delta.clone(),
                    mutation.authorization,
                )
            })
            .collect::<Vec<_>>();
        let mut realized = source_mutations.clone();
        let mut realized_model_delta = source_model_delta.clone();
        let mut relation_writes = source_relation_writes.clone();
        let mut field_writes = source_field_writes.clone();
        let mut relation_authorizations = mutations
            .iter()
            .filter(|mutation| mutation.authorization != kernel_durability::DurableRelationAuthorization::default())
            .map(|mutation| (mutation.relation, mutation.authorization))
            .collect::<BTreeMap<_, _>>();
        let mut segment_source = formation_revision;
        let mut crossed_schema_boundary = false;

        for epoch in retained_epochs {
            if epoch.source_context.as_ref() != &context {
                return Err(DurableRuntimeCommitError::Runtime(
                    PhysicalExecutionError::InvalidRevisionTransition,
                ));
            }
            if !crossed_schema_boundary {
                if let Some(observation) = guard_observation {
                    certify_formation_guard_at_boundary(
                        formation_revision,
                        &epoch.index,
                        epoch.source_nonrelation.view().fields,
                        &realized_model_delta,
                        observation,
                        epoch.source_revision,
                    )?;
                }
                self.certify_formation_relational_observations_at_boundary(
                    relational_observations,
                    epoch.source_revision,
                    &context,
                    &epoch.index,
                )?;
            }
            let refs = realized
                .iter()
                .map(
                    |(relation, delta, authorization)| RevisionRelationMutation {
                        relation: *relation,
                        delta,
                        object_field_writes: &[],
                        authorization: *authorization,
                    },
                )
                .collect::<Vec<_>>();
            certify_retained_epoch_relation_segment(
                segment_source,
                &epoch.index,
                &context,
                &refs,
                epoch.source_revision,
                &self.registry,
            )?;
            if realized_model_delta != DurableModelDelta::default() {
                certify_retained_epoch_field_segment(
                    segment_source,
                    &epoch.index,
                    &realized_model_delta,
                    &BTreeSet::new(),
                    crossed_schema_boundary,
                    epoch.source_revision,
                )?;
                certify_retained_epoch_model_coordinate_segment(
                    segment_source,
                    &epoch.index,
                    &context,
                    &realized_model_delta,
                    epoch.source_revision,
                    &self.registry,
                )?;
            }

            let transport = self.verified_retained_schema_epoch_transport(&epoch, &context)?;

            if realized_model_delta != DurableModelDelta::default() {
                let non_fields = non_field_model_delta(&realized_model_delta);
                let updates = realized_model_delta
                    .fields
                    .iter()
                    .map(|patch| (patch.field, patch.owner, patch.value.clone()))
                    .collect::<Vec<_>>();
                let (target_updates, _boundary_inputs) = transport
                    .transport_field_updates_from_root_exact(epoch.source_nonrelation.view().fields, &updates)
                    .map_err(DurableRuntimeCommitError::MigrationTransport)?;
                realized_model_delta = DurableModelDelta::from_parts(kernel_durability::DurableModelDeltaFields {
                    fields: target_updates
                        .into_iter()
                        .map(
                            |(field, owner, value)| kernel_durability::DurableFieldPatch {
                                field,
                                owner,
                                value,
                            },
                        )
                        .collect(),
                    ..non_fields.into_parts()
                });
            }

            let mut next_realized = Vec::<(
                SemanticId,
                RelationDelta,
                kernel_durability::DurableRelationAuthorization,
            )>::new();
            let mut targets = BTreeSet::new();
            for (relation, delta, authorization) in &realized {
                let action_preserved = !(authorization.object_create
                    || authorization.object_delete
                    || authorization.relationship_attach
                    || authorization.relationship_detach
                    || authorization.relationship_move)
                    || matches!(
                        transport.relation_slice(*relation),
                        Some(kernel_transport::MigrationRelationSlice::Passthrough { relation: target })
                            if target == *relation
                    );
                if !action_preserved {
                    return Err(DurableRuntimeCommitError::MigrationTransport(
                        kernel_transport::TransportError::UnrepresentableSourceRelationEffect(
                            *relation,
                        ),
                    ));
                }
                for (target_relation, target_delta) in transport
                    .transport_relation_delta_exact(*relation, delta, &self.registry)
                    .map_err(DurableRuntimeCommitError::MigrationTransport)?
                {
                    if !targets.insert(target_relation) {
                        return Err(DurableRuntimeCommitError::Runtime(
                            PhysicalExecutionError::InvalidRevisionTransition,
                        ));
                    }
                    let preserves_actions = target_relation == *relation && action_preserved;
                    let target_authorization = kernel_durability::DurableRelationAuthorization {
                        relation_write: authorization.relation_write,
                        object_create: preserves_actions && authorization.object_create,
                        object_delete: preserves_actions && authorization.object_delete,
                        relationship_attach: preserves_actions && authorization.relationship_attach,
                        relationship_detach: preserves_actions && authorization.relationship_detach,
                        relationship_move: preserves_actions && authorization.relationship_move,
                    };
                    next_realized.push((target_relation, target_delta, target_authorization));
                }
            }

            let mut next_relation_writes = BTreeSet::new();
            for relation in relation_writes {
                next_relation_writes.extend(
                    transport
                        .transport_relation_write_targets_exact(relation)
                        .map_err(DurableRuntimeCommitError::MigrationTransport)?,
                );
            }
            let mut fields_by_relation = BTreeMap::<SemanticId, BTreeSet<SemanticId>>::new();
            for (relation, field) in field_writes {
                fields_by_relation
                    .entry(relation)
                    .or_default()
                    .insert(field);
            }
            let mut next_field_writes = BTreeSet::new();
            for (relation, fields) in fields_by_relation {
                for target in transport
                    .transport_relation_write_footprint_exact(relation, &fields)
                    .map_err(DurableRuntimeCommitError::MigrationTransport)?
                {
                    next_field_writes.extend(
                        target
                            .target_columns
                            .into_iter()
                            .map(|field| (target.target_relation, field)),
                    );
                }
            }
            let mut next_authorizations =
                BTreeMap::<SemanticId, kernel_durability::DurableRelationAuthorization>::new();
            for (relation, authorization) in relation_authorizations {
                for target_relation in transport
                    .transport_relation_write_targets_exact(relation)
                    .map_err(DurableRuntimeCommitError::MigrationTransport)?
                {
                    let target = next_authorizations.entry(target_relation).or_default();
                    target.relation_write |= authorization.relation_write;
                }
                let has_action = authorization.object_create
                    || authorization.object_delete
                    || authorization.relationship_attach
                    || authorization.relationship_detach
                    || authorization.relationship_move;
                if has_action {
                    match transport.relation_slice(relation) {
                        Some(kernel_transport::MigrationRelationSlice::Passthrough {
                            relation: target,
                        }) if target == relation => {
                            let target = next_authorizations.entry(target).or_default();
                            target.object_create |= authorization.object_create;
                            target.object_delete |= authorization.object_delete;
                            target.relationship_attach |= authorization.relationship_attach;
                            target.relationship_detach |= authorization.relationship_detach;
                            target.relationship_move |= authorization.relationship_move;
                        }
                        _ => {
                            return Err(DurableRuntimeCommitError::MigrationTransport(
                                kernel_transport::TransportError::UnrepresentableSourceRelationEffect(
                                    relation,
                                ),
                            ));
                        }
                    }
                }
            }

            realized = next_realized;
            relation_writes = next_relation_writes;
            field_writes = next_field_writes;
            relation_authorizations = next_authorizations;
            context = epoch.program.target().clone();
            segment_source = epoch.target_revision;
            crossed_schema_boundary = true;
        }

        if !crossed_schema_boundary
            && (guard_observation.is_some() || !relational_observations.is_empty())
        {
            return Err(
                DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: formation_revision,
                },
            );
        }

        if crossed_schema_boundary && !realized.is_empty() {
            let pinned = self.snapshot()?;
            if pinned.revision().id() != head_revision
                || pinned.revision().semantic_context() != &context
            {
                return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: head_revision,
                });
            }
            for (relation, delta, _) in &mut realized {
                *delta = Self::schema_aware_relation_residual_on_root609(
                    &pinned, *relation, delta,
                )?;
            }
        }

        if crossed_schema_boundary && realized_model_delta != DurableModelDelta::default() {
            let snapshot = self.snapshot()?;
            let footprint = proposed_transition_footprint(
                segment_source,
                &context,
                &[],
                Some(&realized_model_delta),
                None,
                &self.registry,
            )
            .map_err(|_| {
                DurableRuntimeCommitError::Runtime(
                    PhysicalExecutionError::InvalidRevisionTransition,
                )
            })?;
            let field_values = realized_model_delta
                .fields
                .iter()
                .map(|patch| ((patch.field, patch.owner), patch.value.clone()))
                .collect::<BTreeMap<_, _>>();
            let writes = footprint.writes.keys().cloned().map(|coordinate| {
                let value = match &coordinate {
                    RuntimeHistoryCoordinate::Field { field, owner } => {
                        field_values.get(&(*field, *owner)).cloned().flatten()
                    }
                    _ => None,
                };
                (coordinate, value)
            });
            match snapshot
                .certify_retroactive_exact_writes_against_causal_observations(
                    segment_source,
                    writes,
                )
                .map_err(|error| match error {
                    RuntimeHistoricalSnapshotError::Durability(error) => {
                        DurableRuntimeCommitError::PrepareDurability(error)
                    }
                    RuntimeHistoricalSnapshotError::Runtime(error) => {
                        DurableRuntimeCommitError::Runtime(error)
                    }
                    RuntimeHistoricalSnapshotError::Unavailable { revision } => {
                        DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision }
                    }
                    _ => DurableRuntimeCommitError::Runtime(
                        PhysicalExecutionError::InvalidRevisionTransition,
                    ),
                })?
            {
                RuntimeTransitionRebaseOutcome::Certified(_) => {}
                RuntimeTransitionRebaseOutcome::Conflict(conflict) => {
                    return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
                        conflict,
                    ));
                }
            }
        }

        for (relation, delta, _) in &realized {
            self.validate_relation_delta_at(segment_source, *relation, delta)
                .map_err(|error| match error {
                    RuntimeHistoricalSnapshotError::Durability(error) => {
                        DurableRuntimeCommitError::PrepareDurability(error)
                    }
                    RuntimeHistoricalSnapshotError::Runtime(error) => {
                        DurableRuntimeCommitError::Runtime(error)
                    }
                    RuntimeHistoricalSnapshotError::Unavailable { revision } => {
                        DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision }
                    }
                    _ => DurableRuntimeCommitError::Runtime(
                        PhysicalExecutionError::InvalidRevisionTransition,
                    ),
                })?;
        }
        let current_refs = realized
            .iter()
            .map(
                |(relation, delta, authorization)| RevisionRelationMutation {
                    relation: *relation,
                    delta,
                    object_field_writes: &[],
                    authorization: *authorization,
                },
            )
            .collect::<Vec<_>>();
        let rebase_certificate = match self
            .certify_transition_rebase(
                segment_source,
                &current_refs,
                (realized_model_delta != DurableModelDelta::default())
                    .then_some(&realized_model_delta),
                None,
            )
            .map_err(|error| match error {
                RuntimeHistoricalSnapshotError::Durability(error) => {
                    DurableRuntimeCommitError::PrepareDurability(error)
                }
                RuntimeHistoricalSnapshotError::Runtime(error) => {
                    DurableRuntimeCommitError::Runtime(error)
                }
                RuntimeHistoricalSnapshotError::Unavailable { revision } => {
                    DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision }
                }
                _ => DurableRuntimeCommitError::Runtime(
                    PhysicalExecutionError::InvalidRevisionTransition,
                ),
            })? {
            RuntimeTransitionRebaseOutcome::Certified(certificate) => certificate,
            RuntimeTransitionRebaseOutcome::Conflict(conflict) => {
                return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
                    conflict,
                ));
            }
        };

        let final_snapshot = self.snapshot()?;
        if final_snapshot.revision().id() != head_revision
            || final_snapshot.revision().semantic_context() != &context
        {
            return Err(
                DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: head_revision,
                },
            );
        }

        Ok(PreparedSchemaAwarePublication {
            formation_revision,
            formation_semantic_revision,
            authorized_head_revision: head_revision,
            intervening_effect_count: rebase_certificate.intervening_effect_count,
            relation_writes,
            field_writes,
            relation_authorizations,
            model_authority: model_authority_footprint(
                final_snapshot.revision().state(),
                &realized_model_delta,
            ),
            client_guard_digest,
            source_model_delta: source_model_delta.clone(),
            current_model_delta: realized_model_delta,
            publication_guard: None,
            source_mutations,
            current_mutations: realized,
        })
    }

    /// Reconciles a verified relation intent against the exact source-issued Γ/B1 root.
    /// Set support removes only already-satisfied class actions; Bag FIFO deltas
    /// remain intact. No historical row mirror or alternate publication path is used.
    fn schema_aware_relation_residual_on_root609(
        snapshot: &RuntimeRevisionSnapshot,
        relation: SemanticId,
        delta: &RelationDelta,
    ) -> Result<RelationDelta, DurableRuntimeCommitError> {
        let witness = snapshot.relation_base_witness(relation).ok_or(
            DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            ),
        )?;
        let layout = snapshot.root().relation_layout(relation).ok_or(
            DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            ),
        )?;
        let source = snapshot.root().physical_direct_root()
            .read_relation_epoch320(relation, layout)
            .map_err(DurableRuntimeCommitError::Runtime)?;
        witness
            .residualize_delta_against_support(delta, |position| {
                witness.occurrence_handle_at_position(position)
                    .and_then(|handle| source.source_row_for_handle356(handle))
            })
            .map_err(PhysicalExecutionError::from)
            .map_err(DurableRuntimeCommitError::Runtime)
    }

    /// Publishes a previously prepared schema-aware effect. No migration is re-walked here: the
    /// prepared artifact is valid only while its exact authorized HEAD remains current.
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    pub(crate) fn seal_satisfied_prepared_on_exact_root607(
        &self,
        transaction_id: ClientTransactionId,
        snapshot: &RuntimeRevisionSnapshot,
        intent: DurableClientIntent,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.seal_satisfied_prepared_on_exact_root_with_checkpoint608(
            transaction_id, snapshot, intent, || {},
        )
    }

    #[cfg(test)]
    pub(crate) fn cont608_both_seal_locks_held_for_test(&self) -> bool {
        self.durability.try_lock().is_err() && self.cell.root.try_write().is_err()
    }

    pub(crate) fn seal_satisfied_prepared_on_exact_root_with_checkpoint608<F: FnOnce()>(
        &self,
        transaction_id: ClientTransactionId,
        snapshot: &RuntimeRevisionSnapshot,
        intent: DurableClientIntent,
        checkpoint: F,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let mut durability = self.durability.lock().map_err(|_| {
            let _ = self.cell.force_recovery_required();
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        if let Some(committed) = durability.transaction_intent(transaction_id) {
            if committed.same_sealed_intent(&intent) {
                return Ok(DurableRuntimeCommitOutcome::AlreadyCommitted {
                    target_revision: committed.target_revision(),
                });
            }
            return Err(DurableRuntimeCommitError::TransactionIdConflict {
                transaction_id,
                committed_target: committed.target_revision(),
                requested_target: snapshot.revision().id(),
            });
        }
        let pinned = self.cell.root.read().map_err(|_| {
            DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::RuntimePublicationPoisoned,
            )
        })?;
        let RuntimeRevisionCellState::Serving(current) = &*pinned else {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::RuntimeRecoveryRequired,
            ));
        };
        if !Arc::ptr_eq(current, &snapshot.root)
            || current.root_identity != snapshot.root().root_identity
            || durability.durable_head() != snapshot.revision().id()
        {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: snapshot.revision().id(),
            });
        }
        checkpoint();
        let seal = durability
            .durably_seal_satisfied_client_intent(transaction_id, intent)
            .map_err(DurableRuntimeCommitError::CommitDurabilityUncertain)?;
        Ok(match seal {
            kernel_durability::DurableSatisfiedIntentSealOutcome::Sealed { revision } => {
                DurableRuntimeCommitOutcome::AlreadySatisfied {
                    target_revision: revision,
                }
            }
            kernel_durability::DurableSatisfiedIntentSealOutcome::AlreadySealed { revision } => {
                DurableRuntimeCommitOutcome::AlreadyCommitted {
                    target_revision: revision,
                }
            }
        })
    }

    pub fn commit_prepared_schema_aware_publication(
        &self,
        transaction_id: ClientTransactionId,
        prepared: &PreparedSchemaAwarePublication,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let source_refs = prepared
            .source_mutations
            .iter()
            .map(
                |(relation, delta, authorization)| RevisionRelationMutation {
                    relation: *relation,
                    delta,
                    object_field_writes: &[],
                    authorization: *authorization,
                },
            )
            .collect::<Vec<_>>();
        if !prepared.source_model_delta.is_empty() || !prepared.current_model_delta.is_empty() {
            if let Some(target_revision) = self.check_mixed_client_retry(
                transaction_id,
                prepared.formation_semantic_revision,
                &source_refs,
                &prepared.source_model_delta,
                prepared.client_guard_digest,
                prepared.formation_revision,
            )? {
                return Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision });
            }
            let snapshot = self.snapshot()?;
            if snapshot.revision().id() != prepared.authorized_head_revision {
                return Err(
                    DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                        revision: prepared.authorized_head_revision,
                    },
                );
            }
            let current = snapshot.revision().clone();
            let mut residuals = Vec::new();
            for (relation, delta, authorization) in &prepared.current_mutations {
                let residual = Self::schema_aware_relation_residual_on_root609(
                    &snapshot, *relation, delta,
                )?;
                if !residual.is_empty() {
                    residuals.push((*relation, residual, *authorization));
                }
            }
            let _pinned = snapshot.root()
                .admitted_relation_reader409(residuals.iter().map(|(relation, _, _)| *relation))
                .map_err(DurableRuntimeCommitError::Runtime)?;
            let mut target_state = current.state().clone();
            prepared.current_model_delta.apply_to_nonrelation(target_state.non_relation_mut());
            let realized_model_delta = DurableModelDelta::between_nonrelation(
                current.non_relation_view(), target_state.non_relation_view());
            if residuals.is_empty() && realized_model_delta == DurableModelDelta::default() {
                if let Some(guard) = prepared.publication_guard.as_ref() {
                    match snapshot
                        .certify_read_dependencies_stable(guard)
                        .map_err(|error| match error {
                            RuntimeHistoricalSnapshotError::Runtime(error) => {
                                DurableRuntimeCommitError::Runtime(error)
                            }
                            RuntimeHistoricalSnapshotError::Durability(error) => {
                                DurableRuntimeCommitError::PrepareDurability(error)
                            }
                            _ => DurableRuntimeCommitError::Runtime(
                                PhysicalExecutionError::InvalidRevisionTransition,
                            ),
                        })? {
                        RuntimeTransitionRebaseOutcome::Certified(_) => {}
                        RuntimeTransitionRebaseOutcome::Conflict(conflict) => {
                            return Err(DurableRuntimeCommitError::GuardDependencyConflict(
                                conflict,
                            ));
                        }
                    }
                }
                let durable_client_mutations =
                    Self::canonical_durable_relation_mutations(&source_refs)?;
                return self.seal_satisfied_prepared_on_exact_root607(
                    transaction_id,
                    &snapshot,
                    DurableClientIntent::MixedRevision {
                        semantic_revision: prepared.formation_semantic_revision,
                        relation_mutations: durable_client_mutations.into(),
                        model_delta: prepared.source_model_delta.clone(),
                        guard_digest: prepared.client_guard_digest,
                    },
                );
            }
            let next_epoch = current.id().raw().checked_add(1).map(RevisionId::new).ok_or(
                DurableRuntimeCommitError::Runtime(
                    PhysicalExecutionError::InvalidRevisionTransition,
                ),
            )?;
            let mut source_receipts410 = SourceIssuedSchemaReceipts410 {
                source_root: Arc::clone(&snapshot.root().physical),
                source_identity: snapshot.root().root_identity,
                transitions: BTreeMap::new(),
            };
            for (relation, delta, _) in &residuals {
                let pinned = snapshot.root().physical.pin_relation_epoch307(*relation)
                    .map_err(DurableRuntimeCommitError::Runtime)?;
                let physical = pinned.source();
                let advance = pinned.derive_receipt320(next_epoch, delta, &self.registry)
                    .map_err(DurableRuntimeCommitError::Runtime)?;
                let removed_physical = advance.removed_handles().iter().map(|handle| {
                    physical.locations_map().get(handle).copied().ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(*relation),
                    )
                }).collect::<Result<Vec<_>, _>>()
                    .map_err(DurableRuntimeCommitError::Runtime)?;
                let rows = source_native_residual_rows_with_advance410(
                    pinned, delta, next_epoch, &advance,
                ).map_err(DurableRuntimeCommitError::Runtime)?;
                target_state.model.relations.insert(*relation, rows);
                source_receipts410.transitions.insert(*relation, SourceBoundOccurrenceIntent {
                    advance,
                    removed_physical,
                });
            }
            drop(snapshot);
            let target_revision = next_epoch;
            let target = kernel_revision::Revision::build(
                target_revision,
                current.semantic_context(),
                &self.registry,
                target_state,
            )
            .map_err(|_| {
                DurableRuntimeCommitError::Runtime(
                    PhysicalExecutionError::InvalidRevisionTransition,
                )
            })?;
            let realized_refs = residuals
                .iter()
                .map(
                    |(relation, delta, authorization)| RevisionRelationMutation {
                        relation: *relation,
                        delta,
                        object_field_writes: &[],
                        authorization: *authorization,
                    },
                )
                .collect::<Vec<_>>();
            return self
                .commit_mixed_revision_residual_guarded_with_client_semantics_and_dependencies(
                    transaction_id,
                    &MixedRevisionTransitionRequest {
                        source_revision: current.id(),
                        target_revision: &target,
                        mutations: &realized_refs,
                        model_delta: &realized_model_delta,
                        certified_transition: None,
                        registry: &self.registry,
                    },
                    &source_refs,
                    &prepared.source_model_delta,
                    prepared.formation_semantic_revision,
                    prepared.client_guard_digest,
                    prepared.publication_guard.as_ref(),
                    &[],
                    Some(&source_receipts410),
                );
        }
        let durable_client_mutations = Self::canonical_durable_relation_mutations(&source_refs)?;
        let requested_target = RevisionId::new(
            prepared.authorized_head_revision.raw().saturating_add(1),
        );
        if let Some(target_revision) = self.check_relation_data_retry(
            transaction_id,
            prepared.formation_semantic_revision,
            durable_client_mutations.clone(),
            prepared.client_guard_digest,
            requested_target,
        )? {
            return Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision });
        }
        let head_snapshot = self.snapshot()?;
        let head_revision = head_snapshot.revision().id();
        if head_revision != prepared.authorized_head_revision {
            return Err(
                DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: prepared.authorized_head_revision,
                },
            );
        }
        let current = head_snapshot.revision().clone();
        let mut residuals = Vec::new();
        for (relation, delta, authorization) in &prepared.current_mutations {
            let residual = Self::schema_aware_relation_residual_on_root609(
                &head_snapshot, *relation, delta,
            )?;
            if !residual.is_empty() {
                residuals.push((*relation, residual, *authorization));
            }
        }
        let realized_refs = residuals
            .iter()
            .map(
                |(relation, delta, authorization)| RevisionRelationMutation {
                    relation: *relation,
                    delta,
                    object_field_writes: &[],
                    authorization: *authorization,
                },
            )
            .collect::<Vec<_>>();
        if realized_refs.is_empty() {
            return self.seal_satisfied_prepared_on_exact_root607(
                transaction_id,
                &head_snapshot,
                DurableClientIntent::RelationData {
                    semantic_revision: prepared.formation_semantic_revision,
                    relation_mutations: durable_client_mutations.into(),
                    guard_digest: prepared.client_guard_digest,
                    retention805: None,
                },
            );
        }
        drop(head_snapshot);
        let target_revision = current
            .id()
            .raw()
            .checked_add(1)
            .map(RevisionId::new)
            .ok_or(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ))?;
        self.commit_derived_relation_data_residual_guarded_with_client_semantics(
            transaction_id,
            &DerivedRelationTransitionRequest {
                source_revision: current.id(),
                target_revision,
                mutations: &realized_refs,
            },
            &source_refs,
            prepared.formation_semantic_revision,
            prepared.client_guard_digest,
        )
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn certify_retained_epoch_relation_segment(
    source_revision: RevisionId,
    epoch: &RuntimeRetainedEpochIndex,
    semantic_context: &kernel_schema::SemanticContext,
    proposed: &[RevisionRelationMutation<'_>],
    current_revision: RevisionId,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), DurableRuntimeCommitError> {
    if epoch
        .lineage_floor
        .is_some_and(|floor| source_revision < floor)
    {
        return Err(
            DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: source_revision,
            },
        );
    }
    for mutation in proposed {
        let support = epoch.support_at(source_revision, mutation.relation).ok_or(
            DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: source_revision,
            },
        )?;
        if support.result_type() != &mutation.delta.result_type {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition,
            ));
        }
        support
            .validate_exact_delta(mutation.delta, registry)
            .map_err(PhysicalExecutionError::from)?;
    }

    let footprint = proposed_transition_footprint(
        source_revision,
        semantic_context,
        proposed,
        None,
        None,
        registry,
    )
    .map_err(|error| match error {
        RuntimeHistoricalSnapshotError::Runtime(error) => DurableRuntimeCommitError::Runtime(error),
        RuntimeHistoricalSnapshotError::Durability(error) => {
            DurableRuntimeCommitError::PrepareDurability(error)
        }
        RuntimeHistoricalSnapshotError::Unavailable { revision } => {
            DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision }
        }
        _ => DurableRuntimeCommitError::Runtime(PhysicalExecutionError::InvalidRevisionTransition),
    })?;
    let mut conflicting_effects = BTreeSet::new();
    let mut coordination_effects = BTreeSet::new();
    let mut coordinates = BTreeSet::new();
    for (coordinate, proposed_action) in &footprint.writes {
        for indexed in epoch.actions_after(source_revision, coordinate) {
            let left = BTreeMap::from([((), proposed_action.clone())]);
            let right = BTreeMap::from([((), indexed.action.clone())]);
            match kernel_change::infer_write_action_law(&left, &right) {
                kernel_change::PairRewriteLaw::StrongCommute
                | kernel_change::PairRewriteLaw::SameIdempotentIntent => {}
                kernel_change::PairRewriteLaw::DefiniteIntentConflict => {
                    conflicting_effects.insert(indexed.effect_id);
                    coordinates.insert(coordinate.clone());
                }
                kernel_change::PairRewriteLaw::Unknown => {
                    coordination_effects.insert(indexed.effect_id);
                    coordinates.insert(coordinate.clone());
                }
            }
        }
    }
    if !conflicting_effects.is_empty() || !coordination_effects.is_empty() {
        return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
            RuntimeTransitionRebaseConflict {
                source_revision,
                current_revision,
                conflicting_effects: conflicting_effects.into_iter().collect(),
                coordination_effects: coordination_effects.into_iter().collect(),
                coordinates: coordinates.into_iter().collect(),
                opaque_effects: Vec::new(),
            },
        ));
    }

    let mut relation_deltas = BTreeMap::<SemanticId, RelationDelta>::new();
    for mutation in proposed {
        match relation_deltas.entry(mutation.relation) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(mutation.delta.clone());
            }
            std::collections::btree_map::Entry::Occupied(mut entry) => {
                if entry.get().result_type != mutation.delta.result_type {
                    return Err(DurableRuntimeCommitError::Runtime(
                        PhysicalExecutionError::InvalidRevisionTransition,
                    ));
                }
                entry
                    .get_mut()
                    .inserted
                    .extend(mutation.delta.inserted.clone());
                entry
                    .get_mut()
                    .removed
                    .extend(mutation.delta.removed.clone());
            }
        }
    }
    let mut relational_observations = BTreeMap::new();
    for relation in relation_deltas.keys() {
        for (observation_ref, capsule) in
            epoch.relational_observations_after(source_revision, *relation)
        {
            relational_observations
                .entry(observation_ref)
                .or_insert(capsule);
        }
    }
    let observation_entries = relational_observations.into_iter().collect::<Vec<_>>();
    let capsules = observation_entries
        .iter()
        .map(|(_, capsule)| *capsule)
        .collect::<Vec<_>>();
    let impacts = RelCausalCapsule::impact_many_relation_deltas(
        &capsules,
        &relation_deltas,
        semantic_context,
        registry,
    )
    .map_err(PhysicalExecutionError::from)?;
    let mut relational_coordination = BTreeSet::new();
    for ((observation_ref, _), impact) in observation_entries.into_iter().zip(impacts) {
        if impact == Impact::Changed {
            relational_coordination.insert(observation_ref.effect_id);
        }
    }
    if !relational_coordination.is_empty() {
        return Err(DurableRuntimeCommitError::SchemaAwareTransitionConflict(
            RuntimeTransitionRebaseConflict {
                source_revision,
                current_revision,
                conflicting_effects: Vec::new(),
                coordination_effects: relational_coordination.into_iter().collect(),
                coordinates: Vec::new(),
                opaque_effects: Vec::new(),
            },
        ));
    }
    Ok(())
}

fn certify_relational_capsules_against_history511(
    observations: &[RuntimeRelationalCausalObservation],
    boundary_revision: RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    relation_deltas_between: impl FnOnce(RevisionId, RevisionId, &BTreeSet<SemanticId>)
        -> Option<BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>>,
    exact_effect_at: impl Fn(RevisionId) -> Option<u128>,
) -> Result<(), DurableRuntimeCommitError> {
    certify_relational_capsules_against_history_with_charge_i0015(
        observations, boundary_revision, context, registry, relation_deltas_between, exact_effect_at, false,
    ).map(|_| ())
}

fn certify_relational_capsules_against_history_with_charge_i0015(
    observations: &[RuntimeRelationalCausalObservation],
    boundary_revision: RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    relation_deltas_between: impl FnOnce(RevisionId, RevisionId, &BTreeSet<SemanticId>)
        -> Option<BTreeMap<RevisionId, BTreeMap<SemanticId, RelationDelta>>>,
    exact_effect_at: impl Fn(RevisionId) -> Option<u128>,
    reference_history_certified: bool,
) -> Result<AdmissionCost1098, DurableRuntimeCommitError> {
    let Some(first) = observations.first() else { return Ok(AdmissionCost1098::default()); };
    let observed_revision = first.observed_revision;
    let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: observed_revision };
    if observed_revision > boundary_revision { return Err(unavailable()); }
    let mut capsules = observations.iter().map(|observation| observation.capsule.clone()).collect::<Vec<_>>();
    let source_sets = capsules.iter().map(RelCausalCapsule::source_relations).collect::<Vec<_>>();
    let mut all_sources = source_sets.iter().flat_map(|relations| relations.iter().copied()).collect::<BTreeSet<_>>();
    let mut frames = Vec::new_in(cfmd_allocator::MetadataAllocation);
    let mut offsets = Vec::new_in(cfmd_allocator::MetadataAllocation);
    for observation in observations {
        if observation.observed_revision != observed_revision { return Err(unavailable()); }
        let has_frame = observed_revision < boundary_revision && !observation.intent_prefix.is_empty()
            && migration_stale_prefix_admitted_i0017(observation, &context.schema, reference_history_certified);
        let offset = if observation.capsule.revision() == observed_revision { 0 }
            else if has_frame {
                let steps = u64::try_from(observation.intent_prefix.segments_oldest_first().len()).map_err(|_| unavailable())?;
                if observed_revision.raw().checked_add(steps).map(RevisionId::new) != Some(observation.capsule.revision()) { return Err(unavailable()); }
                steps
            } else { return Err(unavailable()); };
        offsets.push(offset);
        let frame = has_frame.then(|| MigrationPrefixClassFrameI0015::new(observation, context, registry)).transpose()?;
        if let Some(frame) = &frame { all_sources.extend(frame.classes.iter().map(|(relation, _)| *relation)); }
        frames.push(frame);
    }
    let deltas_by_revision = relation_deltas_between(observed_revision, boundary_revision, &all_sources).ok_or_else(unavailable)?;
    for (target_revision, deltas) in deltas_by_revision {
        let effect_id = exact_effect_at(target_revision).ok_or(
            DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: target_revision })?;
        let conflict = || DurableRuntimeCommitError::GuardDependencyConflict(RuntimeTransitionRebaseConflict {
            source_revision: observed_revision, current_revision: boundary_revision,
            conflicting_effects: Vec::new(), coordination_effects: vec![effect_id], coordinates: Vec::new(), opaque_effects: Vec::new(),
        });
        for (index, capsule) in capsules.iter_mut().enumerate() {
            if let Some(frame) = &mut frames[index] {
                if frame.conflicts(&deltas, context, registry)? { return Err(conflict()); }
            }
            if !source_sets[index].iter().any(|relation| deltas.contains_key(relation)) { continue; }
            let filtered;
            let relevant = if deltas.keys().all(|relation| source_sets[index].contains(relation)) { &deltas } else {
                filtered = deltas.iter().filter(|(relation, _)| source_sets[index].contains(relation))
                    .map(|(relation, delta)| (*relation, delta.clone())).collect::<BTreeMap<_, _>>();
                &filtered
            };
            match capsule.impact_relation_deltas(relevant, context, registry).map_err(PhysicalExecutionError::from)? {
                Impact::Unaffected => {}
                Impact::Changed | Impact::Unknown => return Err(conflict()),
            }
            let virtual_revision = target_revision.raw().checked_add(offsets[index]).map(RevisionId::new).ok_or_else(unavailable)?;
            *capsule = capsule.advance(virtual_revision, relevant, context, registry).map_err(PhysicalExecutionError::from)?;
        }
    }
    let mut cost = AdmissionCost1098::default();
    for frame in frames.into_iter().flatten() {
        cost.coordinates = cost.coordinates.saturating_add(frame.cost.coordinates);
        cost.bytes = cost.bytes.saturating_add(frame.cost.bytes);
        cost.work = cost.work.saturating_add(frame.cost.work);
    }
    Ok(cost)
}

impl<R> DurableRuntime<R> {
    fn publish_verified_schema_epoch_transport(
        &self,
        source_context: kernel_schema::SemanticContext,
        program: kernel_transport::SchemaMigrationProgram,
        transport: Arc<kernel_transport::SchemaMigrationTransport>,
    ) {
        let cache_key = source_context.revision();
        let target_context = transport.target().clone();
        let mut cache = self
            .schema_bridge_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        cache.retarget(&target_context);
        cache.verified_epochs.insert(
            cache_key,
            CachedVerifiedSchemaEpoch {
                source_context,
                program,
                transport,
            },
        );
    }

}
