/// CONT405: birth provenance belongs to stable source-bound handles, not B1
/// ordinals. The persistent map shares untouched pages across epochs;
/// source-relative edits only replace their touched search paths.
#[derive(Debug, Clone)]
enum GammaBirthColumn404 {
    Uniform(kernel_types::RevisionId),
    Sparse {
        default: kernel_types::RevisionId,
        overrides: kernel_persistent::PersistentOrdMap<
            kernel_types::StableRowHandle,
            kernel_types::RevisionId,
        >,
    },
}

impl GammaBirthColumn404 {
    fn from_admitted_overrides(
        default: kernel_types::RevisionId,
        mut overrides: Vec<(kernel_types::StableRowHandle, kernel_types::RevisionId)>,
    ) -> Option<Self> {
        if overrides.is_empty() {
            return Some(Self::Uniform(default));
        }
        overrides.sort_unstable_by_key(|(handle, _)| *handle);
        Some(Self::Sparse {
            default,
            overrides: kernel_persistent::PersistentOrdMap::from_sorted_unique(overrides)?,
        })
    }

    fn get(&self, handle: kernel_types::StableRowHandle) -> kernel_types::RevisionId {
        match self {
            Self::Uniform(epoch) => *epoch,
            Self::Sparse { default, overrides } => {
                overrides.get(&handle).copied().unwrap_or(*default)
            }
        }
    }

    fn patch(
        &mut self,
        edits: &[(
            kernel_types::StableRowHandle,
            Option<kernel_types::RevisionId>,
        )],
    ) -> bool {
        if edits.is_empty() {
            return true;
        }
        match self {
            Self::Uniform(default) => {
                let base = *default;
                let mut overrides = kernel_persistent::PersistentOrdMap::default();
                let mut changes = Vec::with_capacity_in(edits.len(), cfmd_allocator::MetadataAllocation);
                changes.extend(edits.iter().map(|(handle, epoch)| (*handle, epoch.filter(|epoch| *epoch != base))));
                if !overrides.patch_sorted_unique_owned(&changes) {
                    return false;
                }
                if !overrides.is_empty() {
                    *self = Self::Sparse {
                        default: base,
                        overrides,
                    };
                }
                true
            }
            Self::Sparse { default, overrides } => {
                let mut changes = Vec::with_capacity_in(edits.len(), cfmd_allocator::MetadataAllocation);
                changes.extend(edits.iter().map(|(handle, epoch)| (*handle, epoch.filter(|epoch| *epoch != *default))));
                if !overrides.patch_sorted_unique_owned(&changes) { return false; }
                if overrides.is_empty() { *self = Self::Uniform(*default); }
                true
            }
        }
    }
}

#[cfg(test)]
mod cont405_lineage_tests {
    use super::GammaBirthColumn404;
    use kernel_types::{RevisionId, StableRowHandle};

    fn h(slot: usize) -> StableRowHandle {
        StableRowHandle {
            slot,
            generation: 0,
        }
    }

