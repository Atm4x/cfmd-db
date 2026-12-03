impl<R> RuntimeRevisionCell<R> {
    /// Build derived state against an immutable pinned root, then publish only
    /// if that exact root remains live. Expensive index construction never
    /// holds the reader-blocking root lock. Durable callers also hold the
    /// shared store admission ticket (durability -> root).
    fn publish_derived_root1090(&self, pinned: &RuntimeRevisionSnapshot<R>, candidate: RuntimeRevisionBundle<R>) -> Result<(), PhysicalExecutionError> {
        let candidate = Arc::new(candidate);
        let mut state = self.root.write().map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        let RuntimeRevisionCellState::Serving(live) = &*state else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired);
        };
        if !Arc::ptr_eq(live, &pinned.root) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        *state = RuntimeRevisionCellState::Serving(candidate);
        Ok(())
    }
}

impl RuntimeRevisionCell {
    /// Reconstructible index publication is also a whole-root swap. Existing
    /// readers keep their prior immutable snapshot while new readers observe
    /// the incremented root version under the same semantic revision.
    pub fn install_i64_index(
        &self,
        index: I64IndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let pinned = self.snapshot()?;
        let live = pinned.root();
        let next_version = live
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let physical = live.physical.with_i64_index(index, registry)?;
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: live.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: live.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: live.revision.clone(),
            violation_state: live.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(physical)),
            physical,
            relation_layouts: live.relation_layouts.clone(),
            historical: live.historical.clone(),
            materialization_specs: live.materialization_specs.clone(),
            materializations: live.materializations.clone(),
            materialization_dependencies: live.materialization_dependencies.clone(),
            materializations_by_relation: live.materializations_by_relation.clone(),
        };
        self.publish_derived_root1090(&pinned, candidate)?;
        Ok(())
    }

    pub fn install_semantic_statistics(
        &self,
        binding: SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<SemanticKeyStatistics, PhysicalExecutionError> {
        let pinned = self.snapshot()?;
        let live = pinned.root();
        let next_version = live
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let physical = live.physical.with_semantic_statistics167(binding.clone(), registry)?;
        let snapshot = physical.semantic_statistics167(&binding, registry)?;
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: live.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: live.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: live.revision.clone(),
            violation_state: live.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(physical)),
            physical,
            relation_layouts: live.relation_layouts.clone(),
            historical: live.historical.clone(),
            materialization_specs: live.materialization_specs.clone(),
            materializations: live.materializations.clone(),
            materialization_dependencies: live.materialization_dependencies.clone(),
            materializations_by_relation: live.materializations_by_relation.clone(),
        };
        self.publish_derived_root1090(&pinned, candidate)?;
        Ok(snapshot)
    }

    pub fn install_observable_atom_state(
        &self,
        binding: SemanticIndexBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let pinned = self.snapshot()?;
        let live = pinned.root();
        let next_version = live
            .root_identity
            .version
            .0
            .checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let physical = live.physical.with_observable170(binding, registry)?;
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: live.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: live.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: live.revision.clone(),
            violation_state: live.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(physical)),
            physical,
            relation_layouts: live.relation_layouts.clone(),
            historical: live.historical.clone(),
            materialization_specs: live.materialization_specs.clone(),
            materializations: live.materializations.clone(),
            materialization_dependencies: live.materialization_dependencies.clone(),
            materializations_by_relation: live.materializations_by_relation.clone(),
        };
        self.publish_derived_root1090(&pinned, candidate)?;
        Ok(())
    }

    pub(crate) fn advise_unified_observable_atoms(
        &self,
        workload: &[SemanticIndexWorkloadSample],
        telemetry: &UnifiedAdvisorTelemetry,
        policy: UnifiedAdvisorPolicy,
        pressure_policy: PhysicalPressurePolicy,
        pressure_sample: PhysicalPressureSample,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<UnifiedObservableAdvisorReport, PhysicalExecutionError> {
        use crate::advisor::{AdmissionCandidate, select_candidates_with_pressure};
        use crate::storage_impl::observable_atom_estimated_retained_bytes;
        use crate::{PhysicalCapability, PhysicalWorkEstimate, ResourceFootprint};
        let pinned = self.snapshot()?;
        let live = pinned.root();
        let physical = &live.physical;
        let mut scores = BTreeMap::<SemanticIndexBinding, (u128, usize)>::new();
        let mut prepared = BTreeMap::new();
        for sample in workload.iter().filter(|sample| sample.expected_executions > 0) {
            let Some((relation, layout, predicates)) =
                crate::filter_shape::collect_direct_filter_chain(&sample.plan)
            else {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            };
            if predicates.is_empty() {
                continue;
            }
            let mut key_parts = predicates.iter().map(|(column, equivalence, _)|
                SemanticIndexKeyPart { column: *column, equivalence: *equivalence }
            ).collect::<Vec<_>>();
            key_parts.sort_unstable();
            key_parts.dedup();
            let binding = SemanticIndexBinding { relation, layout, key_parts };
            for part in &binding.key_parts {
                if registry.resolve_primitive_equivalence(physical.semantic_context(), part.equivalence)?.is_none() {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
            }
            let row_count = physical.read_relation_epoch320(relation, layout)?.logical_row_count();
            let existing = physical.observable_state170(&binding);
            let candidate = if existing.is_none() {
                Some(physical.with_observable170(binding.clone(), registry)?)
            } else {
                None
            };
            let observable = existing.or_else(|| candidate.as_ref().and_then(|root|
                root.observable_state170(&binding)
            )).ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let values = binding.key_parts.iter().map(|part| predicates.iter().find(|(column, eq, _)|
                *column == part.column && *eq == part.equivalence
            ).map(|(_, _, value)| *value).ok_or(PhysicalExecutionError::PhysicalTypeMismatch))
                .collect::<Result<Vec<_>, _>>()?;
            let matched = observable.probe_values(&values, physical.semantic_context(), registry)?
                .map_or(0, |rows| rows.len());
            let saved = (row_count as u128).saturating_sub(1 + matched as u128)
                .saturating_mul(sample.expected_executions as u128);
            let entry = scores.entry(binding.clone()).or_insert((0, row_count.saturating_mul(binding.key_parts.len())));
            entry.0 = entry.0.saturating_add(saved);
            if let Some(candidate) = candidate {
                let new_state = candidate.observable_state170(&binding)
                    .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                prepared.insert(binding, new_state.clone());
            }
        }
        let mut demanded = scores.keys().cloned().collect::<BTreeSet<_>>();
        for artifact in physical.advisor_provenance168() {
            if let crate::UnifiedArtifactId::SemanticFiber {
                binding, profile: crate::SemanticFiberProfile::Observable,
            } = artifact {
                demanded.insert(binding.clone());
            }
        }
        let total = physical.estimated_physical_artifact_bytes184()?;
        let mut replaceable = 0usize;
        for binding in &demanded {
            if physical.advisor_provenance168().contains(&crate::UnifiedArtifactId::semantic_observable(binding.clone())) {
                if let Some(existing) = physical.observable_state170(binding) {
                    replaceable = replaceable.saturating_add(observable_atom_estimated_retained_bytes(existing));
                }
            }
        }
        let fixed = total.saturating_sub(replaceable);
        let mut candidates = Vec::new();
        for binding in demanded {
            let id = crate::UnifiedArtifactId::semantic_observable(binding.clone());
            let existing = physical.observable_state170(&binding);
            let managed = physical.advisor_provenance168().contains(&id);
            if existing.is_some() && !managed {
                continue;
            }
            let prepared_state = prepared.get(&binding);
            let size = existing.or(prepared_state)
                .map(observable_atom_estimated_retained_bytes)
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let (saved, cells) = scores.get(&binding).copied().unwrap_or((0, 0));
            let work = telemetry.get(&id).apply_to(PhysicalWorkEstimate {
                read_work_saved: saved,
                maintenance_work: 0,
                build_work: if existing.is_some() { 0 } else { cells as u128 },
            }, existing.is_some());
            candidates.push(AdmissionCandidate {
                key: id.clone(),
                capabilities: BTreeSet::from([PhysicalCapability::PointLookup]),
                work,
                managed_units: 1,
                footprint: ResourceFootprint::from_atom(id, size),
                replaced_fixed_bytes: 0,
                existing_manual: false,
                existing_advisor_managed: managed,
                tie_break_work: cells,
            });
        }
        let selection = select_candidates_with_pressure(candidates, fixed, policy,
            pressure_policy, pressure_sample);
        let selected = selection.selected.iter().filter_map(|id| {
            if let crate::UnifiedArtifactId::SemanticFiber {
                binding, profile: crate::SemanticFiberProfile::Observable,
            } = id { Some(binding.clone()) } else { None }
        }).collect::<BTreeSet<_>>();
        let mut report = UnifiedObservableAdvisorReport {
            managed_estimated_bytes: selection.managed_estimated_bytes,
            fixed_estimated_bytes: selection.fixed_estimated_bytes,
            total_estimated_bytes_after: selection.total_estimated_bytes_after,
            ..UnifiedObservableAdvisorReport::default()
        };
        let bindings = |ids: Vec<crate::UnifiedArtifactId>| ids.into_iter().filter_map(|id| {
            if let crate::UnifiedArtifactId::SemanticFiber {
                binding, profile: crate::SemanticFiberProfile::Observable,
            } = id { Some(binding) } else { None }
        }).collect::<Vec<_>>();
        report.rejected_unprofitable = bindings(selection.rejected_unprofitable);
        report.rejected_budget = bindings(selection.rejected_budget);
        report.rejected_pressure = bindings(selection.rejected_pressure);
        report.rejected_resource_conflict = bindings(selection.rejected_resource_conflict);
        for artifact in physical.advisor_provenance168() {
            if let crate::UnifiedArtifactId::SemanticFiber {
                binding, profile: crate::SemanticFiberProfile::Observable,
            } = artifact {
                if !selected.contains(binding) { report.evicted.push(binding.clone()); }
            }
        }
        for binding in &selected {
            if physical.observable_state170(binding).is_some() {
                report.retained.push(binding.clone());
            } else {
                report.created.push(binding.clone());
            }
        }
        if report.created.is_empty() && report.evicted.is_empty() {
            return Ok(report);
        }
        let successor = physical.apply_observable_advice185(&selected, registry)?;
        report.total_estimated_bytes_after = successor.estimated_physical_artifact_bytes184()?;
        let next_version = live.root_identity.version.0.checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        self.publish_derived_root1090(&pinned, RuntimeRevisionBundle {
            gamma_build_policy: live.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: live.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: live.revision.clone(),
            violation_state: live.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(successor)),
            physical: successor,
            relation_layouts: live.relation_layouts.clone(),
            historical: live.historical.clone(),
            materialization_specs: live.materialization_specs.clone(),
            materializations: live.materializations.clone(),
            materialization_dependencies: live.materialization_dependencies.clone(),
            materializations_by_relation: live.materializations_by_relation.clone(),
        })?;
        Ok(report)
    }

    pub fn advise_i64_indexes(
        &self,
        workload: &[SemanticIndexWorkloadSample],
        policy: PhysicalArtifactAdvisorPolicy,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<I64IndexAdvisorReport, PhysicalExecutionError> {
        use crate::advisor::{AdmissionCandidate, UnifiedAdvisorPolicy};
        use crate::storage_impl::{MaterializedI64IndexState, i64_index_estimated_retained_bytes};
        use crate::{PhysicalCapability, PhysicalWorkEstimate, ResourceFootprint};
        let pinned = self.snapshot()?;
        let live = pinned.root();
        let physical = &live.physical;
        let mut scores = BTreeMap::<I64IndexBinding, u128>::new();
        let mut prepared = BTreeMap::<I64IndexBinding, MaterializedI64IndexState>::new();
        let mut rows = BTreeMap::<I64IndexBinding, usize>::new();
        for sample in workload.iter().filter(|sample| sample.expected_executions > 0) {
            let Some((relation, layout, predicates)) =
                crate::filter_shape::collect_direct_filter_chain(&sample.plan)
            else {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            };
            if predicates.len() != 1 {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
            let (column, equivalence, value) = predicates[0];
            let Value::I64(key) = value else {
                return Err(PhysicalExecutionError::PhysicalTypeMismatch);
            };
            let binding = I64IndexBinding { relation, layout, key_column: column, equivalence };
            let direct = physical.read_relation_epoch320(relation, layout)?;
            let candidate = MaterializedI64IndexState::build_root_relative321(
                binding, &direct, physical.semantic_context(), registry,
            )?;
            let row_count = candidate.row_count();
            let match_count = candidate.direct_probe165(*key).len();
            let per_execution = (row_count as u128)
                .saturating_sub(1_u128.saturating_add(match_count as u128));
            scores.entry(binding).and_modify(|score| {
                *score = score.saturating_add(
                    per_execution.saturating_mul(sample.expected_executions as u128)
                );
            }).or_insert(per_execution.saturating_mul(sample.expected_executions as u128));
            rows.insert(binding, row_count);
            prepared.insert(binding, candidate);
        }
        let mut report = I64IndexAdvisorReport::default();
        let total = physical.estimated_physical_artifact_bytes184()?;
        let mut managed_bytes = 0usize;
        for artifact in physical.advisor_provenance168() {
            if let crate::UnifiedArtifactId::I64Index(binding) = artifact {
                if let Some(existing) = physical.i64_index_state184(*binding) {
                    managed_bytes = managed_bytes.saturating_add(
                        i64_index_estimated_retained_bytes(existing)
                    );
                }
            }
        }
        let fixed = total.saturating_sub(managed_bytes);
        let mut candidates = Vec::new();
        for binding in prepared.keys().copied().chain(
            physical.advisor_provenance168().iter().filter_map(|item| {
                if let crate::UnifiedArtifactId::I64Index(binding) = item { Some(*binding) } else { None }
            })
        ).collect::<BTreeSet<_>>() {
            let existing = physical.i64_index_state184(binding);
            let advisor_managed = physical.advisor_provenance168()
                .contains(&crate::UnifiedArtifactId::I64Index(binding));
            let row_count = rows.get(&binding).copied().or_else(|| existing.map(|x| x.row_count()))
                .unwrap_or(0);
            let bytes = if let Some(index) = existing {
                i64_index_estimated_retained_bytes(index)
            } else if let Some(index) = prepared.get(&binding) {
                i64_index_estimated_retained_bytes(index)
            } else {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            };
            let score = scores.get(&binding).copied().unwrap_or(0);
            let build_work = if existing.is_some() { 0 } else { row_count as u128 };
            if score <= build_work && !advisor_managed {
                report.rejected_unprofitable.push(binding);
                continue;
            }
            candidates.push(AdmissionCandidate {
                key: binding,
                capabilities: BTreeSet::from([PhysicalCapability::PointLookup]),
                work: PhysicalWorkEstimate {
                    read_work_saved: score,
                    maintenance_work: 0,
                    build_work,
                },
                managed_units: 0,
                footprint: ResourceFootprint::from_atom(binding, bytes),
                replaced_fixed_bytes: 0,
                existing_manual: existing.is_some() && !advisor_managed,
                existing_advisor_managed: advisor_managed,
                tie_break_work: row_count,
            });
        }
        let selection = crate::advisor::select_candidates(
            candidates,
            fixed,
            UnifiedAdvisorPolicy {
                max_managed_units: usize::MAX,
                max_managed_estimated_bytes: policy.max_managed_estimated_bytes,
                max_total_estimated_bytes: policy.max_total_estimated_bytes,
                build_threshold: 0,
                retain_threshold: 0,
            },
        );
        let selected = selection.selected;
        for item in physical.advisor_provenance168() {
            if let crate::UnifiedArtifactId::I64Index(binding) = item {
                if !selected.contains(binding) { report.evicted.push(*binding); }
            }
        }
        for binding in &selected {
            match physical.i64_index_state184(*binding) {
                None => report.created.push(*binding),
                Some(_) if physical.advisor_provenance168()
                    .contains(&crate::UnifiedArtifactId::I64Index(*binding)) => {
                    report.retained.push(*binding);
                }
                Some(_) => report.reused_existing.push(*binding),
            }
        }
        report.rejected_budget.extend(selection.rejected_budget);
        report.rejected_unprofitable.extend(selection.rejected_unprofitable);
        report.managed_estimated_bytes = selection.managed_estimated_bytes;
        report.fixed_estimated_bytes = selection.fixed_estimated_bytes;
        report.total_estimated_bytes_after = selection.total_estimated_bytes_after;
        if report.created.is_empty() && report.evicted.is_empty() {
            return Ok(report);
        }
        let successor = physical.apply_i64_advice184(&selected, &prepared)?;
        let next_version = live.root_identity.version.0.checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        self.publish_derived_root1090(&pinned, RuntimeRevisionBundle {
            gamma_build_policy: live.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: live.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: live.revision.clone(),
            violation_state: live.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(successor)),
            physical: successor,
            relation_layouts: live.relation_layouts.clone(),
            historical: live.historical.clone(),
            materialization_specs: live.materialization_specs.clone(),
            materializations: live.materializations.clone(),
            materialization_dependencies: live.materialization_dependencies.clone(),
            materializations_by_relation: live.materializations_by_relation.clone(),
        })?;
        Ok(report)
    }

}

impl<R: Clone + kernel_revision::RevisionSemanticAuthority> RuntimeRevisionCell<R> {
    fn resume_deferred_physical_recovery(
        &self,
        specs: &[DurablePhysicalArtifactSpec],
        expected_source: Option<&std::sync::Weak<RuntimeRevisionBundle<R>>>,
        policy: PhysicalRecoveryPolicy,
        _telemetry: Option<&UnifiedAdvisorTelemetry>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PhysicalRecoveryReport, PhysicalExecutionError> {
        use crate::recovery::recovered_semantic_index_binding;
        let pinned = self.snapshot()?;
        let live = pinned.root();
        if let Some(expected) = expected_source {
            if !std::sync::Weak::ptr_eq(expected, &Arc::downgrade(&pinned.root))
                || !live.source_epoch_token403.certifies(&live.physical)
                || live.physical.revision() != live.revision.id()
                || live.physical.semantic_context() != live.revision.semantic_context()
            {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
        }
        let mut physical = Arc::clone(&live.physical);
        let mut report = PhysicalRecoveryReport::default();
        report.advisor_estimated_bytes = physical.advisor_estimated_retained_bytes584()?;
        let mut scheduled = specs.iter()
            .filter(|spec| durable_physical_artifact_is_advisor_managed(spec))
            .cloned().collect::<Vec<_>>();
        scheduled.sort();
        scheduled.dedup();
        for spec in scheduled {
            let relation = match &spec {
                DurablePhysicalArtifactSpec::RelationLayout { .. } => continue,
                DurablePhysicalArtifactSpec::I64Index { relation, .. }
                | DurablePhysicalArtifactSpec::SemanticQuotientFactor { relation, .. }
                | DurablePhysicalArtifactSpec::SemanticStatistics { relation, .. }
                | DurablePhysicalArtifactSpec::ObservableAtom { relation, .. } => *relation,
            };
            let Some(root) = physical.relation(relation) else {
                report.dropped_incompatible.push(spec);
                continue;
            };
            let key_parts = match &spec {
                DurablePhysicalArtifactSpec::I64Index { key_column, equivalence, .. } =>
                    vec![kernel_durability::DurableSemanticKeyPart {
                        column: *key_column, equivalence: *equivalence,
                    }],
                DurablePhysicalArtifactSpec::SemanticQuotientFactor { key_parts, .. }
                | DurablePhysicalArtifactSpec::SemanticStatistics { key_parts, .. }
                | DurablePhysicalArtifactSpec::ObservableAtom { key_parts, .. } => key_parts.clone(),
                DurablePhysicalArtifactSpec::RelationLayout { .. } => unreachable!(),
            };
            let binding = recovered_semantic_index_binding(relation, root.layout(), &key_parts)?;
            let artifact = match &spec {
                DurablePhysicalArtifactSpec::I64Index { key_column, equivalence, .. } => {
                    crate::UnifiedArtifactId::I64Index(I64IndexBinding {
                        relation,
                        layout: root.layout(),
                        key_column: *key_column,
                        equivalence: *equivalence,
                    })
                }
                DurablePhysicalArtifactSpec::SemanticQuotientFactor { .. } =>
                    crate::UnifiedArtifactId::semantic_quotient(binding.clone()),
                DurablePhysicalArtifactSpec::SemanticStatistics { .. } =>
                    crate::UnifiedArtifactId::semantic_cardinality(binding.clone()),
                DurablePhysicalArtifactSpec::ObservableAtom { .. } =>
                    crate::UnifiedArtifactId::semantic_observable(binding.clone()),
                DurablePhysicalArtifactSpec::RelationLayout { .. } => unreachable!(),
            };
            if physical.durable_physical_artifact_specs176().iter().any(|active| {
                let mut installed = active.clone();
                match &mut installed {
                    DurablePhysicalArtifactSpec::I64Index { advisor_managed, .. }
                    | DurablePhysicalArtifactSpec::SemanticQuotientFactor { advisor_managed, .. }
                    | DurablePhysicalArtifactSpec::SemanticStatistics { advisor_managed, .. }
                    | DurablePhysicalArtifactSpec::ObservableAtom { advisor_managed, .. } => {
                        *advisor_managed = true;
                    }
                    DurablePhysicalArtifactSpec::RelationLayout { .. } => {}
                }
                installed == spec
            }) {
                report.rehydrated.push(spec);
                continue;
            }
            let work = root.logical_row_count().saturating_mul(key_parts.len());
            let next_key = report.advisor_rebuild_key_evaluations.saturating_add(work);
            if next_key > policy.max_advisor_rebuild_key_evaluations {
                report.skipped_key_evaluation_budget.push(spec);
                continue;
            }
            let mut semantic_work = 0usize;
            let mut invalid_column = false;
            root.visit_logical_rows(&mut |row| {
                for part in &key_parts {
                    let Some(value) = row.get(part.column) else {
                        invalid_column = true;
                        break;
                    };
                    semantic_work = semantic_work.saturating_add(
                        kernel_semantics::semantic_value_work_estimate(value).total_units()
                    );
                }
                Ok(())
            }).map_err(PhysicalExecutionError::Query)?;
            if invalid_column {
                report.dropped_incompatible.push(spec);
                continue;
            }
            let next_semantic = report.advisor_rebuild_semantic_work_units.saturating_add(semantic_work);
            if next_semantic > policy.max_advisor_rebuild_semantic_work_units {
                report.skipped_semantic_work_budget.push(spec);
                continue;
            }
            report.attempted_rebuild_key_evaluations = next_key;
            report.advisor_rebuild_key_evaluations = next_key;
            report.attempted_rebuild_semantic_work_units = next_semantic;
            report.advisor_rebuild_semantic_work_units = next_semantic;
            let candidate = match &spec {
                DurablePhysicalArtifactSpec::I64Index { key_column, equivalence, .. } =>
                    physical.with_i64_index(I64IndexBinding {
                        relation, layout: root.layout(), key_column: *key_column,
                        equivalence: *equivalence,
                    }, registry),
                DurablePhysicalArtifactSpec::SemanticQuotientFactor { .. } =>
                    physical.with_quotient_factor(binding, registry),
                DurablePhysicalArtifactSpec::SemanticStatistics { .. } =>
                    physical.with_semantic_statistics167(binding, registry),
                DurablePhysicalArtifactSpec::ObservableAtom { .. } =>
                    physical.with_observable170(binding, registry),
                DurablePhysicalArtifactSpec::RelationLayout { .. } => unreachable!(),
            };
            let Ok(candidate) = candidate else {
                report.dropped_incompatible.push(spec);
                continue;
            };
            let mut managed = candidate.advisor_provenance168().clone();
            managed.insert(artifact);
            let candidate = candidate.with_advisor_provenance168(managed)?;
            let after = candidate.estimated_physical_artifact_bytes184()?;
            let next_managed = candidate.advisor_estimated_retained_bytes584()?;
            if after > policy.max_total_estimated_bytes
                || next_managed > policy.max_advisor_estimated_bytes
            {
                report.skipped_estimated_byte_budget.push(spec);
                continue;
            }
            physical = candidate;
            report.advisor_estimated_bytes = next_managed;
            report.rebuilt.push(spec);
        }
        report.total_estimated_bytes_after = physical.estimated_physical_artifact_bytes184()?;
        if report.rebuilt.is_empty() {
            return Ok(report);
        }
        let next_version = live.root_identity.version.0.checked_add(1)
            .ok_or(PhysicalExecutionError::RuntimeRootVersionExhausted)?;
        let candidate = RuntimeRevisionBundle {
            gamma_build_policy: live.gamma_build_policy,
            root_identity: RuntimeRootIdentity {
                root_id: live.root_identity.root_id,
                version: RuntimeRootVersion(next_version),
            },
            revision: live.revision.clone(),
            violation_state: live.violation_state.clone(),
            source_epoch_token403: SourceEpochRootToken403::issue(&(physical)),
            physical,
            relation_layouts: live.relation_layouts.clone(),
            historical: live.historical.clone(),
            materialization_specs: live.materialization_specs.clone(),
            materializations: live.materializations.clone(),
            materialization_dependencies: live.materialization_dependencies.clone(),
            materializations_by_relation: live.materializations_by_relation.clone(),
        };
        self.publish_derived_root1090(&pinned, candidate)?;
        Ok(report)
    }
}
