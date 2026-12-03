/// Read-only physical occurrence source consumed by ACTIVE runtime bootstrap
/// and maintained-query attachment. Exact generational IDs and FIFO order
/// are preserved; the direct implementation owns no native row shadow.
trait RuntimePhysicalOccurrenceRows {
    fn runtime_ordered_relation_rows(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError>;
}

impl RuntimePhysicalOccurrenceRows for PhysicalStore {
    fn runtime_ordered_relation_rows(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
        self.logical_rows_with_handles(relation, layout)
    }
}

impl RuntimePhysicalOccurrenceRows for crate::DirectRelationSetRoot {
    fn runtime_ordered_relation_rows(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
        let root = self.relation(relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        if root.layout() != layout {
            return Err(PhysicalExecutionError::MissingRuntimeRelationBinding(relation));
        }
        root.ordered()
    }
}

/// Reconstructible physical locator derivative of authoritative semantic occurrences.
/// No handle bitcast is accepted here: initial mapping is certified by the
/// snapshot's row-order equality, and successors are advanced by paired,
/// independently allocated logical and physical transition deltas.
impl RuntimeRevisionBundle {
    // The runtime contains no second locator map: every lookup borrows the
    // canonical physical relation root. This guards relation registry/layout
    // completeness without traversing all physical rows during hot prepare.


    pub(crate) fn restore_durable_physical187(
        &mut self,
        image: &kernel_durability::DurablePhysicalTransitionImage,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        if image.target_revision != self.revision.id()
            || image.target_schema_revision != self.revision.semantic_context().schema.revision
            || image.relations.len() != self.physical.relation_roots().len()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        self.restore_durable_physical_relations188(&image.relations, registry)
    }

    pub(crate) fn restore_durable_physical_checkpoint188(
        &mut self,
        image: &kernel_durability::DurablePhysicalCheckpointImage,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        if image.revision != self.revision.id()
            || image.schema_revision != self.revision.semantic_context().schema.revision
            || image.relations.len() != self.physical.relation_roots().len()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        self.restore_durable_physical_relations188(&image.relations, registry)
    }

    fn restore_durable_physical_relations188(
        &mut self,
        relations: &[kernel_durability::DurablePhysicalRelationImage],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        let exact = self.physical.restore_durable_physical187(relations, registry)?;
        for (&relation, authority) in self.physical.relation_roots() {
            let root = exact.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            if root.occurrence() != authority.occurrence() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
            }
        }
        self.physical = exact;
        Ok(())
    }

    fn build_bootstrap_relation_authorities(
        bases: &PersistentOrdMap<SemanticId, RelationBaseWitness>,
        physical: &impl RuntimePhysicalOccurrenceRows,
        layouts: &PersistentOrdMap<SemanticId, LayoutBinding>,
        revision: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PersistentOrdMap<SemanticId, Arc<BootstrapRelationAuthority>>, PhysicalExecutionError> {
        let mut authorities = PersistentOrdMap::default();
        for (relation, witness) in bases {
            let layout = *layouts.get(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
            )?;
            let semantic = witness.occurrence_handles_in_logical_order();
            // The authoritative SharedRelationRows root is immutable for this
            // revision. Borrow its rows across both positional certification
            // and canonical fallback; do not construct a second full owned
            // Vec<Vec<Value>> after B1 witness formation.
            let logical_root = revision.state().model.relations.get_shared(relation);
            let logical_len = logical_root.map_or(0, kernel_model::SharedRelationRows::len);
            let physical_rows = physical.runtime_ordered_relation_rows(*relation, layout)?;
            if semantic.len() != physical_rows.len() || semantic.len() != logical_len {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(*relation));
            }
            let entries = if logical_root.into_iter()
                .flat_map(kernel_model::SharedRelationRows::iter)
                .zip(&physical_rows)
                .all(|(logical, (_, physical_row))| logical == physical_row) {
                semantic.into_iter().zip(physical_rows.into_iter().map(|(id, _)| id))
                    .collect::<Vec<_>>()
            } else {
                let canonicalizer = kernel_query::RelationRowCanonicalizer::compile_bound(
                    witness.result_type().clone(), revision.schema_binding(), registry,
                )?;
                let mut buckets = BTreeMap::<
                    kernel_query::CanonicalRowKey,
                    VecDeque<PhysicalRowId>,
                >::new();
                for (id, row) in physical_rows {
                    let key = canonicalizer.certify_row(&row)?.canonical_key().clone();
                    buckets.entry(key).or_default().push_back(id);
                }
                semantic.into_iter()
                    .zip(logical_root.into_iter().flat_map(kernel_model::SharedRelationRows::iter))
                    .map(|(occurrence, row)| {
                    let key = canonicalizer.certify_row(row)?.canonical_key().clone();
                    let location = buckets.get_mut(&key).and_then(VecDeque::pop_front)
                        .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(*relation))?;
                    Ok((occurrence, location))
                }).collect::<Result<Vec<_>, PhysicalExecutionError>>()?
            };
            let len=entries.len();
            let bridge=crate::direct_relation_root::NativePhysicalLocations1655::from_sorted_compact_stream1655(
                entries.into_iter(),len,Default::default(),
            ).ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(*relation))?;
            authorities.insert(
                *relation,
                Arc::new(BootstrapRelationAuthority {
                    base: witness.clone(),
                    locations: bridge,
                }),
            );
        }
        Ok(authorities)
    }

    fn relation_base(&self, relation: SemanticId) -> Option<&RelationBaseWitness> {
        self.physical.relation_roots()
            .get(&relation)
            .map(|authority| authority.occurrence())
    }

    fn relation_bases_snapshot(&self) -> PersistentOrdMap<SemanticId, RelationBaseWitness> {
        self.physical.relation_roots()
            .iter()
            .map(|(&relation, authority)| (relation, authority.occurrence().clone()))
            .collect()
    }
}

impl<R> RuntimeRevisionBundle<R> {
    pub(crate) fn certify_relation_layout_registry(&self) -> Result<(), PhysicalExecutionError> {
        if self.relation_layouts.len() != self.physical.relation_count() {
            return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
        }
        for (&relation, authority) in self.physical.relation_roots() {
            if self.relation_layouts.get(&relation) != Some(&authority.layout()) {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
            }
        }
        Ok(())
    }
}
