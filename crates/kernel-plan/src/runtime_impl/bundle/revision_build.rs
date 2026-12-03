impl RuntimeRevisionBundle {
    pub(crate) fn relation_base_witnesses(
        revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PersistentOrdMap<SemanticId, RelationBaseWitness>, PhysicalExecutionError> {
        let mut witnesses = PersistentOrdMap::default();
        for definition in revision.semantic_context().schema.relations() {
            witnesses.insert(
                definition.id,
                Self::relation_base_witness_for(revision, definition.id, registry)?,
            );
        }
        Ok(witnesses)
    }

    pub(crate) fn relation_base_witness_for(
        revision: &kernel_revision::Revision,
        relation: SemanticId,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseWitness, PhysicalExecutionError> {
        let result_type =
            RelExpr::Scan(relation).typecheck(revision.semantic_context(), registry)?;
        let shared_rows = revision.state().model.relations.get_shared(&relation);
        let mut witness = RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
            revision.id(),
            relation,
            shared_rows.into_iter().flat_map(|rows| rows.iter()),
            |rank| match shared_rows {
                Some(rows) if rows.is_carrier_owned() => {
                    rows.carrier_at(rank).map(|carrier| carrier.occurrence())
                }
                _ => Some(kernel_types::StableRowHandle {
                    slot: rank,
                    generation: 0,
                }),
            },
            result_type,
            revision.semantic_context(),
            registry,
            Some(revision.schema_binding()),
        )?;
        if let Some(rows)=shared_rows.filter(|rows|rows.is_carrier_owned()){
            let handles=(0..rows.len()).map(|i|rows.carrier_at(i).map(|c|c.occurrence()).ok_or(PhysicalExecutionError::InvalidRevisionTransition)).collect::<Result<Vec<_>,_>>()?;
            witness=witness.admit_recovered_order1106(&handles)?;
        }
        witness.bind_schema_binding(revision.schema_binding().clone())?;
        Ok(witness)
    }

    fn materialization_scan_seeds(
        query: &RelExpr,
        physical: &crate::DirectRelationSetRoot,
    ) -> Result<
        BTreeMap<SemanticId, kernel_query::RelationScanOccurrenceSeed>,
        PhysicalExecutionError,
    > {
        query
            .scan_relations()
            .into_iter()
            .map(|relation| {
                let witness = physical
                    .pin_relation_epoch307(relation)?
                    .admitted_b1_source330()?;
                Ok((relation, witness.logical_scan_occurrence_seed()?))
            })
            .collect()
    }

    pub(crate) fn factor_mass_seed_catalog(
        queries: &[RelExpr],
        physical: &impl crate::semantic_quotient_store::SemanticJointMassStoreView,
        relation_layouts: &PersistentOrdMap<SemanticId, LayoutBinding>,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_query::factor_program::FactorMassSeedCatalog, PhysicalExecutionError> {
        use kernel_query::factor_program::{FactorMassSeed, FactorProgram};

        let mut catalog = kernel_query::factor_program::FactorMassSeedCatalog::new();
        for query in queries {
            let Some(program) = FactorProgram::compile(query, context, registry) else {
                continue;
            };
            let Some(bindings) = program.mass_seed_bindings() else {
                continue;
            };
            for binding in bindings {
                if catalog.contains_key(&binding) {
                    continue;
                }
                let Some(&layout) = relation_layouts.get(&binding.relation) else {
                    continue;
                };
                let physical_binding = SemanticIndexBinding {
                    relation: binding.relation,
                    layout,
                    key_parts: binding
                        .key_parts
                        .iter()
                        .map(|part| SemanticIndexKeyPart {
                            column: part.column,
                            equivalence: part.equivalence,
                        })
                        .collect(),
                };
                let mut masses = Vec::new();
                if !physical.visit_semantic_joint_masses_view(
                    &physical_binding,
                    context,
                    registry,
                    &mut |key, mass| masses.push((key.to_vec(), mass)),
                )? {
                    continue;
                }
                let seed = FactorMassSeed::from_joint_masses(binding.clone(), masses)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                catalog.insert(binding, seed);
            }
        }
        Ok(catalog)
    }

    fn materialization_dependency_indexes(
        specs: &PersistentOrdMap<kernel_types::MaterializationId, RelExpr>,
    ) -> (
        PersistentOrdMap<kernel_types::MaterializationId, PersistentOrdSet<SemanticId>>,
        PersistentOrdMap<SemanticId, PersistentOrdSet<kernel_types::MaterializationId>>,
    ) {
        let mut dependencies = PersistentOrdMap::default();
        let mut by_relation: PersistentOrdMap<
            SemanticId,
            PersistentOrdSet<kernel_types::MaterializationId>,
        > = PersistentOrdMap::default();
        for (&id, query) in specs {
            let relation_dependencies = query
                .scan_relations()
                .into_iter()
                .collect::<PersistentOrdSet<_>>();
            for &relation in &relation_dependencies {
                let mut consumers = by_relation.get(&relation).cloned().unwrap_or_default();
                consumers.insert(id);
                by_relation.insert(relation, consumers);
            }
            dependencies.insert(id, relation_dependencies);
        }
        (dependencies, by_relation)
    }

    fn affected_materializations(
        &self,
        changed_relations: impl IntoIterator<Item = SemanticId>,
    ) -> PersistentOrdSet<kernel_types::MaterializationId> {
        let mut affected = PersistentOrdSet::default();
        for relation in changed_relations {
            if let Some(consumers) = self.materializations_by_relation.get(&relation) {
                affected.extend(consumers.iter().copied());
            }
        }
        affected
    }

    fn candidate_violation_state_for_relation_transition(
        &self,
        request: &RevisionTransitionRequest<'_>,
        validate_target_endpoint: bool,
    ) -> Result<RuntimeViolationState, PhysicalExecutionError> {
        if !validate_target_endpoint {
            // `ExactDerived` targets are built from this validated source by
            // the revision-level exact-delta certificate path. Their structural
            // and model-rule validity has already been paid at construction, so
            // rebuilding a row-level VMF here would duplicate O(N) work.
            self.violation_state.require_zero()?;
            return Ok(RuntimeViolationState::from_measure(
                request.target_revision,
                kernel_violation::ViolationMeasure::new(),
                request.target_revision.model_rule_witnesses().clone(),
            ));
        }
        RuntimeViolationState::candidate_for_relation_transition(
            &self.violation_state,
            request.target_revision,
            request.mutations,
            request.registry,
        )
    }

    /// Returns a revision-bound Γ-VMF invariant-closure certificate only when
    /// the runtime's exact maintained violation measure is zero and bound to
    /// the same authoritative revision.
    pub fn invariant_closure_certificate(
        &self,
    ) -> Result<RuntimeInvariantClosureCertificate, PhysicalExecutionError> {
        self.violation_state.require_bound_to(&self.revision)?;
        self.violation_state.closure_certificate()
    }

    pub fn build(
        revision: kernel_revision::Revision,
        physical: PhysicalStore,
        relation_layouts: BTreeMap<SemanticId, LayoutBinding>,
        materialization_specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let root_id = allocate_runtime_root_id()?;
        Self::build_with_identity(
            revision,
            physical,
            relation_layouts,
            materialization_specs,
            registry,
            RuntimeRootIdentity {
                root_id,
                version: RuntimeRootVersion(0),
            },
        )
    }

    /// Bootstrap a new public database directly into its only physical owner.
    /// The supplied layouts are presentation/encoding metadata; no native
    /// PhysicalStore is ever allocated in this path.
    pub fn build_initial_direct191(
        revision: kernel_revision::Revision,
        relation_layouts: BTreeMap<SemanticId, LayoutBinding>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let source = crate::DirectRelationSetRoot::install_from_revision(&revision, registry)?;
        let mut roots = Vec::new();
        if relation_layouts.len() != revision.semantic_context().schema.relations().count() {
            return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
        }
        for definition in revision.semantic_context().schema.relations() {
            let relation = definition.id;
            let layout = *relation_layouts.get(&relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let kind = match layout.family {
                crate::LayoutFamily::RowStore => DurableRelationLayoutKind::RowStore,
                crate::LayoutFamily::Columnar => DurableRelationLayoutKind::TypedColumnar,
                _ => return Err(PhysicalExecutionError::InvalidRevisionTransition),
            };
            let initial = source.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            roots.push(initial.with_fresh_layout191(layout, kind)?);
        }
        let direct = if roots.is_empty() {
            crate::DirectRelationSetRoot::empty_runtime_catalog182(
                revision.id(),
                revision.semantic_context(),
            )
        } else {
            crate::DirectRelationSetRoot::assemble(roots)?
        };
        Self::build_from_direct_recovery190(revision, direct, &[], registry, true)
    }

    /// Explicit R&D admission: compile exact I64 Gamma/AntiJoin capability before
    /// constructing materializations. No process-wide environment flag is read
    /// to select this path; unsupported query pairs use the generic compiler.
    pub fn build_with_compiled_exact_i64_gamma_pairs(
        revision: kernel_revision::Revision,
        physical: PhysicalStore,
        relation_layouts: BTreeMap<SemanticId, LayoutBinding>,
        materialization_specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let root_id = allocate_runtime_root_id()?;
        Self::build_with_identity_and_gamma_policy(
            revision,
            physical,
            relation_layouts,
            materialization_specs,
            registry,
            RuntimeRootIdentity {
                root_id,
                version: RuntimeRootVersion(0),
            },
            GammaBuildPolicy::CompiledExactI64,
        )
    }

    #[cfg(test)]
    pub(crate) fn build_with_generic_materializations_for_test(
        revision: kernel_revision::Revision,
        physical: PhysicalStore,
        relation_layouts: BTreeMap<SemanticId, LayoutBinding>,
        materialization_specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        let root_id = allocate_runtime_root_id()?;
        Self::build_with_identity_and_gamma_policy(
            revision,
            physical,
            relation_layouts,
            materialization_specs,
            registry,
            RuntimeRootIdentity {
                root_id,
                version: RuntimeRootVersion(0),
            },
            GammaBuildPolicy::Generic,
        )
    }

    /// Cold recovery builds the active bundle directly from the certified
    /// physical image. No transient `PhysicalStore` and no import/bootstrap
    /// allocation are involved in the public reopen path.
    pub(crate) fn build_from_direct_recovery190(
        mut revision: kernel_revision::Revision,
        physical: Arc<crate::DirectRelationSetRoot>,
        materialization_specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
        exact_i64_gamma: bool,
    ) -> Result<Self, PhysicalExecutionError> {
        let rnd100_certify = std::time::Instant::now();
        physical.certify_revision(&revision, registry)?;
        // Rebuild compiled model-rule witnesses from the independently
        // certified physical root rather than trusting an eager row copy.
        // Recovery must reject any source/semantic witness disagreement.
        let pinned_rules =
            crate::runtime_impl::PinnedDirectRelationRead::bind(physical.as_ref(), revision.id())?;
        let physical_rule_witnesses = kernel_validation::ModelRuleWitnessState::build_from_source(
            revision.semantic_context(),
            registry,
            &pinned_rules,
        )
        .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        if &physical_rule_witnesses != revision.model_rule_witnesses() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if std::env::var_os("CFMD_RND100_STAGE").is_some() {
            eprintln!(
                "RND100|bundle_certify_ms={:.3}",
                rnd100_certify.elapsed().as_secs_f64() * 1000.0
            );
        }
        let rnd100_build = std::time::Instant::now();
        let relation_ids = revision
            .semantic_context()
            .schema
            .relations()
            .map(|definition| definition.id)
            .collect::<Vec<_>>();
        for relation in relation_ids {
            let pinned = physical.pin_relation_epoch307(relation)?;
            let admitted = pinned.admitted_b1_source330()?;
            revision
                .bind_relation_carrier_authority(&admitted)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        }
        let violation_state =
            RuntimeViolationState::build_from_rooted_source(&revision, registry, &pinned_rules)?;
        violation_state.require_zero()?;
        let relation_layouts = physical.relation_layouts190();
        let relation_authorities = physical.relation_roots();
        let gamma_policy = if exact_i64_gamma {
            GammaBuildPolicy::CompiledExactI64
        } else {
            GammaBuildPolicy::Generic
        };
        let (materialization_spec_map, materializations) =
            Self::compile_registered_materializations(
                &revision,
                physical.as_ref(),
                &relation_authorities,
                materialization_specs,
                registry,
                gamma_policy,
                |relation| relation_layouts.get(&relation).copied(),
            )?;
        let (materialization_dependencies, materializations_by_relation) =
            Self::materialization_dependency_indexes(&materialization_spec_map);
        if std::env::var_os("CFMD_RND100_STAGE").is_some() {
            eprintln!(
                "RND100|bundle_after_certify_ms={:.3}",
                rnd100_build.elapsed().as_secs_f64() * 1000.0
            );
        }
        Ok(Self {
            root_identity: RuntimeRootIdentity {
                root_id: allocate_runtime_root_id()?,
                version: RuntimeRootVersion(0),
            },
            gamma_build_policy: gamma_policy,
            revision,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&(physical)),
            physical,
            relation_layouts,
            historical: RuntimeHistoricalDerivedIndex::default(),
            materialization_specs: materialization_spec_map,
            materializations,
            materialization_dependencies,
            materializations_by_relation,
        })
    }

    /// Construct a full-revision successor directly from the target semantic
    /// revision. No intermediate native physical store is allocated or retained.
    pub(crate) fn build_from_direct_transition191(
        revision: kernel_revision::Revision,
        materialization_specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
        root_identity: RuntimeRootIdentity,
        gamma_policy: GammaBuildPolicy,
    ) -> Result<Self, PhysicalExecutionError> {
        let direct = crate::DirectRelationSetRoot::install_from_revision(&revision, registry)?;
        let mut bundle = Self::build_from_direct_recovery190(
            revision,
            direct,
            materialization_specs,
            registry,
            gamma_policy == GammaBuildPolicy::CompiledExactI64,
        )?;
        bundle.root_identity = root_identity;
        Ok(bundle)
    }

    fn build_with_identity(
        revision: kernel_revision::Revision,
        physical: PhysicalStore,
        relation_layouts: BTreeMap<SemanticId, LayoutBinding>,
        materialization_specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
        root_identity: RuntimeRootIdentity,
    ) -> Result<Self, PhysicalExecutionError> {
        Self::build_with_identity_and_gamma_policy(
            revision,
            physical,
            relation_layouts,
            materialization_specs,
            registry,
            root_identity,
            GammaBuildPolicy::CompiledExactI64,
        )
    }

    fn build_with_identity_and_gamma_policy(
        mut revision: kernel_revision::Revision,
        mut physical: PhysicalStore,
        relation_layouts: BTreeMap<SemanticId, LayoutBinding>,
        materialization_specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
        root_identity: RuntimeRootIdentity,
        gamma_policy: GammaBuildPolicy,
    ) -> Result<Self, PhysicalExecutionError> {
        Self::validate_physical_snapshot(&revision, &physical, &relation_layouts, registry)?;
        let relation_bases = Self::relation_base_witnesses(&revision, registry)?;
        for (_, witness) in &relation_bases {
            revision
                .bind_relation_carrier_authority(witness)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        }
        let violation_state = RuntimeViolationState::build(&revision, registry)?;
        violation_state.require_zero()?;
        // The semantic-to-physical locator is now the exact relation write owner.
        // Ordinary physical-only transitions still build their occurrence index lazily.
        let bootstrap_authorities = Self::build_bootstrap_relation_authorities(
            &relation_bases,
            &physical,
            &relation_layouts.clone().into_iter().collect(),
            &revision,
            registry,
        )?;
        physical.bind_revision(revision.id())?;

        let direct = Self::import_native_physical_for_exclusive_bootstrap182(
            &revision,
            &physical,
            &relation_layouts.clone().into_iter().collect(),
            &bootstrap_authorities,
            registry,
        )?;
        let relation_authorities = direct.relation_roots();
        let (materialization_spec_map, materializations) =
            Self::compile_registered_materializations(
                &revision,
                direct.as_ref(),
                &relation_authorities,
                materialization_specs,
                registry,
                gamma_policy,
                |relation| relation_layouts.get(&relation).copied(),
            )?;
        let (materialization_dependencies, materializations_by_relation) =
            Self::materialization_dependency_indexes(&materialization_spec_map);
        let historical = RuntimeHistoricalDerivedIndex::default();
        Ok(Self {
            root_identity,
            gamma_build_policy: gamma_policy,
            revision,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&(direct)),
            physical: direct,
            relation_layouts: relation_layouts.into_iter().collect(),
            historical,
            materialization_specs: materialization_spec_map,
            materializations,
            materialization_dependencies,
            materializations_by_relation,
        })
    }

    fn validate_physical_snapshot(
        revision: &kernel_revision::Revision,
        physical: &PhysicalStore,
        relation_layouts: &BTreeMap<SemanticId, LayoutBinding>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        if physical.revision().is_some() {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        let schema_relations = revision
            .semantic_context()
            .schema
            .relations()
            .map(|relation| relation.id)
            .collect::<BTreeSet<_>>();
        if relation_layouts.len() != physical.installed_relation_count()
            || relation_layouts.keys().copied().collect::<BTreeSet<_>>() != schema_relations
        {
            return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
        }

        for relation in schema_relations {
            let logical_root = revision.state().model.relations.get_shared(&relation);
            let logical_len = logical_root.map_or(0, kernel_model::SharedRelationRows::len);
            let layout = relation_layouts.get(&relation).copied().ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let installed = physical.installed(relation, layout)?;
            // Keep the original scan typecheck: it certifies the complete
            // schema/equivalence binding even for empty relations. The old
            // RelationValue::Bag/Set equality compared the *ordered* rows
            // structurally; both sides were built with this same result type.
            // Thus exact pairwise equality below is equivalent for Set and
            // Bag, without cloning either complete row collection.
            let _result_type =
                RelExpr::Scan(relation).typecheck(revision.semantic_context(), registry)?;
            if installed.scan_positions().count() != logical_len {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            for (position, logical) in installed.scan_positions().zip(
                logical_root
                    .into_iter()
                    .flat_map(kernel_model::SharedRelationRows::iter),
            ) {
                if let crate::NativeRelation::RowStore { rows, .. } = &installed.data {
                    if rows.get(position) != Some(logical) {
                        return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
                    }
                    continue;
                }
                if logical.len() != crate::native_relation::native_column_count(&installed.data) {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
                }
                for (column, value) in logical.iter().enumerate() {
                    if crate::native_relation::native_value_at(&installed.data, column, position)? != *value {
                        return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
                    }
                }
            }
        }

        for (&relation, &layout) in relation_layouts {
            if !physical.contains_installed_relation(relation, layout.id) {
                return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
            }
        }
        Ok(())
    }
}

#[derive(Clone,Copy)]
enum NativeMaterializationInputs1440<'a>{
    External(&'a [RuntimeMaterializationSpec]),
    Source(&'a RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>),
}
impl<'a> NativeMaterializationInputs1440<'a>{
    fn iter(self)->impl Iterator<Item=(kernel_types::MaterializationId,&'a RelExpr)>{
        let (external,source)=match self{Self::External(specs)=>(Some(specs),None),Self::Source(root)=>(None,Some(root))};
        external.into_iter().flatten().map(|spec|(spec.id,&spec.query)).chain(
            source.into_iter().flat_map(|root|root.materialization_specs.iter().map(|(&id,query)|(id,query))),
        )
    }
}

// CONT380: the checkpoint-epoch physical and semantic authorities are already
// independently admitted. A root can be built directly from that issuer,
// without detouring through a full Revision or a second native row store.
impl RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate> {
    #[cfg(test)]
    pub(crate) fn same_materialization_roots1442(&self,other:&Self)->bool{
        !self.materialization_specs.is_empty()
            &&self.materialization_specs.shares_root_with(&other.materialization_specs)
            &&self.materialization_dependencies.shares_root_with(&other.materialization_dependencies)
            &&self.materializations_by_relation.shares_root_with(&other.materializations_by_relation)
    }

    pub(crate) fn build_native_checkpoint380(
        semantic: kernel_revision::RowlessRevisionCandidate,
        physical: Arc<crate::DirectRelationSetRoot>,
        specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        Self::build_native_checkpoint_impl407(semantic,physical,NativeMaterializationInputs1440::External(specs),registry, None, None, None, None)
    }

    pub(crate) fn admit_native_migration_gamma1048(
        &mut self,
        source: &Self,
        births: &CheckpointCarrierOrigins382,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        if source.gamma_build_policy != GammaBuildPolicy::CompiledExactI64 {
            return Ok(());
        }
        RuntimeRevisionBundle::admit_gamma_primary_pairs(
            &self.materialization_specs,
            &mut self.materializations,
            self.physical.as_ref(),
            &self.physical.relation_roots(),
            &self.revision,
            registry,
            &|relation| self.relation_layouts.get(&relation).copied(),
            GammaBirthAdmission407::CertifiedOrigins(births),
        )?;
        self.gamma_build_policy = GammaBuildPolicy::CompiledExactI64;
        Ok(())
    }

    pub(crate) fn build_native_checkpoint_from_lineage407(
        semantic: kernel_revision::RowlessRevisionCandidate,
        physical: Arc<crate::DirectRelationSetRoot>,
        specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
        lineage: &crate::direct_relation_root::AdmittedCheckpointLineage389,
    ) -> Result<Self, PhysicalExecutionError> {
        let ranks = lineage.admitted_births_for_root407(&physical)?;
        Self::build_native_checkpoint_impl407(semantic,physical,NativeMaterializationInputs1440::External(specs),registry,
            Some(GammaBirthAdmission407::CertifiedCheckpoint(ranks)), None, None, None)
    }

    pub(crate) fn build_native_checkpoint_from_origins1072(
        semantic: kernel_revision::RowlessRevisionCandidate,
        physical: Arc<crate::DirectRelationSetRoot>,
        specs: &[RuntimeMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
        births: &CheckpointCarrierOrigins382,
    ) -> Result<Self, PhysicalExecutionError> {
        births.certify_checkpoint_root1072(&physical)?;
        Self::build_native_checkpoint_impl407(semantic,physical,NativeMaterializationInputs1440::External(specs),registry,
            Some(GammaBirthAdmission407::CertifiedOrigins(births)), None, None, None)
    }

    fn build_native_checkpoint_impl407(
        mut semantic: kernel_revision::RowlessRevisionCandidate,
        physical: Arc<crate::DirectRelationSetRoot>,
        specs:NativeMaterializationInputs1440<'_>,
        registry: &kernel_semantics::SemanticRegistry,
        lineage: Option<GammaBirthAdmission407<'_>>,
        admitted_vmf: Option<RuntimeViolationState>,
        migration_prior: Option<(&Self, &kernel_transport::SchemaMigrationTransport, Option<&crate::direct_relation_root::CertifiedMigrationTargetTransition1193>, bool)>,
        migration_source: Option<(&Self, &kernel_transport::SchemaMigrationTransport)>,
    ) -> Result<Self, PhysicalExecutionError> {
        if semantic.id() != physical.revision()
            || semantic.semantic_context() != physical.semantic_context()
            || physical.relation_count() != semantic.semantic_context().schema.relations().count()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let reader = PinnedDirectRelationRead::bind(physical.as_ref(), semantic.id())?;
        semantic.bind_native_reference_orders1117(&reader).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        if let Some(leaf) = physical.relation_roots().values().next() {
            semantic.bind_equal_schema1076(leaf.occurrence().schema_binding(), registry)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        }
        let violation_state = if let Some(issued) = admitted_vmf {
            if issued.revision != semantic.id()
                || issued.semantic_revision != semantic.semantic_context().revision()
                || &issued.model_rule_witnesses != semantic.model_rule_witnesses() {
                return Err(PhysicalExecutionError::RevisionBindingMismatch);
            }
            issued
        } else {
            let source = PinnedDirectRelationRead::bind(physical.as_ref(), semantic.id())
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
            let measure = kernel_validation::dynamic_violation_measure_from_source(
                semantic.semantic_context(),
                registry,
                semantic.non_relation_view().fields,
                semantic.dense_type_extents(),
                &source,
                semantic.model_rule_witnesses(),
            )?;
            RuntimeViolationState {
                revision: semantic.id(),
                semantic_revision: semantic.semantic_context().revision(),
                measure,
                model_rule_witnesses: semantic.model_rule_witnesses().clone(),
            }
        };
        violation_state.require_zero()?;
        let admit_leaf=|relation|{
            let pinned=physical.pin_relation_epoch307(relation)?;
            if pinned.admitted_b1_source330()?.revision()!=semantic.id(){
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            Ok::<_,PhysicalExecutionError>(pinned.source().layout())
        };
        let layouts=if let Some((prior,transport,Some(delta),_))=migration_prior
            .filter(|(prior,_,_,_)|prior.physical.revision()<physical.revision()){
            if !delta.binds(&prior.physical,&physical)||!physical.admits_inherited_catalog1551(&prior.physical)
                ||transport.target()!=semantic.semantic_context()||prior.relation_layouts.len()!=physical.relation_count(){
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let mut layouts=prior.relation_layouts.clone();
            let proof=prior.physical.try_compare_relation_owners1546(&physical,|relation|{
                use std::ops::ControlFlow;
                let Some(&previous)=layouts.get(&relation)else{
                    return ControlFlow::Break(PhysicalExecutionError::MissingRuntimeRelationBinding(relation));
                };
                match admit_leaf(relation){
                    Ok(layout)=>{
                        if layout!=previous {layouts.insert(relation,layout);}
                        ControlFlow::Continue(())
                    },
                    Err(e)=>ControlFlow::Break(e),
                }
            });
            if let std::ops::ControlFlow::Break(error)=proof{return Err(error);}
            layouts
        }else{
            // Original full/initial formation; no predecessor proof exists.
            let mut layouts=PersistentOrdMap::default();
            for relation in semantic.semantic_context().schema.relations(){
                if layouts.insert(relation.id,admit_leaf(relation.id)?).is_some(){
                    return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
                }
            }
            layouts
        };
        let materialization_specs=match specs{
            NativeMaterializationInputs1440::Source(source)=>source.materialization_specs.clone(),
            NativeMaterializationInputs1440::External(_)=>{
                let mut map=PersistentOrdMap::default();
                for (id,query) in specs.iter(){
                    if map.insert(id,query.clone()).is_some(){return Err(PhysicalExecutionError::DuplicateMaterialization(id));}
                }
                map
            },
        };
        let same_specs=|source:&Self|source.materialization_specs.shares_root_with(&materialization_specs)
            ||source.materialization_specs==materialization_specs;
        let mut materializations = PersistentOrdMap::default();
        if let Some((source, transport)) = migration_source {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1118_deferred_rebind");
            if same_specs(source) {
                for (&id, state) in &source.materializations {
                    if let RuntimeMaterializationState::DeferredPhysicalObservation(view) = state {
                        if let Some(successor) = view.rebind_migration1118(&source.physical, &physical,
                            transport, semantic.schema_binding(), registry)? {
                            materializations.insert(id, RuntimeMaterializationState::DeferredPhysicalObservation(Arc::new(successor)));
                        } else if view.preserves_causal_passthrough1124(transport) {
                            // A fresh producer would erase published chronology. Fail closed.
                            return Err(PhysicalExecutionError::InvalidRevisionTransition);
                        }
                    }
                }
            }
        }
        if let Some((prior, transport, Some(delta), _)) = migration_prior {
            if same_specs(prior) && transport.target() == semantic.semantic_context() {
                for (&id, state) in &prior.materializations {
                    if materializations.contains_key(&id) { continue; }
                    if let RuntimeMaterializationState::DeferredPhysicalObservation(view) = state {
                        if let Some(next) = view.advance_migration1119(&prior.physical, &physical, delta, semantic.schema_binding(), registry)? {
                            materializations.insert(id, RuntimeMaterializationState::DeferredPhysicalObservation(Arc::new(next)));
                        }
                    }
                }
            }
        }
        if let Some(birth_admission) = lineage {
            if let Some((prior, transport, delta, _)) = migration_prior {
                let _phase = cfmd_allocator::AllocationPhase::start("migration1089_gamma_reuse");
                if prior.gamma_build_policy == GammaBuildPolicy::CompiledExactI64
                    && prior.revision.schema_binding().same_authority(semantic.schema_binding())
                    && same_specs(prior)
                    && transport.target() == semantic.semantic_context()
                {
                    let unchanged = |relation| {
                        matches!(transport.relation_slice(relation), Some(kernel_transport::MigrationRelationSlice::Passthrough { relation: original }) if original == relation)
                            && prior.physical.relation(relation).zip(physical.relation(relation))
                                .is_some_and(|(old, new)| Arc::ptr_eq(old, new)
                                    || new.certifies_unchanged_epoch_lift_from(old, semantic.id(), semantic.semantic_context()))
                    };
                    for (&id, state) in &prior.materializations {
                        let RuntimeMaterializationState::GammaPrimary(view) = state else { continue; };
                        if view.kind != GammaPrimaryViewKind::AntiJoin { continue; }
                        let Some(RuntimeMaterializationState::GammaPrimary(peer)) = prior.materializations.get(&view.peer) else {
                            return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
                        };
                        if peer.kind != GammaPrimaryViewKind::Gamma || peer.peer != id
                            || !Arc::ptr_eq(&view.frame, &peer.frame) {
                            return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
                        }
                        let relations = view.frame.relations();
                        if relations.into_iter().all(unchanged) {
                            materializations.insert(id, state.clone());
                            materializations.insert(view.peer, RuntimeMaterializationState::GammaPrimary(Arc::clone(peer)));
                        } else if let (Some(delta), GammaBirthAdmission407::CertifiedOrigins(births)) = (delta, birth_admission) {
                            let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
                            let mut readers: Vec<Arc<dyn kernel_query::gamma_primary_cfmd::GammaPhysicalCarrierReader404>, _> = Vec::new_in(cfmd_allocator::NativeAllocation);
                            let mut touched: [&[kernel_types::StableRowHandle]; 2] = [&[], &[]];
                            let old_views = view.frame.authoritative_views().ok_or_else(invalid)?;
                            for (side, relation) in relations.into_iter().enumerate() {
                                let old_reader = old_views[side].physical_reader404().and_then(|r| r.as_any().downcast_ref::<GammaPhysicalCarrierReader404>()).ok_or_else(invalid)?;
                                let old = prior.physical.relation(relation).ok_or_else(invalid)?;
                                if !Arc::ptr_eq(&old_reader.physical, old) && !old.certifies_unchanged_epoch_lift_from(&old_reader.physical, prior.revision.id(), prior.revision.semantic_context()) { return Err(invalid()); }
                                let authority = physical.relation(relation).ok_or_else(invalid)?;
                                let column = births.certified_birth_column1098(physical.as_ref(), relation)?;
                                readers.push(Arc::new(GammaPhysicalCarrierReader404 { relation, physical: Arc::clone(authority), births: column }));
                                if let Some(edit) = delta.edits().iter().find(|e| e.relation == relation) { touched[side] = &edit.touched; }
                            }
                            let mut readers = readers.into_iter();
                            let readers = [readers.next().ok_or_else(invalid)?, readers.next().ok_or_else(invalid)?];
                            let frame = view.frame.advance_migration_support1099(semantic.id(), readers, touched, semantic.semantic_context())?;
                            for (key, previous) in [(id, view), (view.peer, peer)] {
                                let mut successor = (**previous).clone();
                                successor.frame = Arc::clone(&frame);
                                successor.transition_epoch = successor.transition_epoch.checked_add(1).ok_or_else(invalid)?;
                                materializations.insert(key, RuntimeMaterializationState::GammaPrimary(Arc::new(successor)));
                            }
                        }
                    }
                }
            }
            if migration_prior.is_some_and(|(_, _, _, required)| required)
                && materializations.len() != materialization_specs.len() {
                return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
            }
            RuntimeRevisionBundle::admit_gamma_primary_pairs(
                &materialization_specs,
                &mut materializations,
                physical.as_ref(),
                &physical.relation_roots(),
                &semantic,
                registry,
                &|relation| layouts.get(&relation).copied(),
                birth_admission,
            )?;
        }
        if migration_prior.is_some_and(|(_, _, _, required)| required)
            && materializations.len() != materialization_specs.len() {
            return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
        }
        RuntimeRevisionBundle::compile_remaining_source_materializations380(
            &semantic,
            physical.as_ref(),
            ||specs.iter(),
            registry,
            &|relation| layouts.get(&relation).copied(),
            &mut materializations,
            true,
            match specs{NativeMaterializationInputs1440::External(_)=>None,
                NativeMaterializationInputs1440::Source(root)=>Some(&root.materializations_by_relation)},
        )?;
        let (materialization_dependencies,materializations_by_relation)=match specs{
            NativeMaterializationInputs1440::Source(root)=>(root.materialization_dependencies.clone(),root.materializations_by_relation.clone()),
            NativeMaterializationInputs1440::External(_)=>RuntimeRevisionBundle::materialization_dependency_indexes(&materialization_specs),
        };
        let historical=if let Some((prior,_,Some(delta),_))=migration_prior
            .filter(|(prior,_,_,_)|prior.physical.revision()<physical.revision()){
            if !delta.binds(&prior.physical,&physical){return Err(PhysicalExecutionError::InvalidRevisionTransition);}
            RuntimeHistoricalDerivedIndex::from_sparse_target_floor1568(&prior.historical,&prior.physical,&physical)?
        }else{
            RuntimeHistoricalDerivedIndex::from_current(semantic.id(),physical.relation_roots())
        };
        Ok(Self {
            root_identity: RuntimeRootIdentity {
                root_id: allocate_runtime_root_id()?,
                version: RuntimeRootVersion(0),
            },
            gamma_build_policy: if lineage.is_some() {
                GammaBuildPolicy::CompiledExactI64
            } else {
                GammaBuildPolicy::Generic
            },
            revision: semantic,
            violation_state,
            source_epoch_token403: SourceEpochRootToken403::issue(&(physical)),
            physical,
            relation_layouts: layouts,
            historical,
            materialization_specs,
            materializations,
            materialization_dependencies,
            materializations_by_relation,
        })
    }
}

impl<R> RuntimeRevisionBundle<R> {
    pub(crate) fn materialization_state_source380(
        &self,
        id: kernel_types::MaterializationId,
    ) -> Option<&RuntimeMaterializationState> {
        self.materializations.get(&id)
    }
}