    #[test]
    fn cont405_persistent_lineage_preserves_old_snapshots_and_sparse_edits() {
        let epoch = RevisionId::new(1);
        let mut birth = GammaBirthColumn404::Uniform(epoch);
        let original = birth.clone();
        let inserted = (0..512)
            .map(|i| (h(i), Some(RevisionId::new((i % 17 + 2) as u64))))
            .collect::<Vec<_>>();
        assert!(birth.patch(&inserted));
        let old = birth.clone();
        assert_eq!(original.get(h(25)), epoch);
        for i in 0..512 {
            assert_eq!(birth.get(h(i)), RevisionId::new((i % 17 + 2) as u64));
        }
        assert!(birth.patch(&[
            (h(3), None),
            (h(42), Some(RevisionId::new(999))),
            (h(512), Some(RevisionId::new(1000))),
        ]));
        assert_eq!(old.get(h(3)), RevisionId::new(5));
        assert_eq!(old.get(h(42)), RevisionId::new(10));
        assert_eq!(birth.get(h(3)), epoch);
        assert_eq!(birth.get(h(42)), RevisionId::new(999));
        assert_eq!(birth.get(h(512)), RevisionId::new(1000));
        let GammaBirthColumn404::Sparse {
            overrides: before, ..
        } = old
        else {
            panic!("heterogeneous birth lineage expected")
        };
        let GammaBirthColumn404::Sparse {
            overrides: after, ..
        } = &birth
        else {
            panic!("persistent successor expected")
        };
        assert_eq!(before.len(), 512);
        assert_eq!(after.len(), 512);
        assert!(after.unique_storage_probe_against(&before).total_nodes() < before.len());
        // Fail-closed duplicate handle edits cannot partially change the root.
        let frozen = birth.clone();
        assert!(!birth.patch(&[(h(10), Some(epoch)), (h(10), None)]));
        assert_eq!(birth.get(h(10)), frozen.get(h(10)));
    }

    #[test]
    fn cont406_bootstrap_accepts_fifo_order_distinct_from_handle_order() {
        let base = RevisionId::new(4);
        let earlier = RevisionId::new(2);
        let later = RevisionId::new(5);
        let births = GammaBirthColumn404::from_admitted_overrides(
            base,
            vec![(h(513), later), (h(3), earlier), (h(90), later)],
        )
        .expect("valid logical FIFO order must bootstrap regardless of handle ordering");
        assert_eq!(births.get(h(513)), later);
        assert_eq!(births.get(h(3)), earlier);
        assert_eq!(births.get(h(90)), later);
        assert_eq!(births.get(h(99)), base);
        assert!(
            GammaBirthColumn404::from_admitted_overrides(
                base,
                vec![(h(3), earlier), (h(3), later)],
            )
            .is_none()
        );
    }

    #[test]
    fn cont406_multiepoch_fifo_birth_lineage_matches_full_oracle_and_retains_snapshots() {
        use std::collections::{BTreeMap, VecDeque};

        let first = RevisionId::new(1);
        let mut lineage = GammaBirthColumn404::Uniform(first);
        let mut oracle = (0..256)
            .map(|slot| (h(slot), first))
            .collect::<BTreeMap<_, _>>();
        let mut fifo = (0..256).map(h).collect::<VecDeque<_>>();
        let mut retained = Vec::new();

        for epoch in 2..200_u64 {
            let birth = RevisionId::new(epoch);
            let removed = fifo.pop_front().expect("fixed population");
            let successor = StableRowHandle {
                slot: removed.slot,
                generation: removed.generation + 1,
            };
            let edits = [(removed, None), (successor, Some(birth))];
            let mut sorted = edits.to_vec();
            sorted.sort_unstable_by_key(|(handle, _)| *handle);
            assert!(lineage.patch(&sorted));
            assert!(oracle.remove(&removed).is_some());
            assert!(oracle.insert(successor, birth).is_none());
            fifo.push_back(successor);

            for (handle, expected) in &oracle {
                assert_eq!(
                    lineage.get(*handle),
                    *expected,
                    "epoch {epoch}, handle {handle:?}"
                );
            }
            if epoch % 13 == 0 {
                retained.push((lineage.clone(), oracle.clone()));
            }
        }
        for (snapshot, expected) in retained {
            for (handle, birth) in expected {
                assert_eq!(snapshot.get(handle), birth);
            }
        }
        let frozen = lineage.clone();
        let handle = *oracle.keys().next().expect("nonempty oracle");
        assert!(!lineage.patch(&[(handle, Some(first)), (handle, None)]));
        assert!(!lineage.patch(&[(h(300), Some(first)), (h(10), Some(first))]));
        assert_eq!(lineage.get(handle), frozen.get(handle));
    }
}

#[derive(Clone, Copy)]
enum GammaBirthAdmission407<'a> {
    Full(&'a kernel_revision::Revision),
    CertifiedCheckpoint(&'a BTreeMap<SemanticId, Vec<kernel_types::RevisionId>>),
    CertifiedOrigins(&'a CheckpointCarrierOrigins382),
}

#[derive(Debug)]
struct GammaPhysicalCarrierReader404 {
    relation: SemanticId,
    physical: Arc<crate::DirectRelationRoot>,
    births: GammaBirthColumn404,
}

impl GammaPhysicalCarrierReader404 {
    fn admitted_checkpoint407(
        relation: SemanticId,
        physical: Arc<crate::DirectRelationRoot>,
        ranks: &[kernel_types::RevisionId],
    ) -> Result<Self, PhysicalExecutionError> {
        Self::admitted_checkpoint_stream1072(relation, physical, ranks.iter().copied().map(Ok))
    }

    fn admitted_checkpoint_stream1072(
        relation: SemanticId,
        physical: Arc<crate::DirectRelationRoot>,
        mut ranks: impl ExactSizeIterator<Item = Result<kernel_types::RevisionId, PhysicalExecutionError>>,
    ) -> Result<Self, PhysicalExecutionError> {
        if physical.occurrence().relation() != relation
            || physical.occurrence().occurrence_count() != ranks.len()
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        let mut default = None;
        let mut overrides = Vec::new();
        for handle in physical
            .occurrence()
            .iter_occurrence_handles_in_logical_order()
        {
            let birth = ranks.next().ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation))??;
            if birth > physical.revision() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            let base = *default.get_or_insert(birth);
            if birth != base {
                overrides.push((handle, birth));
            }
        }
        if ranks.next().is_some() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
        }
        let epochs = GammaBirthColumn404::from_admitted_overrides(
            default.unwrap_or(physical.revision()),
            overrides,
        )
        .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
            relation,
        ))?;
        Ok(Self {
            relation,
            physical,
            births: epochs,
        })
    }

    fn admitted(
        relation: SemanticId,
        physical: Arc<crate::DirectRelationRoot>,
        rows: &kernel_model::SharedRelationRows,
    ) -> Result<Self, PhysicalExecutionError> {
        if !rows.is_carrier_owned() || rows.len() != physical.occurrence().occurrence_count() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        let mut default = None;
        let mut overrides = Vec::new();
        for (rank, handle) in physical
            .occurrence()
            .iter_occurrence_handles_in_logical_order()
            .enumerate()
        {
            let carrier = rows.carrier_at(rank).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
            )?;
            if carrier.owner() != kernel_model::CarrierOwner::Relation(relation)
                || carrier.occurrence() != handle
                || carrier.source_revision() > physical.revision()
                || carrier.relation_row().map(Vec::as_slice) != physical.row(handle).as_deref()
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            let base = *default.get_or_insert(carrier.source_revision());
            if carrier.source_revision() != base {
                overrides.push((handle, carrier.source_revision()));
            }
        }
        let base = default.unwrap_or(physical.revision());
        let epochs = GammaBirthColumn404::from_admitted_overrides(base, overrides).ok_or(
            PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
        )?;
        Ok(Self {
            relation,
            physical,
            births: epochs,
        })
    }

    /// Path-copy just source-issued mutations. This does not re-scan surviving
    /// B1 occurrences, and old snapshots retain their immutable birth ledger.
    /// Exact source/target B1 and row admission is performed by the caller.
    fn successor(
        relation: SemanticId,
        target: Arc<crate::DirectRelationRoot>,
        source: &kernel_query::gamma_primary_cfmd::GammaAuthoritativeRowView,
        transition: &kernel_semantics::CarrierCommitEffect,
    ) -> Result<Self, PhysicalExecutionError> {
        let from = source.physical_reader404().ok_or(
            PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
        )?;
        let prior = from.as_any().downcast_ref::<Self>().ok_or(
            PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
        )?;
        if prior.relation != relation
            || prior.physical.occurrence().relation() != relation
            || transition.source_revision() < prior.physical.revision()
            || transition.target_revision() < target.revision()
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        let mut changes = std::collections::BTreeMap::new();
        for mutation in transition.mutations() {
            if mutation.owner() != kernel_model::CarrierOwner::Relation(relation) {
                continue;
            }
            let (handle, expected, replacement) = match mutation {
                kernel_semantics::CarrierMutation::Create { new } => {
                    (new.occurrence(), None, Some(new.source_revision()))
                }
                kernel_semantics::CarrierMutation::Delete { old, .. } => {
                    (old.occurrence(), Some(old), None)
                }
                kernel_semantics::CarrierMutation::Update { old, new, .. } => {
                    if old.occurrence() != new.occurrence() {
                        return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                            relation,
                        ));
                    }
                    (old.occurrence(), Some(old), Some(old.source_revision()))
                }
            };
            let present = prior
                .physical
                .occurrence()
                .logical_position_of_handle(handle)
                .is_some();
            if present != expected.is_some() || changes.insert(handle, replacement).is_some() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            if let Some(old) = expected {
                if old.source_revision() != prior.births.get(handle)
                    || old.relation_row().map(Vec::as_slice)
                        != prior.physical.row(handle).as_deref()
                    || old.owner() != kernel_model::CarrierOwner::Relation(relation)
                {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        relation,
                    ));
                }
            }
        }
        let changes = changes.into_iter().collect::<Vec<_>>();
        let mut births = prior.births.clone();
        if !births.patch(&changes) {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        Ok(Self {
            relation,
            physical: target,
            births,
        })
    }

    fn birth_at(&self, rank: usize) -> Option<kernel_types::RevisionId> {
        let handle = self
            .physical
            .occurrence()
            .occurrence_handle_at_position(rank)?;
        Some(self.births.get(handle))
    }
}

impl kernel_query::gamma_primary_cfmd::GammaPhysicalCarrierReader404
    for GammaPhysicalCarrierReader404
{
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn len(&self) -> usize {
        self.physical.occurrence().occurrence_count()
    }

    fn occurrence_birth_at(
        &self,
        rank: usize,
    ) -> Option<(kernel_types::StableRowHandle, kernel_types::RevisionId)> {
        let handle = self
            .physical
            .occurrence()
            .occurrence_handle_at_position(rank)?;
        Some((handle, self.births.get(handle)))
    }

    fn carrier_at(&self, rank: usize) -> Option<Arc<kernel_model::Carrier>> {
        let handle = self
            .physical
            .occurrence()
            .occurrence_handle_at_position(rank)?;
        let birth = self.birth_at(rank)?;
        let row = self.physical.row(handle)?;
        Some(Arc::new(kernel_model::Carrier::new_relation_occurrence(
            self.relation,
            Arc::new(row),
            birth,
            handle,
            Arc::from([]),
        )))
    }

    fn carrier_rank(&self, handle: kernel_types::StableRowHandle) -> Option<usize> {
        self.physical
            .occurrence()
            .logical_position_of_handle(handle)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GammaBuildPolicy {
    Generic,
    CompiledExactI64,
}

impl RuntimeRevisionBundle {
    /// Admission-only compiler: replacement views of one shared semantic projection.
    /// Physical and Revision remain independently authoritative in this bundle.
    fn admit_gamma_primary_pairs(
        specs: &PersistentOrdMap<kernel_types::MaterializationId, RelExpr>,
        materializations: &mut PersistentOrdMap<
            kernel_types::MaterializationId,
            RuntimeMaterializationState,
        >,
        physical: &crate::DirectRelationSetRoot,
        authorities: &PersistentOrdMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        revision: &impl kernel_revision::RevisionSemanticAuthority,
        registry: &kernel_semantics::SemanticRegistry,
        expected_layout: &impl Fn(SemanticId) -> Option<LayoutBinding>,
        birth_admission: GammaBirthAdmission407<'_>,
    ) -> Result<(), PhysicalExecutionError> {
        if physical.revision() != revision.id()
            || physical.semantic_context() != revision.semantic_context()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let entries = specs
            .iter()
            .map(|(id, query)| (*id, query))
            .collect::<Vec<_>>();
        let mut consumed = materializations.iter().filter_map(|(&id, state)| {
            matches!(state, RuntimeMaterializationState::GammaPrimary(_)).then_some(id)
        }).collect::<BTreeSet<_>>();
        for &(anti_id, anti) in &entries {
            if consumed.contains(&anti_id)
                || matches!(
                    materializations.get(&anti_id),
                    Some(RuntimeMaterializationState::GammaPrimary(_))
                )
                || !matches!(anti, RelExpr::AntiJoin { .. })
            {
                continue;
            }
            for &(gamma_id, gamma) in &entries {
                if anti_id == gamma_id || consumed.contains(&gamma_id) {
                    continue;
                }
                let Some(frame) =
                    kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame::compile_pair(
                        revision.id(),
                        anti,
                        gamma,
                        revision.semantic_context(),
                        registry,
                    )?
                else {
                    continue;
                };
                let RelExpr::AntiJoin { left, right, .. } = anti else {
                    unreachable!();
                };
                let (RelExpr::Scan(left_relation), RelExpr::Scan(right_relation)) =
                    (left.as_ref(), right.as_ref())
                else {
                    unreachable!();
                };
                let mut views = Vec::with_capacity(2);
                let mut supported = true;
                for relation in [*left_relation, *right_relation] {
                    let authority = authorities.get(&relation).ok_or(
                        PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                    )?;
                    let binding = expected_layout(relation).ok_or(
                        PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                    )?;
                    physical.read_relation_epoch320(relation, binding)?;
                    let admitted = physical
                        .pin_relation_epoch307(relation)?
                        .admitted_b1_source330()?;
                    if !Arc::ptr_eq(
                        authority,
                        physical.relation(relation).ok_or(
                            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                        )?,
                    ) {
                        return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                            relation,
                        ));
                    }
                    let reader = match birth_admission {
                        GammaBirthAdmission407::Full(source) => {
                            let Some(rows) = source.state().model.relations.get_shared(&relation)
                            else {
                                supported = false;
                                break;
                            };
                            if !rows.is_carrier_owned() {
                                supported = false;
                                break;
                            }
                            GammaPhysicalCarrierReader404::admitted(
                                relation,
                                Arc::clone(authority),
                                rows,
                            )?
                        }
                        GammaBirthAdmission407::CertifiedCheckpoint(births) => {
                            let ranks = births.get(&relation).ok_or(
                                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                            )?;
                            GammaPhysicalCarrierReader404::admitted_checkpoint407(
                                relation,
                                Arc::clone(authority),
                                ranks,
                            )?
                        }
                        GammaBirthAdmission407::CertifiedOrigins(births) => {
                            let column = births.certified_birth_column1098(physical, relation)?;
                            GammaPhysicalCarrierReader404 { relation, physical: Arc::clone(authority), births: column }
                        }
                    };
                    views.push(kernel_query::gamma_primary_cfmd::GammaAuthoritativeRowView::bind_physical404(
                        &admitted, Arc::new(reader),
                    )?);
                }
                if !supported {
                    continue;
                }
                let [left_view, right_view] = <[_; 2]>::try_from(views)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
                let views = [left_view, right_view];
                let RelExpr::AntiJoin {
                    left_column,
                    right_column,
                    equivalence,
                    ..
                } = anti
                else {
                    unreachable!();
                };
                if revision.semantic_context().environment.module(*equivalence)
                    != Some(kernel_semantics::EquivalenceModule::I64Exact.digest())
                {
                    continue;
                }
                let mut builder = frame.begin_physical_source_bound_i64_bootstrap407(
                    revision.id(),
                    views,
                    revision.semantic_context(),
                    registry,
                )?;
                for (side, (relation, column)) in [
                    (*left_relation, *left_column),
                    (*right_relation, *right_column),
                ]
                .into_iter()
                .enumerate()
                {
                    let binding = expected_layout(relation).ok_or(
                        PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                    )?;
                    let admitted = physical.read_relation_epoch320(relation, binding)?;
                    let occurrence = authorities
                        .get(&relation)
                        .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(
                            relation,
                        ))?
                        .occurrence();
                    let mut position = 0;
                    admitted.visit_logical_rows(&mut |physical_row| {
                        let handle = occurrence
                            .occurrence_handle_at_position(position)
                            .ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
                        let key = match physical_row.get(column) {
                            Some(kernel_model::Value::I64(value)) => *value,
                            _ => return Err(kernel_query::RelQueryError::TypeMismatch),
                        };
                        builder.push(side, handle, key)?;
                        position += 1;
                        Ok(())
                    })?;
                    if position != occurrence.occurrence_count() {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    }
                }
                let frame = builder.finish()?;
                let anti_view = RuntimeMaterializationState::GammaPrimary(Arc::new(
                    GammaPrimaryMaterializationView {
                        static_owner: Arc::new(GammaPrimaryMaterializationStatic {
                            query: anti.clone(),
                            result_type: anti.typecheck(revision.semantic_context(), registry)?,
                            context: revision.schema_binding().clone(),
                        }),
                        frame: Arc::clone(&frame),
                        peer: gamma_id,
                        kind: GammaPrimaryViewKind::AntiJoin,
                        transition_epoch: 1,
                    },
                ));
                let gamma_view = RuntimeMaterializationState::GammaPrimary(Arc::new(
                    GammaPrimaryMaterializationView {
                        static_owner: Arc::new(GammaPrimaryMaterializationStatic {
                            query: gamma.clone(),
                            result_type: gamma.typecheck(revision.semantic_context(), registry)?,
                            context: revision.schema_binding().clone(),
                        }),
                        frame,
                        peer: anti_id,
                        kind: GammaPrimaryViewKind::Gamma,
                        transition_epoch: 1,
                    },
                ));
                materializations.insert(anti_id, anti_view);
                materializations.insert(gamma_id, gamma_view);
                consumed.insert(anti_id);
                consumed.insert(gamma_id);
                break;
            }
        }
        Ok(())
    }

    fn compile_registered_materializations(
        revision: &kernel_revision::Revision,
        physical: &crate::DirectRelationSetRoot,
        relation_authorities: &PersistentOrdMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
        gamma_policy: GammaBuildPolicy,
        layout: impl Fn(SemanticId) -> Option<LayoutBinding>,
    ) -> Result<
        (
            PersistentOrdMap<kernel_types::MaterializationId, RelExpr>,
            PersistentOrdMap<kernel_types::MaterializationId, RuntimeMaterializationState>,
        ),
        PhysicalExecutionError,
    > {
        let mut materializations = PersistentOrdMap::default();
        let mut materialization_specs = PersistentOrdMap::default();
        for spec in specs {
            if materialization_specs
                .insert(spec.id, spec.query.clone())
                .is_some()
            {
                return Err(PhysicalExecutionError::DuplicateMaterialization(spec.id));
            }
        }
        let physical_view = PinnedDirectRelationRead::bind_with_expected_layouts(
            physical,
            revision,
            specs.iter().flat_map(|spec| spec.query.scan_relations()),
            &layout,
        )?;
        if gamma_policy == GammaBuildPolicy::CompiledExactI64 {
            Self::admit_gamma_primary_pairs(
                &materialization_specs,
                &mut materializations,
                physical,
                relation_authorities,
                revision,
                registry,
                &layout,
                GammaBirthAdmission407::Full(revision),
            )?;
        }
        Self::compile_remaining_source_materializations380(
            revision,
            physical,
            ||specs.iter().map(|spec|(spec.id,&spec.query)),
            registry,
            &layout,
            &mut materializations,
            false,
            None,
        )?;
        Ok((materialization_specs, materializations))
    }

    /// Shared source-native query materializer for both full and rowless semantic
    /// authorities. No `FiniteModel` is read: plans are compiled and seeded
    /// against the same pinned physical source used by checkpoint admission.
    fn compile_remaining_source_materializations380<'a,I:Iterator<Item=(kernel_types::MaterializationId,&'a RelExpr)>>(
        revision: &impl kernel_revision::RevisionSemanticAuthority,
        physical: &crate::DirectRelationSetRoot,
        specs:impl Fn()->I,
        registry: &kernel_semantics::SemanticRegistry,
        layout: &impl Fn(SemanticId) -> Option<LayoutBinding>,
        materializations: &mut PersistentOrdMap<
            kernel_types::MaterializationId,
            RuntimeMaterializationState,
        >,
        rowless_authority: bool,
        preformed_dependencies:Option<&PersistentOrdMap<SemanticId,PersistentOrdSet<kernel_types::MaterializationId>>>,
    ) -> Result<(), PhysicalExecutionError> {
        let physical_view=if let Some(preformed)=preformed_dependencies{
            PinnedDirectRelationRead::bind_with_expected_layouts(physical,revision,preformed.keys().copied(),layout)?
        }else{
            PinnedDirectRelationRead::bind_with_expected_layouts(physical,revision,specs().flat_map(|(_,query)|query.scan_relations()),layout)?
        };
        for (id,query) in specs() {
            if materializations.contains_key(&id) {
                continue;
            }
            let mut observation_plan = kernel_query::WorkloadSelectedObservationPlan::compile_physical_workload_selected1126(
                query,
                &physical_view,
                revision.semantic_context(),
                registry,
            )?;
            let can_defer_output413 = observation_plan.as_ref().map(|plan| {
                plan.certifies_deferred_output_order413(
                    query, revision.semantic_context(), registry,
                )
            }).transpose()?.unwrap_or(false);
            if let Some(plan) = observation_plan.as_mut() {
                plan.bind_revision(revision.id())?;
            }
            let can_seed_causal414 = !can_defer_output413
                && (CausalOutputOrderWitness414::source_relations(query).is_some()
                    || observation_plan.as_ref().is_some_and(|plan| plan.certifies_key_product1127(query, revision.semantic_context())))
                && observation_plan.as_ref().is_some_and(|plan| !matches!(query, RelExpr::Difference { .. }) || plan.certifies_lazy_bag1123(query, revision.semantic_context()));
            let materialization = if can_defer_output413 || can_seed_causal414 {
                let plan = observation_plan.as_ref().ok_or(
                    PhysicalExecutionError::UnsupportedPhysicalPlan,
                )?;
                let sources = query.scan_relations().into_iter().map(|relation| {
                    physical.relation(relation).cloned()
                        .map(|leaf| (relation, leaf))
                        .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(relation))
                }).collect::<Result<BTreeMap<_, _>, _>>()?;
                let output_owner = if plan.certifies_native_set1173(query,revision.semantic_context()) {
                    DeferredPhysicalOutput413::capture_native_set(query,&sources,plan,revision.semantic_context(),revision.id(),None,None)?
                } else if can_seed_causal414 {
                    if let Some(witness) = CausalOutputOrderWitness414::seed_lazy_bag1123(query, &sources, plan, revision.semantic_context(), revision.id(), None)? { DeferredPhysicalOutput413::Causal(witness) } else {
                    let output = query.evaluate(
                        &physical_view, revision.semantic_context(), registry,
                    )?;
                    match CausalOutputOrderWitness414::seed(
                        query, &sources, &output, plan.result_type(),
                        revision.semantic_context(), registry,
                    )? { Some(witness)=>DeferredPhysicalOutput413::Causal(witness), None=>DeferredPhysicalOutput413::Head } }
                } else { DeferredPhysicalOutput413::Head };
                RuntimeMaterializationState::DeferredPhysicalObservation(Arc::new(
                    DeferredPhysicalObservation413 {
                        static_owner: Arc::new(CarrierSelectedMaterializationStatic {
                            query: query.clone(),
                            semantic_context: revision.schema_binding().clone(),
                            exact_successor_capability: plan.supports_exact_successor(),
                        }),
                        sources,
                        observation_plan: plan.clone(),
                        output_owner,
                        revision: revision.id(),
                        transition_epoch: 1,
                    },
                ))
            } else if let Some(observation_plan) = observation_plan {
                RuntimeMaterializationState::CarrierSelected(Arc::new(
                    CarrierSelectedMaterializationRoot {
                        static_owner: Arc::new(CarrierSelectedMaterializationStatic {
                            query: query.clone(),
                            semantic_context: revision.schema_binding().clone(),
                            exact_successor_capability: observation_plan.supports_exact_successor(),
                        }),
                        output: query.evaluate(
                            &physical_view,
                            revision.semantic_context(),
                            registry,
                        )?,
                        observation_plan,
                        revision: revision.id(),
                        transition_epoch: 1,
                    },
                ))
            } else {
                if rowless_authority {
                    // Never reconstruct a second retained Scan-row owner in a
                    // Physical-only runtime. Until a proof-carrying observation
                    // producer exists, this query is explicitly unsupported.
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
                let scan_seeds = Self::materialization_scan_seeds(query, physical)?;
                let mut maintained =
                    MaterializedRelPlanState::build_with_source_and_scan_seeds_and_schema_binding(
                        query,
                        &physical_view,
                        revision.schema_binding(),
                        registry,
                        &scan_seeds,
                    )?;
                for relation in maintained.scan_relations() {
                    let binding = layout(relation).ok_or(
                        PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                    )?;
                    let rows = physical.runtime_ordered_relation_rows(relation, binding)?;
                    let query_rows = rows
                        .into_iter()
                        .map(|(id, row)| (id.storage_scan_handle(), row))
                        .collect::<Vec<_>>();
                    maintained.attach_storage_rows(relation, &query_rows)?;
                }
                maintained.bind_revision(revision.id())?;
                RuntimeMaterializationState::Maintained(maintained)
            };
            materializations.insert(id, materialization);
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn cont348_materialization_bootstrap_for_test(
        &self,
        query: &RelExpr,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RuntimeMaterializationState, PhysicalExecutionError> {
        let id = kernel_types::MaterializationId::new(348);
        let (_, states) = Self::compile_registered_materializations(
            &self.revision,
            self.physical.as_ref(),
            &self.physical.relation_roots(),
            &[RuntimeMaterializationSpec {
                id,
                query: query.clone(),
            }],
            registry,
            self.gamma_build_policy,
            |relation| self.relation_layouts.get(&relation).copied(),
        )?;
        states
            .get(&id)
            .cloned()
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)
    }

    #[cfg(test)]
    pub(crate) fn cont350_verify_gamma_bootstrap_for_test(
        &self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let specs = self
            .materialization_specs
            .iter()
            .map(|(id, query)| RuntimeMaterializationSpec {
                id: *id,
                query: query.clone(),
            })
            .collect::<Vec<_>>();
        let _ = Self::compile_registered_materializations(
            &self.revision,
            self.physical.as_ref(),
            &self.physical.relation_roots(),
            &specs,
            registry,
            GammaBuildPolicy::CompiledExactI64,
            |relation| self.relation_layouts.get(&relation).copied(),
        )?;
        Ok(())
    }
}
