/// One FIFO durable owner. A migration lease borrows its admission lane;
/// the parked head retains its ticket and the holder never advances it.
#[derive(Debug)]
struct DurableAdmission1090<T> {
    next: std::sync::atomic::AtomicU64,
    serving: std::sync::atomic::AtomicU64,
    waiters: [AdmissionWaitBucket1091; ADMISSION_WAIT_BUCKETS1091],
    lane: Mutex<AdmissionLane1098>,
    lane_wake: std::sync::Condvar,
    // One runtime-wide reservation owner, including stale pins from prior leases.
    preview_budget1252: Arc<kernel_query::CoveredPreviewBudget1252>,
    // A distinct already-capped bootstrap class, now shared across builds
    // and after publication for the life of earlier retained B1 allocations.
    bootstrap_query_budget1332:Arc<kernel_query::CoveredPreviewBudget1252>,
    store: Mutex<T>,
}
const ADMISSION_WAIT_BUCKETS1091: usize = 16;
#[derive(Debug)]
struct AdmissionWaitBucket1091 {
    sleep: Mutex<()>,
    wake: std::sync::Condvar,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct AdmissionCost1098 {
    records: usize,
    coordinates: usize,
    bytes: u64,
    work: usize,
}
impl AdmissionCost1098 {
    fn capacity1112() -> Self {
        Self { records: MIGRATION_SUFFIX_RECORDS1090, coordinates: MIGRATION_SUFFIX_MUTATIONS1090,
            bytes: MIGRATION_SUFFIX_BYTES1090, work: MIGRATION_SUFFIX_FANOUT_UNITS1090 }
    }
    fn refund1112(&mut self, cost: Self) {
        self.records += cost.records;
        self.coordinates += cost.coordinates;
        self.bytes += cost.bytes;
        self.work += cost.work;
        assert!(self.fits(Self::capacity1112()), "lease refund exceeds issued capacity");
    }
    fn fits(self, left: Self) -> bool {
        self.records <= left.records && self.coordinates <= left.coordinates && self.bytes <= left.bytes && self.work <= left.work
    }
    fn consume(&mut self, cost: Self) {
        debug_assert!(cost.fits(*self));
        self.records -= cost.records; self.coordinates -= cost.coordinates;
        self.bytes -= cost.bytes; self.work -= cost.work;
    }
}
/// Durable guard history is retained and indexed even when the realized
/// relation/model effect has no corresponding changed coordinate.
fn migration_guard_coordinates_i0012(intent: &DurableTransactionIntent) -> usize {
    intent.causal_observation_groups().iter().fold(
        intent.causal_observations().len().saturating_add(intent.relational_causal_observations().len()), |count, group| {
            count.saturating_add(1).saturating_add(group.observed_fields.len())
        },
    )
}

/// A finite observation type may refer only to a lexically enclosing,
/// constructor-guarded binder. Keep the nearest binder on shadowing.
#[derive(Default)]
struct ObservationTypeWork1150 { recursive: bool, visits: usize }
fn migration_observation_type_i0019(ty: &kernel_schema::TypeExpr) -> Option<ObservationTypeWork1150> {
    fn visit(ty: &kernel_schema::TypeExpr, depth: usize,
        binders: &mut Vec<(kernel_schema::TypeVar, usize), cfmd_allocator::MetadataAllocation>,
        work: &mut ObservationTypeWork1150) -> Option<()> {
        use kernel_schema::TypeExpr::*;
        work.visits = work.visits.saturating_add(1);
        let child_depth = depth.saturating_add(1);
        match ty {
            Scalar(_) => (),
            Product(fields) | Sum(fields) => for ty in fields.values() { visit(ty, child_depth, binders, work)?; },
            Option(inner) | Seq(inner) | Set { element: inner, .. } | Bag { element: inner, .. } =>
                visit(inner, child_depth, binders, work)?,
            Map { key, value, .. } => { visit(key, child_depth, binders, work)?; visit(value, child_depth, binders, work)?; },
            Mu { binder, body } => {
                work.recursive = true;
                binders.push((*binder, depth));
                visit(body, depth, binders, work)?;
                binders.pop();
            }
            Var(var) => {
                work.recursive = true;
                let (distance, (_, binder_depth)) = binders.iter().rev().enumerate().find(|(_, (id, _))| id == var)?;
                if depth <= *binder_depth { return None; }
                work.visits = work.visits.saturating_add(distance + 1);
            }
        }
        Some(())
    }
    let mut work = ObservationTypeWork1150::default();
    visit(ty, 0, &mut Vec::new_in(cfmd_allocator::MetadataAllocation), &mut work)?;
    Some(work)
}

/// Non-product observations emit at most the sum of input scan occurrences
/// plus one identity row for each global aggregate. Keep syntactic scan multiplicity, even
/// when the canonical forest interns identical subexpressions.
type ObservationOrigins1149 = Vec<(SemanticId, usize), cfmd_allocator::MetadataAllocation>;
type ObservationColumns1149 = Vec<ObservationOrigins1149, cfmd_allocator::MetadataAllocation>;
struct MigrationObservationShapeI0019<'q> {
    scans: Vec<SemanticId, cfmd_allocator::MetadataAllocation>,
    cells: usize,
    nodes: usize,
    quotient_nodes: usize,
    empty_group_nodes: usize,
    exact_sum_nodes: usize,
    variable_payload: bool,
    recursive_payload: bool,
    recursive_type_work: usize,
    unmetered_order_boundary: bool,
    scalar_order_nodes1151: usize,
    keys: Vec<(SemanticId, usize, SemanticId), cfmd_allocator::MetadataAllocation>,
    constants: Vec<(SemanticId, &'q Value), cfmd_allocator::MetadataAllocation>,
}
impl<'q> MigrationObservationShapeI0019<'q> {
    fn i64_order_origin1151(schema: &kernel_schema::Schema, origins: &ObservationOrigins1149) -> bool {
        !origins.is_empty() && origins.iter().all(|&(relation, column)| {
            schema.relation(relation).and_then(|def| def.columns.get(column))
                == Some(&kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::I64))
        })
    }
    fn order_boundary1151(&mut self, schema: &kernel_schema::Schema, origins: &ObservationOrigins1149,
        ordering: SemanticId, constant: Option<&Value>) {
        // Structural orderings are not a primitive I64 comparison even when
        // reached through a projection. Keep their admission closed here.
        if Self::i64_order_origin1151(schema, origins)
            && schema.structural_ordering(ordering).is_none()
            && constant.is_none_or(|value| matches!(value, Value::I64(_))) {
            self.scalar_order_nodes1151 = self.scalar_order_nodes1151.saturating_add(1);
        } else {
            self.unmetered_order_boundary = true;
        }
    }
    fn bind(&mut self, origins: &ObservationOrigins1149, eq: SemanticId) {
        self.keys.extend(origins.iter().map(|&(relation, column)| (relation, column, eq)));
    }
    fn visit(&mut self, query: &'q RelExpr, schema: &kernel_schema::Schema) -> Option<ObservationColumns1149> {
        let columns = match query {
            RelExpr::Scan(relation) => {
                let def = schema.relation(*relation)?;
                for ty in &def.columns {
                    let work = migration_observation_type_i0019(ty)?;
                    if work.recursive {
                        self.recursive_payload = true;
                        self.recursive_type_work = self.recursive_type_work.saturating_add(work.visits);
                    }
                }
                self.scans.push(*relation);
                self.variable_payload |= def.columns.iter().any(|ty| !matches!(ty, kernel_schema::TypeExpr::Scalar(
                    kernel_schema::ScalarType::Unit | kernel_schema::ScalarType::Bool
                    | kernel_schema::ScalarType::I64 | kernel_schema::ScalarType::F64
                    | kernel_schema::ScalarType::LiveEntityRef(_) | kernel_schema::ScalarType::HistoricalEntityId(_))));
                let equivalences = match &def.semantics {
                    kernel_schema::RelationSemantics::Set { column_equivalences }
                    | kernel_schema::RelationSemantics::Bag { column_equivalences } => column_equivalences,
                };
                let mut columns = Vec::new_in(cfmd_allocator::MetadataAllocation);
                for (column, &eq) in equivalences.iter().enumerate() {
                    let mut origins = Vec::new_in(cfmd_allocator::MetadataAllocation);
                    origins.push((*relation, column));
                    self.bind(&origins, eq);
                    columns.push(origins);
                }
                columns
            }
            RelExpr::FilterEqConst { input, column, equivalence, value } => {
                let columns = self.visit(input, schema)?;
                self.bind(columns.get(*column)?, *equivalence);
                self.constants.push((*equivalence, value));
                columns
            }
            RelExpr::FilterEqColumns { input, left_column, right_column, equivalence } => {
                let columns = self.visit(input, schema)?;
                self.bind(columns.get(*left_column)?, *equivalence);
                self.bind(columns.get(*right_column)?, *equivalence);
                columns
            }
            RelExpr::FilterOrderConst { input, column, ordering, value, .. } => {
                let columns = self.visit(input, schema)?;
                self.order_boundary1151(schema, columns.get(*column)?, *ordering, Some(value));
                columns
            }
            RelExpr::PromoteToBag(input) => self.visit(input, schema)?,
            RelExpr::Project { input, columns } => {
                let source = self.visit(input, schema)?;
                let mut projected = Vec::new_in(cfmd_allocator::MetadataAllocation);
                for column in columns { projected.push(source.get(*column)?.clone()); }
                projected
            }
            RelExpr::Distinct { input, column_equivalences } => {
                let columns = self.visit(input, schema)?;
                if columns.len() != column_equivalences.len() { return None; }
                for (origins, &eq) in columns.iter().zip(column_equivalences) { self.bind(origins, eq); }
                self.quotient_nodes = self.quotient_nodes.saturating_add(1);
                columns
            }
            RelExpr::TopKWithTies { input, column, ordering, .. } => {
                let columns = self.visit(input, schema)?;
                self.order_boundary1151(schema, columns.get(*column)?, *ordering, None);
                self.quotient_nodes = self.quotient_nodes.saturating_add(1);
                columns
            }
            RelExpr::Union { left, right } | RelExpr::Difference { left, right } => {
                let mut left = self.visit(left, schema)?;
                let right = self.visit(right, schema)?;
                if left.len() != right.len() { return None; }
                self.quotient_nodes = self.quotient_nodes.saturating_add(1);
                for (a, b) in left.iter_mut().zip(right) { a.extend(b); a.sort_unstable(); a.dedup(); }
                left
            }
            RelExpr::AntiJoin { left, right, left_column, right_column, equivalence } => {
                let left = self.visit(left, schema)?;
                let right = self.visit(right, schema)?;
                self.bind(left.get(*left_column)?, *equivalence);
                self.bind(right.get(*right_column)?, *equivalence);
                self.quotient_nodes = self.quotient_nodes.saturating_add(1);
                left
            }
            RelExpr::Group { input, group_columns, group_equivalences, aggregate } => {
                let input = self.visit(input, schema)?;
                self.quotient_nodes = self.quotient_nodes.saturating_add(1);
                if group_columns.is_empty() { self.empty_group_nodes = self.empty_group_nodes.saturating_add(1); }
                if let kernel_query::AggregateSpec::ExactF64Sum { value_column, .. } = aggregate {
                    input.get(*value_column)?;
                    self.exact_sum_nodes = self.exact_sum_nodes.saturating_add(1);
                }
                if group_columns.len() != group_equivalences.len() { return None; }
                let mut columns = Vec::new_in(cfmd_allocator::MetadataAllocation);
                for (&column, &eq) in group_columns.iter().zip(group_equivalences) {
                    let origins = input.get(column)?;
                    self.bind(origins, eq);
                    columns.push(origins.clone());
                }
                columns.push(Vec::new_in(cfmd_allocator::MetadataAllocation));
                columns
            }
            _ => return None,
        };
        self.cells = self.cells.saturating_add(columns.len());
        self.nodes = self.nodes.saturating_add(1);
        Some(columns)
    }
    fn scan_uses(&self, relation: SemanticId) -> usize {
        self.scans.partition_point(|r| *r <= relation) - self.scans.partition_point(|r| *r < relation)
    }
}
fn migration_relational_shape_i0012<'q>(query: &'q RelExpr, schema: &kernel_schema::Schema)
    -> Option<MigrationObservationShapeI0019<'q>> {
    let mut shape = MigrationObservationShapeI0019 { scans: Vec::new_in(cfmd_allocator::MetadataAllocation),
        cells: 0, nodes: 0, quotient_nodes: 0, empty_group_nodes: 0, exact_sum_nodes: 0, variable_payload: false,
        recursive_payload: false, recursive_type_work: 0, unmetered_order_boundary: false, scalar_order_nodes1151: 0,
        keys: Vec::new_in(cfmd_allocator::MetadataAllocation), constants: Vec::new_in(cfmd_allocator::MetadataAllocation) };
    shape.visit(query, schema)?;
    // Payload recursion is charged by canonical equality traversal. An
    // ordered boundary is independent only for a proven primitive I64 key.
    if shape.recursive_payload && shape.unmetered_order_boundary { return None; }
    shape.scans.sort_unstable();
    shape.keys.sort_unstable();
    shape.keys.dedup();
    Some(shape)
}

/// Virtual stale prefixes commute only across disjoint canonical write classes.
fn migration_stale_prefix_supported_i0015(observation: &RuntimeRelationalCausalObservation,
    schema: &kernel_schema::Schema) -> bool {
    migration_relational_shape_i0012(observation.capsule.query(), schema).is_some()
        && observation.intent_prefix.segments_oldest_first().iter().all(|segment| {
            segment.iter().all(|mutation| mutation.object_field_writes.is_empty()
                && schema.object(mutation.relation).is_none()
                && schema.owned_relationship(mutation.relation).is_none()
                && schema.relation(mutation.relation).is_some_and(|relation| relation.columns.iter().all(|ty| matches!(ty,
                    kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::Unit | kernel_schema::ScalarType::Bool
                        | kernel_schema::ScalarType::I64 | kernel_schema::ScalarType::F64 | kernel_schema::ScalarType::Text
                        | kernel_schema::ScalarType::HistoricalEntityId(_))))))
        })
}

/// The extended prefix algebra is non-product and annotation-free. Its
/// relation-class certificate additionally needs the source-pinned identity
/// and incidence history certificate, never merely this shape check.
fn migration_reference_prefix_shape_i0017(observation: &RuntimeRelationalCausalObservation,
    schema: &kernel_schema::Schema) -> bool {
    migration_relational_shape_i0012(observation.capsule.query(), schema).is_some()
        && observation.intent_prefix.segments_oldest_first().iter().all(|segment| {
            segment.iter().all(|mutation| mutation.object_field_writes.is_empty()
                && migration_relational_shape_i0012(&RelExpr::Scan(mutation.relation), schema).is_some())
        })
}

fn migration_reference_prefix_required_i0017(observations: &[RuntimeRelationalCausalObservation],
    schema: &kernel_schema::Schema) -> bool {
    observations.iter().any(|observation| !observation.intent_prefix.is_empty()
        && !migration_stale_prefix_supported_i0015(observation, schema)
        && migration_reference_prefix_shape_i0017(observation, schema))
}

fn migration_stale_prefix_admitted_i0017(observation: &RuntimeRelationalCausalObservation,
    schema: &kernel_schema::Schema, reference_history_certified: bool) -> bool {
    migration_stale_prefix_supported_i0015(observation, schema)
        || (reference_history_certified && migration_reference_prefix_shape_i0017(observation, schema))
}

struct MigrationPrefixClassFrameI0015 {
    classes: Vec<(SemanticId, kernel_query::CanonicalRowKey), cfmd_allocator::MetadataAllocation>,
    max_key_work: usize,
    cost: AdmissionCost1098,
}
impl MigrationPrefixClassFrameI0015 {
    fn row_key(relation: SemanticId, row: &kernel_query::Row,
        context: &kernel_schema::SemanticContext, registry: &kernel_semantics::SemanticRegistry,
        cost: &mut AdmissionCost1098,
    ) -> Result<(kernel_query::CanonicalRowKey, usize), DurableRuntimeCommitError> {
        let definition = context.schema.relation(relation)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let equivalences = match &definition.semantics {
            kernel_schema::RelationSemantics::Set { column_equivalences }
            | kernel_schema::RelationSemantics::Bag { column_equivalences } => column_equivalences,
        };
        if row.len() != equivalences.len() { return Err(PhysicalExecutionError::Query(kernel_query::RelQueryError::EquivalenceArityMismatch).into()); }
        let mut units = 1usize;
        let key = kernel_query::CanonicalRowKey::try_from_iter(row.iter().zip(equivalences).map(|(value, &eq)| {
            let (atom, traversal) = registry.canonical_equivalence_key_with_work1150(context, eq, value)
                .map_err(kernel_query::RelQueryError::from).map_err(PhysicalExecutionError::Query)?;
            let bytes = kernel_durability::checkpoint_value_encoded_len(value)
                .map_err(DurabilityError::Encode).map_err(DurableRuntimeCommitError::PrepareDurability)?;
            cost.bytes = cost.bytes.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
            units = units.saturating_add(kernel_semantics::semantic_value_work_estimate(value).total_units())
                .saturating_add(kernel_semantics::canonical_eq_key_work_estimate(&atom).total_units())
                .saturating_add(traversal.recursive_units());
            Ok::<_, DurableRuntimeCommitError>(atom)
        }))?;
        cost.work = cost.work.saturating_add(units);
        cost.coordinates = cost.coordinates.saturating_add(1);
        Ok((key, units))
    }
    fn new(observation: &RuntimeRelationalCausalObservation,
        context: &kernel_schema::SemanticContext, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, DurableRuntimeCommitError> {
        let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0015_prefix_class_frame");
        let mut frame = Self { classes: Vec::new_in(cfmd_allocator::MetadataAllocation),
            max_key_work: 1, cost: AdmissionCost1098::default() };
        for segment in observation.intent_prefix.segments_oldest_first() {
            for mutation in segment {
                frame.cost.work = frame.cost.work.saturating_add(1);
                for row in mutation.removed.iter().chain(&mutation.inserted) {
                    let (key, units) = Self::row_key(mutation.relation, row, context, registry, &mut frame.cost)?;
                    frame.max_key_work = frame.max_key_work.max(units);
                    frame.classes.push((mutation.relation, key));
                }
            }
        }
        let comparisons = frame.classes.len().saturating_mul(Self::search_work(frame.classes.len()));
        frame.cost.work = frame.cost.work.saturating_add(comparisons.saturating_mul(frame.max_key_work));
        frame.classes.sort_unstable();
        frame.classes.dedup();
        Ok(frame)
    }
    fn search_work(len: usize) -> usize { (usize::BITS - len.max(1).leading_zeros()) as usize + 2 }
    fn conflicts(&mut self, deltas: &BTreeMap<SemanticId, RelationDelta>,
        context: &kernel_schema::SemanticContext, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, DurableRuntimeCommitError> {
        for (&relation, delta) in deltas {
            let start = self.classes.partition_point(|(r, _)| *r < relation);
            let end = self.classes.partition_point(|(r, _)| *r <= relation);
            self.cost.work = self.cost.work.saturating_add(2 * Self::search_work(self.classes.len()));
            if start == end { continue; }
            let classes = &self.classes[start..end];
            let comparisons = Self::search_work(classes.len());
            for row in delta.removed.iter().chain(&delta.inserted) {
                let (key, units) = Self::row_key(relation, row, context, registry, &mut self.cost)?;
                self.cost.work = self.cost.work.saturating_add(comparisons.saturating_mul(units.max(self.max_key_work)));
                if classes.binary_search_by(|(_, candidate)| candidate.cmp(&key)).is_ok() { return Ok(true); }
            }
        }
        Ok(false)
    }
}

fn migration_relational_observations_supported_i0012(
    observations: &[RuntimeRelationalCausalObservation], schema: &kernel_schema::Schema,
    source_revision: RevisionId, reference_history_certified: bool,
) -> bool {
    if (observations.len() == 1 && observations[0].is_native_count_origin1157(schema))
        || RuntimeRelationalCausalObservation::admits_native_count_pair1158(observations,schema)
        || RuntimeRelationalCausalObservation::admits_native_mixed1159(observations,schema) {
        return true;
    }
    if observations.iter().any(|o| o.forest_cohort_receipt732.is_some_and(|r| r.native_source1160.is_some())) {
        let mut groups = BTreeMap::<[u8;32],Vec<&RuntimeRelationalCausalObservation>>::new();
        for o in observations {
            let Some(receipt) = o.forest_cohort_receipt732.filter(|r| r.native_source1160.is_some()) else { return false; };
            if o.observed_revision > source_revision { return false; }
            groups.entry(receipt.group_commitment).or_default().push(o);
        }
        return groups.values_mut().all(|group| {
            group.sort_by_key(|o| o.forest_cohort_receipt732.unwrap().root_index);
            RuntimeRelationalCausalObservation::admits_native_cohort1160(group,schema)
        });
    }
    observations.iter().all(|observation| {
        (observation.intent_prefix.is_empty() || observation.observed_revision == source_revision
            || migration_stale_prefix_admitted_i0017(observation, schema, reference_history_certified))
            && observation.plan_factor_count_proof700.is_none()
            && observation.multi_root_count_proof703.is_none()
            && observation.mixed_count_sum_proof707.is_none()
            && observation.forest_cohort_receipt732.is_none()
            && migration_relational_shape_i0012(observation.capsule.query(), schema).is_some()
    })
}

/// Row-local expressions preserve variable payloads, including repeated columns.
/// Measure pinned endpoints and realized historical carrier rows, not client capsules.
#[derive(Default)]
struct MigrationObservationMassI0019 {
    max_cell_bytes: usize,
    visited_bytes: usize,
    max_cell_work: usize,
    visited_work: usize,
    history_rows: usize,
}
type ObservationMassContext1149<'a, 'q> = (&'a MigrationObservationShapeI0019<'q>, &'a kernel_schema::SemanticContext, &'a kernel_semantics::SemanticRegistry);
impl MigrationObservationMassI0019 {
    fn key(&mut self, value: &Value, eq: SemanticId, context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry) -> Result<(), kernel_query::RelQueryError> {
        let (key, traversal) = registry.canonical_equivalence_key_with_work1150(context, eq, value)
            .map_err(|_| kernel_query::RelQueryError::InvalidRevisionTransition)?;
        let payload = kernel_semantics::semantic_value_work_estimate(value).total_units()
            .saturating_add(kernel_semantics::canonical_eq_key_work_estimate(&key).total_units());
        let units = payload.saturating_add(traversal.recursive_units());
        self.max_cell_work = self.max_cell_work.max(units);
        self.max_cell_bytes = self.max_cell_bytes.max(payload);
        self.visited_work = self.visited_work.saturating_add(units);
        Ok(())
    }
    fn visit_bound(&mut self, relation: SemanticId, row: &[Value], (shape, context, registry): ObservationMassContext1149<'_, '_>) -> Result<(), kernel_query::RelQueryError> {
        self.visit(row)?;
        let start = shape.keys.partition_point(|(r, _, _)| *r < relation);
        let end = shape.keys.partition_point(|(r, _, _)| *r <= relation);
        for &(_, column, eq) in &shape.keys[start..end] {
            self.key(row.get(column).ok_or(kernel_query::RelQueryError::InvalidRevisionTransition)?, eq, context, registry)?;
        }
        Ok(())
    }
    fn visit_prefix_other1150(&mut self, relation: SemanticId, row: &[Value],
        context: &kernel_schema::SemanticContext, registry: &kernel_semantics::SemanticRegistry) -> Result<(), kernel_query::RelQueryError> {
        self.visit(row)?;
        let definition = context.schema.relation(relation).ok_or(kernel_query::RelQueryError::InvalidRevisionTransition)?;
        let equivalences = match &definition.semantics {
            kernel_schema::RelationSemantics::Set { column_equivalences }
            | kernel_schema::RelationSemantics::Bag { column_equivalences } => column_equivalences,
        };
        if row.len() != definition.columns.len() || row.len() != equivalences.len() {
            return Err(kernel_query::RelQueryError::EquivalenceArityMismatch);
        }
        for ((ty, &eq), value) in definition.columns.iter().zip(equivalences).zip(row) {
            let type_work = migration_observation_type_i0019(ty).ok_or(kernel_query::RelQueryError::InvalidRevisionTransition)?;
            if type_work.recursive {
                self.visited_work = self.visited_work.saturating_add(type_work.visits);
                self.key(value, eq, context, registry)?;
            }
        }
        Ok(())
    }
    fn visit(&mut self, row: &[Value]) -> Result<(), kernel_query::RelQueryError> {
        for value in row {
            let (bytes, work) = match value {
                Value::Text(text) => {
                    let bytes = kernel_durability::checkpoint_text_encoded_len(text)
                        .map_err(|_| kernel_query::RelQueryError::InvalidRevisionTransition)?;
                    (bytes, bytes)
                }
                Value::Unit | Value::Bool(_) | Value::I64(_) | Value::F64Bits(_)
                | Value::LiveEntityRef { .. } | Value::HistoricalEntityId { .. } => continue,
                _ => {
                    let encoded = kernel_durability::checkpoint_value_encoded_len(value)
                        .map_err(|_| kernel_query::RelQueryError::InvalidRevisionTransition)?;
                    let structural = kernel_semantics::semantic_value_work_estimate(value);
                    // Stored Bag counts stay counts; charge recursive key and ordered collection work.
                    let units = structural.total_units().saturating_add(encoded);
                    let comparisons = structural.value_nodes.max(1).ilog2() as usize + 1;
                    (encoded.saturating_add(structural.value_nodes.saturating_mul(32)),
                        units.saturating_mul(comparisons))
                }
            };
            self.max_cell_bytes = self.max_cell_bytes.max(bytes);
            self.max_cell_work = self.max_cell_work.max(work);
            self.visited_bytes = self.visited_bytes.saturating_add(bytes);
            self.visited_work = self.visited_work.saturating_add(work);
        }
        Ok(())
    }
    fn history(&mut self, receipt: &DurableRevisionEffectRecord, relation: SemanticId, scan_uses: usize, measure_payload: Option<ObservationMassContext1149<'_, '_>>)
        -> Result<(), kernel_query::RelQueryError> {
        let (mutations, carrier) = match &receipt.change {
            DurableRevisionChange::RelationData { relation_mutations, carrier_effect, .. }
            | DurableRevisionChange::MixedRevision { relation_mutations, carrier_effect, .. } =>
                (relation_mutations, carrier_effect),
            _ => return Err(kernel_query::RelQueryError::InvalidRevisionTransition),
        };
        if let Some(carrier) = carrier {
            for mutation in carrier.mutations().iter().filter(|m| m.owner() == kernel_model::CarrierOwner::Relation(relation)) {
                for row in [mutation.previous(), mutation.replacement()].into_iter().flatten() {
                    if let Some(binding) = measure_payload { self.visit_bound(relation, row.relation_row().ok_or(kernel_query::RelQueryError::InvalidRevisionTransition)?, binding)?; }
                    self.history_rows = self.history_rows.saturating_add(scan_uses);
                }
            }
        } else {
            for mutation in mutations.iter().filter(|m| m.relation == relation) {
                for row in mutation.removed.iter().chain(&mutation.inserted) {
                    if let Some(binding) = measure_payload { self.visit_bound(relation, row, binding)?; }
                    self.history_rows = self.history_rows.saturating_add(scan_uses);
                }
            }
        }
        Ok(())
    }
    fn charge(&self, rows: usize, cells: usize, nodes: usize, comparisons: usize, query_bytes: usize) -> (usize, u64) {
        let payload = self.max_cell_bytes.max(query_bytes);
        let payload_work = self.max_cell_work.max(payload);
        let extent = rows.saturating_add(self.history_rows);
        let visits = extent.saturating_mul(self.history_rows.saturating_add(1));
        let work = visits.saturating_mul(cells.saturating_add(nodes).max(1))
            .saturating_mul(comparisons).saturating_mul(payload_work).saturating_mul(8)
            .saturating_add(self.visited_work).saturating_add(query_bytes);
        let bytes = extent.saturating_mul(cells.max(1)).saturating_mul(payload)
            .saturating_add(query_bytes);
        (work, u64::try_from(bytes).unwrap_or(u64::MAX))
    }
}

/// Stale annotated writes to existing objects use the same exact Γ frame
/// and mapped-field P08 certificate as an ordinary HEAD write. Pin the
/// semantic identities of their owners and live-reference endpoints too:
/// equal values after entity/membership ABA are not a valid source frame.
struct StaleObjectFieldFrameI0014 {
    coordinates: BTreeSet<RuntimeHistoryCoordinate>,
    cost: AdmissionCost1098,
}

fn stale_object_field_frame_i0014(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    mutations: &[RevisionRelationMutation<'_>], delta: &DurableModelDelta,
) -> Option<StaleObjectFieldFrameI0014> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0014_stale_object_frame");
    if mutations.iter().all(|m| m.object_field_writes.is_empty()) || !model_delta_is_field_only(delta) {
        return None;
    }
    let revision = formation.rowless_revision();
    let schema = &revision.semantic_context().schema;
    let view = revision.non_relation_view();
    let mut participants = BTreeSet::new();
    let mut cost = AdmissionCost1098::default();
    for mutation in mutations.iter().filter(|m| !m.object_field_writes.is_empty()) {
        let object = schema.object(mutation.relation)?;
        for write in mutation.object_field_writes {
            if schema.field(write.field)?.owner != object.entity_type
                || schema.relation_column_ordinal(mutation.relation, write.field).is_none()
                || !view.fields.contains_key(&(write.field, write.owner)) { return None; }
            participants.insert((object.entity_type, write.owner));
            cost.work = cost.work.saturating_add(3);
        }
    }
    // No source-relative birth/death or unproven new owner: all fields in
    // this residual replace an existing coordinate. The existing publisher
    // independently validates the canonical annotation and Physical change.
    for patch in &delta.fields {
        let definition = schema.field(patch.field)?;
        let old = view.fields.get(&(patch.field, patch.owner))?;
        let new = patch.value.as_ref()?;
        participants.insert((definition.owner, patch.owner));
        for value in [old, new] {
            value.visit_typed_live_refs_i0003(&mut |kind, entity| {
                participants.insert((kind, entity));
                cost.work = cost.work.saturating_add(1);
            });
        }
        cost.work = cost.work.saturating_add(3);
    }
    let mut coordinates = BTreeSet::new();
    for (kind, entity) in participants {
        if !view.lifecycle.entities.contains(&entity) || !revision.dense_type_extents().contains(entity, kind) {
            return None;
        }
        coordinates.insert(RuntimeHistoryCoordinate::LifecycleEntity { entity });
        for (&carrier, members) in view.carriers.iter() {
            cost.work = cost.work.saturating_add(1);
            if members.contains(&entity) {
                coordinates.insert(RuntimeHistoryCoordinate::CarrierMember { carrier, entity });
            }
        }
        cost.work = cost.work.saturating_add(2);
    }
    cost.coordinates = coordinates.len();
    cost.work = cost.work.saturating_add(coordinates.len());
    Some(StaleObjectFieldFrameI0014 { coordinates, cost })
}

struct PreparedRelationalObservationChargeI0012 {
    source_revision: RevisionId,
    observations: Vec<kernel_durability::DurableRelationalCausalObservation>,
    cost: AdmissionCost1098,
}

/// Source-bound charge for independently reconstructed HEAD cohorts.
/// Owners, oracle graphs, projections and root receipts have separate costs.
#[derive(Default)]
struct NativeCohortMeter1161 {
    owners: BTreeSet<(usize,usize,Vec<u8>)>,
    oracle_graphs: BTreeSet<(usize,Vec<u8>)>,
    oracle_groups: BTreeSet<(usize,Vec<u8>,Vec<usize>)>,
    source_rosters: BTreeSet<(usize,SemanticId)>,
}
impl NativeCohortMeter1161 {
    fn charge(&mut self, capsule: &RelCausalCapsule,
        source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        cost: &mut AdmissionCost1098,
    ) -> Result<(), DurableRuntimeCommitError> {
        self.charge_counts1162(capsule,&source.source_semantic_context460().schema,
            |relation| source.root().physical.relation(relation).map(|physical| physical.logical_row_count()),cost)
    }

    fn charge_counts1162(&mut self, capsule: &RelCausalCapsule, schema: &kernel_schema::Schema,
        rows_at: impl Fn(SemanticId) -> Option<usize>, cost: &mut AdmissionCost1098,
    ) -> Result<(), DurableRuntimeCommitError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let (forest,_,_,_,_) = capsule.forest_source_route732().ok_or_else(invalid)?;
        let owner = capsule.native_factor_owner_route1161().ok_or_else(invalid)?;
        let mixed = capsule.query().is_native_mixed_shape1159(schema);
        if !mixed && !capsule.query().is_native_count_shape1157(schema) { return Err(invalid().into()); }
        let RelExpr::Group { input, group_columns, .. } = capsule.query() else { return Err(invalid().into()); };
        let graph = kernel_durability::canonical_rel_expr_identity(input).map_err(|_| invalid())?;
        let query = kernel_durability::canonical_rel_expr_identity(capsule.query()).map_err(|_| invalid())?;
        let mut extent = 0usize;
        for relation in input.scan_relations() {
            let rows = rows_at(relation).ok_or_else(invalid)?;
            extent = extent.saturating_add(rows);
            if self.source_rosters.insert((forest,relation)) {
                let width = schema.relation(relation).ok_or_else(invalid)?.columns.len();
                cost.work = cost.work.saturating_add(rows.saturating_mul(width+2).saturating_mul(64));
                cost.bytes = cost.bytes.saturating_add(u64::try_from(rows.saturating_mul(width+2).saturating_mul(64)).unwrap_or(u64::MAX));
            }
        }
        // Include both sides even if scan_relations deduplicates a self join.
        if !mixed {
            let RelExpr::JoinEq {left,right,..} = input.as_ref() else { return Err(invalid().into()); };
            if left == right { extent = extent.max(1).saturating_mul(2); }
        }
        let extent = extent.max(1);
        let log = extent.ilog2() as usize+1;
        if self.owners.insert((forest,owner,graph.clone())) {
            cost.work = cost.work.saturating_add(extent.saturating_mul(log).saturating_mul(256));
            cost.bytes = cost.bytes.saturating_add(u64::try_from(extent.saturating_mul(768)).unwrap_or(u64::MAX));
        }
        if self.oracle_graphs.insert((forest,graph.clone())) {
            cost.work = cost.work.saturating_add(extent.saturating_mul(log).saturating_mul(128));
            cost.bytes = cost.bytes.saturating_add(u64::try_from(extent.saturating_mul(384)).unwrap_or(u64::MAX));
        }
        if self.oracle_groups.insert((forest,graph,group_columns.clone())) {
            // The mixed oracle computes both aggregates even for COUNT alone.
            let limb_work = if mixed { ((2098 + 3*log).div_ceil(64)).saturating_mul(32) } else { 0 };
            cost.work = cost.work.saturating_add(extent.saturating_mul(log.saturating_mul(96).saturating_add(limb_work)));
            cost.bytes = cost.bytes.saturating_add(u64::try_from(extent.saturating_mul(128+limb_work)).unwrap_or(u64::MAX));
        }
        cost.coordinates = cost.coordinates.saturating_add(1);
        cost.work = cost.work.saturating_add(query.len().saturating_mul(4)).saturating_add(extent.saturating_mul(log).saturating_mul(32));
        cost.bytes = cost.bytes.saturating_add(u64::try_from(query.len().saturating_mul(4).saturating_add(extent.saturating_mul(128))).unwrap_or(u64::MAX));
        Ok(())
    }
}

impl PreparedRelationalObservationChargeI0012 {
    fn compute(source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        formation: Option<&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>>,
        observations: &[RuntimeRelationalCausalObservation], candidate: &PreparedNativeDurablePublication1102,
        registry: &kernel_semantics::SemanticRegistry, additional_cost: AdmissionCost1098,
        reference_history_certified: bool,
    ) -> Result<Self, DurableRuntimeCommitError> {
        let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0012_relational_guard_charge");
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let formation = formation.filter(|formation| formation.revision_id() != source.revision_id()).unwrap_or(source);
        let schema = &formation.source_semantic_context460().schema;
        let persisted = candidate.expected_intent.relational_causal_observations();
        if persisted.len() != observations.len() || candidate.relational_capsules.len() != observations.len() {
            return Err(invalid().into());
        }
        let mut cost = additional_cost;
        let history = candidate.native_cohort_history_charge1162;
        cost.coordinates = cost.coordinates.saturating_add(history.coordinates);
        cost.bytes = cost.bytes.saturating_add(history.bytes);
        cost.work = cost.work.saturating_add(history.work);
        let mut canonical = Vec::with_capacity(observations.len());
        let mut cohort_meter = NativeCohortMeter1161::default();
        for observation in observations {
            let (_, capsule) = candidate.relational_capsules.iter().find(|(id, _)| *id == observation.observation_id)
                .ok_or_else(invalid)?;
            let persisted_observation = persisted.iter().find(|item| item.observation_id == observation.observation_id)
                .ok_or_else(invalid)?;
            let segments = persisted_observation.intent_prefix.segments_oldest_first();
            let prefix_steps = u64::try_from(segments.len()).map_err(|_| invalid())?;
            let expected_revision = observation.observed_revision.raw().checked_add(prefix_steps)
                .map(RevisionId::new).ok_or_else(invalid)?;
            if persisted_observation.intent_prefix != observation.intent_prefix
                || (!segments.is_empty() && observation.observed_revision != source.revision_id()
                    && !migration_stale_prefix_admitted_i0017(observation, schema, reference_history_certified))
                || capsule.query() != observation.capsule.query() || capsule.revision() != expected_revision {
                return Err(invalid().into());
            }
            if observation.is_native_cohort_root1160(schema) {
                if observation.observed_revision != formation.revision_id()
                    || persisted_observation.forest_cohort_receipt732 != observation.forest_cohort_receipt732 {
                    return Err(invalid().into());
                }
                cohort_meter.charge(capsule,formation,&mut cost)?;
                let mut verified = observation.clone();
                verified.capsule = capsule.clone();
                canonical.push(verified);
                continue;
            }
            let native_mixed = observation.is_native_mixed_root1159(schema);
            let shared_mixed_owner = native_mixed && observation.mixed_count_sum_proof707.is_some_and(|proof| proof.receipt.root_index == 0);
            let native_count = observation.is_native_count_origin1157(schema) || observation.is_native_count_pair_root1158(schema) || native_mixed;
            let shape = if native_count {
                let RelExpr::Group { input, group_columns, .. } = capsule.query() else { return Err(invalid().into()); };
                let RelExpr::JoinEq { left, right, .. } = input.as_ref() else { return Err(invalid().into()); };
                let mut shape = if native_mixed {
                    let RelExpr::JoinEq {left:a,right:b,..} = left.as_ref() else { return Err(invalid().into()); };
                    let mut shape = migration_relational_shape_i0012(a,schema).ok_or_else(invalid)?;
                    shape.visit(b,schema).ok_or_else(invalid)?;
                    shape.nodes = shape.nodes.saturating_add(1);
                    shape.cells = shape.cells.saturating_add(5);
                    shape.exact_sum_nodes = usize::from(shared_mixed_owner);
                    shape
                } else { migration_relational_shape_i0012(left, schema).ok_or_else(invalid)? };
                shape.visit(right, schema).ok_or_else(invalid)?;
                shape.nodes = shape.nodes.saturating_add(2);
                shape.cells = shape.cells.saturating_add(3 + group_columns.len());
                shape.quotient_nodes = 1;
                shape.empty_group_nodes = usize::from(group_columns.is_empty());
                shape.scans.sort_unstable();
                shape.keys.sort_unstable();
                shape.keys.dedup();
                shape
            } else { migration_relational_shape_i0012(capsule.query(), schema).ok_or_else(invalid)? };
            let (cells, nodes, variable_payload) = (shape.cells, shape.nodes, shape.variable_payload);
            let mut rows = shape.empty_group_nodes.saturating_mul(2);
            let mut payload_mass = MigrationObservationMassI0019::default();
            let binding = (&shape, formation.source_semantic_context460(), registry);
            if variable_payload {
                for &(eq, value) in &shape.constants {
                    payload_mass.key(value, eq, binding.1, registry).map_err(PhysicalExecutionError::Query)?;
                }
            }
            let _payload_phase = variable_payload.then(|| cfmd_allocator::AllocationPhase::start("ingress_i0019_observation_payload_scan"));
            for scan_group in shape.scans.chunk_by(|a, b| a == b) {
                let relation = scan_group[0];
                let initial_relation = formation.root().physical.relation(relation).ok_or_else(invalid)?;
                let head_relation = source.root().physical.relation(relation).ok_or_else(invalid)?;
                rows = rows.saturating_add(initial_relation.logical_row_count()
                    .saturating_add(head_relation.logical_row_count()).saturating_mul(scan_group.len()));
                if variable_payload {
                    initial_relation.visit_logical_rows(&mut |row| payload_mass.visit_bound(relation, row, binding)).map_err(PhysicalExecutionError::Query)?;
                    if formation.revision_id() != source.revision_id() {
                        head_relation.visit_logical_rows(&mut |row| payload_mass.visit_bound(relation, row, binding)).map_err(PhysicalExecutionError::Query)?;
                    }
                }
            }
            drop(_payload_phase);
            // Prefix replay charges all visited mutation coordinates and bounds
            // intermediate row extents by the total number of staged rows.
            let mut prefix_rows = 0usize;
            let mut prefix_coordinates = 0usize;
            let mut prefix_cells = 0usize;
            let mut prefix_other_mass = MigrationObservationMassI0019::default();
            let mut history_relations = Vec::new_in(cfmd_allocator::MetadataAllocation);
            history_relations.extend(shape.scans.iter().copied());
            for segment in &segments {
                for mutation in *segment {
                    prefix_coordinates = prefix_coordinates.saturating_add(1);
                    if observation.observed_revision < source.revision_id()
                        && (!mutation.inserted.is_empty() || !mutation.removed.is_empty()) {
                        history_relations.push(mutation.relation);
                    }
                    for row in mutation.inserted.iter().chain(&mutation.removed) {
                        prefix_coordinates = prefix_coordinates.saturating_add(1);
                        prefix_cells = prefix_cells.saturating_add(row.len());
                        let uses = shape.scan_uses(mutation.relation);
                        if uses != 0 {
                            prefix_rows = prefix_rows.saturating_add(uses);
                            if variable_payload { payload_mass.visit_bound(mutation.relation, row, binding).map_err(PhysicalExecutionError::Query)?; }
                        } else {
                            prefix_other_mass.visit_prefix_other1150(mutation.relation, row, binding.1, registry).map_err(PhysicalExecutionError::Query)?;
                        }
                    }
                }
            }
            let history = &source.root().historical;
            // A timeline pins canonical receipts; count their exact encoded
            // size without reconstructing a second relation delta or owner.
            let mut history_bytes = 0usize;
            let mut history_visits = 0usize;
            history_relations.sort_unstable();
            history_relations.dedup();
            for history_relation in history_relations {
                if let Some(timeline) = history.relation_deltas.get(&history_relation) {
                    let mut rank = timeline.rank_before(&observation.observed_revision);
                    if timeline.get(&observation.observed_revision).is_some() { rank += 1; }
                    while rank < timeline.len() {
                        let revision = timeline.key_at_rank(rank).ok_or_else(invalid)?;
                        if *revision > source.revision_id() { break; }
                        let RuntimeIndexedRelationTransition::Pinned { receipt, .. } = timeline.get(revision).ok_or_else(invalid)?;
                        let bytes = receipt.canonical_wire_len1090().map_err(DurabilityError::Encode)
                            .map_err(DurableRuntimeCommitError::PrepareDurability)?;
                        history_bytes = history_bytes.saturating_add(usize::try_from(bytes).unwrap_or(usize::MAX));
                        let scan_uses = shape.scan_uses(history_relation);
                        if scan_uses != 0 && (variable_payload || shape.quotient_nodes != 0) {
                            payload_mass.history(receipt, history_relation, scan_uses, variable_payload.then_some(binding)).map_err(PhysicalExecutionError::Query)?;
                            history_visits = history_visits.saturating_add(1);
                        }
                        rank += 1;
                    }
                }
            }
            let key = (capsule.revision(), kernel_durability::canonical_rel_expr_identity(capsule.query()).map_err(|_| invalid())?);
            let comparisons = history.relational_capsule_keys.get(&key).map_or(0, Vec::len)
                .saturating_add(observations.len()).saturating_add(1);
            let prefix_visits = rows.saturating_add(prefix_rows).saturating_mul(segments.len());
            // Fixed scalar cells fit a conservative encoded-size envelope.
            // Logical visits include reconstruction and potential interning
            // comparisons; history wire is a conservative replay envelope.
            let per_row = cells.saturating_add(nodes).max(1);
            cost.coordinates = cost.coordinates.saturating_add(nodes).saturating_add(prefix_coordinates);
            cost.work = cost.work.saturating_add(shape.recursive_type_work)
                .saturating_add(prefix_other_mass.visited_work)
                .saturating_add(prefix_cells).saturating_add(prefix_coordinates)
                .saturating_add(prefix_visits.saturating_mul(per_row).saturating_mul(comparisons).saturating_mul(8));
            cost.bytes = cost.bytes.saturating_add(u64::try_from(prefix_other_mass.visited_bytes).unwrap_or(u64::MAX));
            cost.bytes = cost.bytes.saturating_add(u64::try_from(prefix_visits.saturating_mul(
                cells.saturating_mul(32).saturating_add(nodes.saturating_mul(128)))).unwrap_or(u64::MAX));
            cost.work = cost.work.saturating_add(rows.saturating_mul(per_row).saturating_mul(comparisons).saturating_mul(8))
                .saturating_add(history_bytes.saturating_mul(per_row).saturating_mul(2))
                .saturating_add(per_row.saturating_mul(comparisons));
            let bytes = rows.saturating_mul(cells.saturating_mul(32).saturating_add(nodes.saturating_mul(128)))
                .saturating_add(history_bytes).saturating_add(nodes.saturating_mul(128));
            cost.bytes = cost.bytes.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
            if variable_payload {
                let (work, bytes) = payload_mass.charge(rows, cells, nodes, comparisons, key.1.len());
                let prefix_payload = payload_mass.max_cell_bytes.max(key.1.len());
                let prefix_work = payload_mass.max_cell_work.max(prefix_payload);
                cost.work = cost.work.saturating_add(prefix_visits.saturating_mul(per_row)
                    .saturating_mul(comparisons).saturating_mul(prefix_work).saturating_mul(8));
                cost.bytes = cost.bytes.saturating_add(u64::try_from(prefix_visits.saturating_mul(cells.max(1))
                    .saturating_mul(prefix_payload)).unwrap_or(u64::MAX));
                cost.work = cost.work.saturating_add(work);
                cost.bytes = cost.bytes.saturating_add(bytes);
            }
            if shape.recursive_payload && shape.scalar_order_nodes1151 != 0 {
                let extent = rows.saturating_add(prefix_rows).saturating_add(payload_mass.history_rows);
                let rounds = history_visits.saturating_add(segments.len()).saturating_add(1);
                let visits = extent.saturating_mul(rounds).saturating_mul(shape.scalar_order_nodes1151)
                    .saturating_mul(comparisons).saturating_mul(extent.max(1).ilog2() as usize + 1);
                cost.work = cost.work.saturating_add(visits.saturating_mul(8));
                cost.bytes = cost.bytes.saturating_add(u64::try_from(visits.saturating_mul(16)).unwrap_or(u64::MAX));
            }
            // At quotient nodes every input support can carry a canonical
            // key, including a non-emitted or canceled occurrence. Charge
            // the full scanned extent at all historical/prefix boundaries,
            // not only the surviving DISTINCT or DIFFERENCE output.
            if native_count && (!native_mixed || shared_mixed_owner) {
                // Native factor tables, source seal and independent
                // weighted oracle scale with input support, not product
                // multiplicity. Charge all source and history visits, including
                // repeated scans/self-join, and comparisons of retained owners.
                let extent = rows.saturating_add(payload_mass.history_rows).max(1);
                let rounds = history_visits.saturating_add(1);
                let visits = extent.saturating_mul(rounds).saturating_mul(comparisons);
                let log = extent.ilog2() as usize + 1;
                cost.work = cost.work.saturating_add(visits.saturating_mul(log).saturating_mul(64));
                cost.bytes = cost.bytes.saturating_add(u64::try_from(visits.saturating_mul(256)).unwrap_or(u64::MAX));
            }
            if shape.quotient_nodes != 0 && (!native_mixed || shared_mixed_owner) {
                let extent = rows.saturating_add(prefix_rows).saturating_add(payload_mass.history_rows);
                let rounds = history_visits.saturating_add(segments.len()).saturating_add(1);
                // For PFC3 all keys contain at most three fixed-width scalar
                // columns. The shared owner is replayed once for both projections;
                // query identity bytes are not a per-cell key traversal.
                let key_work = if native_mixed { 96 } else { payload_mass.max_cell_work.max(payload_mass.max_cell_bytes)
                    .max(key.1.len()).max(32) };
                let quotient_visits = extent.saturating_mul(rounds)
                    .saturating_mul(shape.quotient_nodes).saturating_mul(if native_mixed { 3 } else { cells.max(1) });
                if native_mixed {
                    cost.work = cost.work.saturating_add(key.1.len().saturating_mul(comparisons).saturating_mul(rounds));
                }
                let search = extent.max(1).ilog2() as usize + 1;
                cost.work = cost.work.saturating_add(quotient_visits.saturating_mul(search)
                    .saturating_mul(key_work).saturating_mul(comparisons));
                cost.bytes = cost.bytes.saturating_add(u64::try_from(quotient_visits
                    .saturating_mul(payload_mass.max_cell_bytes.max(32))).unwrap_or(u64::MAX));

                if shape.exact_sum_nodes != 0 {
                    // A finite binary64 magnitude occupies at most 2098 bits
                    // in units of 2^-1074. Nonproduct extent bounds the mass
                    // of every group, including intermediate prefix/history
                    // states and empty global groups. Account for signed
                    // accumulator, temporary term, copy, rounding and replay.
                    let mass_bits = (extent.max(1).ilog2() as usize + 1).saturating_mul(if native_mixed { 3 } else { 1 });
                    let limbs = (2098usize + mass_bits).div_ceil(64);
                    let sum_visits = extent.max(1).saturating_mul(rounds)
                        .saturating_mul(shape.exact_sum_nodes).saturating_mul(comparisons);
                    cost.work = cost.work.saturating_add(sum_visits.saturating_mul(limbs).saturating_mul(32));
                    cost.bytes = cost.bytes.saturating_add(u64::try_from(sum_visits
                        .saturating_mul(limbs).saturating_mul(8).saturating_mul(8)).unwrap_or(u64::MAX));
                }
            }
            let mut verified = observation.clone();
            verified.capsule = capsule.clone();
            canonical.push(verified);
        }
        if formation.revision_id() != source.revision_id()
            && !observations.iter().all(|item| item.is_native_cohort_root1160(schema)) {
            // The supplied capsule is not the authority for a stale read.
            // Recheck the same suffix against the independently reconstructed
            // canonical formation capsule before entering the FIFO.
            let frame_cost = certify_relational_capsules_against_history_with_charge_i0015(
                &canonical, source.revision_id(), source.source_semantic_context460(), registry,
                |start, end, relations| source.root().historical.relation_deltas_between511(start, end, relations),
                |revision| source.root().historical.exact_effects.get(&revision).copied(),
                reference_history_certified,
            )?;
            cost.coordinates = cost.coordinates.saturating_add(frame_cost.coordinates);
            cost.bytes = cost.bytes.saturating_add(frame_cost.bytes.saturating_mul(2));
            cost.work = cost.work.saturating_add(frame_cost.work.saturating_mul(2));
        }
        Ok(Self { source_revision: source.revision_id(), observations: persisted.to_vec(), cost })
    }
    fn bind(&self, record: &DurableRevisionEffectRecord, cost: AdmissionCost1098) -> Option<AdmissionCost1098> {
        if record.source_revision != self.source_revision
            || record.intent.relational_causal_observations() != self.observations { return None; }
        Some(AdmissionCost1098 { records: cost.records, coordinates: cost.coordinates.checked_add(self.cost.coordinates)?,
            bytes: cost.bytes.checked_add(self.cost.bytes)?, work: cost.work.checked_add(self.cost.work)? })
    }
}

/// Immutable target topology and exact-output charge shape. Cardinalities
/// advance only with the durable receipt; no second occurrence graph.
#[derive(Debug)]
struct NonlinearTargetPlan1111 {
    relation: SemanticId,
    plan: kernel_query::OccurrenceAdmissionPlan1107,
    width: usize,
    variable_columns: usize,
}
/// Pointwise target cost derived from the same verified transport used by
/// Physical/B1 catch-up. No target rows are retained by the admission lane.
#[derive(Debug)]
struct PointwiseAdmission1116 {
    transport: Arc<kernel_transport::SchemaMigrationTransport>,
    targets: BTreeMap<SemanticId, Vec<SemanticId>>,
    query_plans: BTreeMap<SemanticId, kernel_transport::BagOccurrenceQuery1104>,
    materialization_work1119: usize,
}
impl PointwiseAdmission1116 {
    fn preview(&self, effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry, incompatible: &mut bool) -> Option<AdmissionCost1098> {
        let _phase = cfmd_allocator::AllocationPhase::start("migration1116_pointwise_preflight");
        let mut cost = AdmissionCost1098::default();
        for mutation in effect.mutations() {
            let kernel_model::CarrierOwner::Relation(source) = mutation.owner() else { return None; };
            let Some(targets) = self.targets.get(&source) else { continue; };
            for &target in targets {
                let slice = self.transport.relation_slice(target)?;
                let width = self.transport.target().schema.relation(target)?.columns.len();
                let mut present = false;
                for carrier in mutation.previous().into_iter().chain(mutation.replacement()) {
                    if carrier.owner() != mutation.owner() { return None; }
                    let row = carrier.relation_row()?;
                    let projected;
                    let values = match slice {
                        kernel_transport::MigrationRelationSlice::Passthrough { relation } if relation == source => row,
                        kernel_transport::MigrationRelationSlice::RowLocal { source_relation, .. } if source_relation == source => {
                            projected = match self.transport.transform_row_local_slice(target, row) {
                                Ok(values) => values,
                                Err(_) => { *incompatible = true; return None; }
                            };
                            &projected
                        }
                        kernel_transport::MigrationRelationSlice::Query { .. } => {
                            let plan = self.query_plans.get(&target)?;
                            if plan.source_relation() != source { return None; }
                            let Some(result) = plan.project(row, self.transport.source(), registry).ok()? else { continue; };
                            projected = result;
                            &projected
                        }
                        _ => return None,
                    };
                    if values.len() != width { return None; }
                    present = true;
                    // Canonical value bytes, including repeated projected cells
                    // and RowLocal constants, not source-row size estimates.
                    for value in values {
                        let bytes = kernel_durability::checkpoint_value_encoded_len(value).ok()?;
                        cost.bytes = cost.bytes.checked_add(u64::try_from(bytes).ok()?)?;
                        if cost.bytes > MIGRATION_SUFFIX_BYTES1090 { return None; }
                    }
                }
                if present {
                    cost.coordinates = cost.coordinates.checked_add(4)?;
                    cost.bytes = cost.bytes.checked_add(u64::try_from(width).ok()?.checked_mul(32)?.checked_add(128)?)?;
                    cost.work = cost.work.checked_add(width.checked_mul(2)?.checked_add(4)?.checked_add(self.materialization_work1119)?)?;
                    if !cost.fits(AdmissionCost1098::capacity1112()) { return None; }
                }
            }
        }
        Some(cost)
    }
}
/// Input cardinality authority for an unpublished Direct Join census.
/// A pointwise slice cannot grow beyond its source; a graph slice uses
/// the same typed cardinality transfer as the existing occurrence lease.
#[derive(Debug, Clone)]
enum JoinInputAdmission1126 {
    Pointwise(SemanticId),
    Graph(kernel_query::OccurrenceAdmissionPlan1107),
}
impl JoinInputAdmission1126 {
    fn upper(&self, counts:impl Fn(&SemanticId)->Option<usize>, work:&mut kernel_query::OccurrenceWork1105) -> Result<usize,kernel_query::RelQueryError> {
        work.charge(1)?;
        match self {
            Self::Pointwise(source) => counts(source).ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105),
            Self::Graph(plan) => plan.output_mass_upper1126(counts,work),
        }
    }
}
/// One source-pinned, single-flight initial physical preparation. Both the
/// migration and a first writer may initialize it, but neither waits for the
/// computation while holding the admission turn. The image is consumed once
/// by the migration; the empty exact replay shares the same graph/placement.
struct MigrationGraphBootstrap1251 {
    nonrelation_mode1414:MigrationNonRelationMode1414,
    source: Arc<crate::DirectRelationSetRoot>,
    target: RevisionId,
    transport: Arc<kernel_transport::SchemaMigrationTransport>,
    registry: kernel_semantics::SemanticRegistry,
    pool1332:Arc<kernel_query::CoveredPreviewBudget1252>,
    ready: std::sync::OnceLock<Result<InitialMigrationGraph1251, PhysicalExecutionError>>,
    #[cfg(test)]
    builds: std::sync::atomic::AtomicUsize,
}
type InitialPhysicalImage1251 = (Arc<Vec<kernel_durability::DurablePhysicalRelationImage>>,
    Arc<crate::DirectRelationSetRoot>, crate::direct_relation_root::CertifiedMigrationReuse1086);
struct InitialMigrationGraph1251 {
    replay: crate::direct_relation_root::OrderedQueryLeaseReplay1107,
    image: Mutex<Option<InitialPhysicalImage1251>>,
}
impl std::fmt::Debug for MigrationGraphBootstrap1251 {
    fn fmt(&self, f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        f.debug_struct("MigrationGraphBootstrap1251").field("target",&self.target)
            .field("ready",&self.ready.get().is_some()).finish()
    }
}
impl MigrationGraphBootstrap1251 {
    fn initialize(&self)->Result<&InitialMigrationGraph1251,PhysicalExecutionError> {
        self.ready.get_or_init(|| {
            #[cfg(test)]
            self.builds.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
            let image=crate::DirectRelationSetRoot::issue_verified_migration_images1086(
                &self.source,self.target,&self.transport,None,&self.registry,None,None,true,None,Some(&self.pool1332))?;
            let replay=image.2.ordered_query_lease_replay1107()?;
            Ok(InitialMigrationGraph1251{replay,image:Mutex::new(Some(image))})
        }).as_ref().map_err(Clone::clone)
    }
    // Nonblocking: used only to validate a prepared writer under the turn.
    fn ready_replay(&self)->Option<&crate::direct_relation_root::OrderedQueryLeaseReplay1107> {
        self.ready.get()?.as_ref().ok().map(|seed|&seed.replay)
    }
    fn take_image(&self)->Result<InitialPhysicalImage1251,PhysicalExecutionError> {
        self.initialize()?.image.lock().map_err(|_|PhysicalExecutionError::InvalidRevisionTransition)?
            .take().ok_or(PhysicalExecutionError::InvalidRevisionTransition)
    }
}
// One source-cardinality authority. Baseline pages are bounded by source
// schema size, not debited as a fixed incremental preview. Every edited page
// acquires its allocation owner from the existing preview reservation.
type SourceCounts1259 = kernel_persistent::AllocatedOrdMap1257<SemanticId, usize, kernel_query::ReplayBackingAllocation1257>;

struct SourceCountBootstrap1259 {
    counts: SourceCounts1259,
    entries: usize,
    limit: usize,
    work: Option<kernel_query::OccurrenceWork1105>,
    #[cfg(test)]
    pool: Option<Arc<kernel_query::CoveredPreviewBudget1252>>,
}
impl SourceCountBootstrap1259 {
    fn new(entries: usize) -> Option<Self> {
        // At most one unique insert per source relation. The checked per-
        // insert layout bounds private pages, routes, growth and overlap.
        let limit = SourceCounts1259::private_insert_layout_for_entries1240(entries)?
            .checked_mul(entries)?
            .checked_add(kernel_query::OccurrenceWork1105::replay_backing_fund_layout1259())?;
        Some(Self { counts: SourceCounts1259::default(), entries, limit, work: None, #[cfg(test)] pool:None })
    }

    // The pinned physical source is immutable. An alias reads the existing
    // count instead of making a second per-plan census of the same source.
    fn observe_source(&mut self, rel: SemanticId, count: impl FnOnce() -> Option<usize>) -> Option<usize> {
        if let Some(&known) = self.counts.get(&rel) { return Some(known); }
        let n=count()?;
        if self.counts.len() == self.entries { return None; }
        if self.work.is_none() {
            let pool=Arc::new(kernel_query::CoveredPreviewBudget1252::new(self.limit));
            #[cfg(test)]
            { self.pool=Some(Arc::clone(&pool)); }
            let mut work = kernel_query::OccurrenceWork1105::new(0)
                .with_covered_scratch_limit1241(self.limit)
                .with_shared_preview_budget1252(pool);
            self.counts.set_allocator1257(work.replay_backing_allocator1257().ok()?);
            self.work = Some(work);
        }
        self.work.as_mut()?.insert_replay_map1257(&mut self.counts, rel, n).ok()?;
        Some(n)
    }

    fn finish(mut self) -> SourceCounts1259 {
        // The map's configuration need not keep a fund alive: every actual
        // page/route carries its own owner. No more edits use this allocator.
        self.counts.set_allocator1257(Default::default());
        drop(self.work);
        self.counts
    }
}

#[derive(Debug, Clone)]
struct NonlinearAdmission1107 {
    revision: RevisionId,
    counts: SourceCounts1259,
    plans: Arc<Vec<NonlinearTargetPlan1111>>,
    pointwise1116: Option<Arc<PointwiseAdmission1116>>,
    graph_work_left: usize,
    preview_budget1252: Arc<kernel_query::CoveredPreviewBudget1252>,
    bootstrap1251: Option<Arc<MigrationGraphBootstrap1251>>,
    lifecycle_work1119: Option<usize>,
    field_transport_i0002: Option<Arc<kernel_transport::SchemaMigrationTransport>>,
    materialization_work1119: usize,
    join_inputs1126: Arc<Vec<JoinInputAdmission1126>>,
    registry: kernel_semantics::SemanticRegistry,
    exact: Option<crate::direct_relation_root::OrderedQueryLeaseReplay1107>,
    #[cfg(test)]
    physical_rejected1114: std::cell::Cell<bool>,
}
/// Immutable source-bound preview pin; neither owns the admission lane nor
/// reserves credits. The plan Arc is a unique lease identity, not a digest.
struct FiniteQueryPreviewPin1107 {
    counts1255: SourceCounts1259,
    join_inputs1126: Arc<Vec<JoinInputAdmission1126>>,
    plans: Arc<Vec<NonlinearTargetPlan1111>>,
    replay: Option<crate::direct_relation_root::OrderedQueryLeaseReplay1107>,
    bootstrap1251: Option<Arc<MigrationGraphBootstrap1251>>,
    revision: RevisionId,
    pointwise1116: Option<Arc<PointwiseAdmission1116>>,
    registry: kernel_semantics::SemanticRegistry,
    field_transport_i0002: Option<Arc<kernel_transport::SchemaMigrationTransport>>,
    limit: usize,
    covered_limit1249: usize,
    preview_budget1252: Arc<kernel_query::CoveredPreviewBudget1252>,
}
struct PreparedFiniteQueryPreview1107 {
    counts_pin1255: SourceCounts1259,
    counts_next1255: Option<PreparedSourceCounts1255>,
    plans: Arc<Vec<NonlinearTargetPlan1111>>,
    revision: RevisionId,
    replay1254: Option<crate::direct_relation_root::OrderedQueryLeaseReplay1107>,
    transition: Option<crate::direct_relation_root::PreparedOrderedQueryReplay1254>,
    shared_budget_busy1252: bool,
    pointwise1116: Option<(kernel_semantics::CarrierCommitEffect, AdmissionCost1098)>,
    pointwise_incompatible_i0013: Option<kernel_semantics::CarrierCommitEffect>,
    mixed1118: Option<(DurableModelDelta, DurableModelDelta)>,
    catalog_work_i0011: usize,
    field_preview_i0002: Option<Result<SparseMigrationFieldEffectI0002, FieldAdmissionFailureI0002>>,
}
impl FiniteQueryPreviewPin1107 {
    fn compute(self, effect: &kernel_semantics::CarrierCommitEffect) -> PreparedFiniteQueryPreview1107 {
        self.compute_transition1118(effect, None, None, 0)
    }
    fn compute_change_i0002(self, change: &DurableRevisionChange,
        source: &kernel_revision::RowlessRevisionCandidate, target: &kernel_revision::RowlessRevisionCandidate,
        cascade_deleted_i0008: Option<&BTreeSet<(SemanticId, kernel_types::EntityId)>>,
    ) -> Option<PreparedFiniteQueryPreview1107> {
        match change {
            DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. } => Some(self.compute(effect)),
            DurableRevisionChange::MixedRevision { carrier_effect: Some(effect), model_delta, model_complement: Some(reverse), .. } => {
                let catalog_work = migration_catalog_work_i0011(source, target, model_delta, reverse)?;
                let fields = self.field_transport_i0002.as_ref().and_then(|transport| {
                    if !migration_transformed_delta_i0002(transport, model_delta) || !migration_transformed_delta_i0002(transport, reverse) { return None; }
                    Some(SparseMigrationFieldEffectI0002::compute(transport, &self.registry,
                        source.non_relation_view(), target.non_relation_view(), target.dense_type_extents(),
                        std::iter::once(model_delta), cascade_deleted_i0008))
                });
                Some(self.compute_transition1118(effect, Some((model_delta, reverse)), fields, catalog_work))
            }
            _ => None,
        }
    }
    fn compute_transition1118(self, effect: &kernel_semantics::CarrierCommitEffect,
        model: Option<(&DurableModelDelta, &DurableModelDelta)>,
        field_preview_i0002: Option<Result<SparseMigrationFieldEffectI0002, FieldAdmissionFailureI0002>>,
        catalog_work_i0011: usize,
    ) -> PreparedFiniteQueryPreview1107 {
        let replay1254=self.replay.or_else(||self.bootstrap1251.as_ref()?.initialize().ok().map(|seed|seed.replay.clone()));
        let result=replay1254.as_ref().map(|replay|replay.preview_effect_with1255(effect,&self.registry,self.limit,self.covered_limit1249,self.preview_budget1252,
            |work|prepare_source_counts1255(&self.counts1255,&self.join_inputs1126,effect,work)));
        let shared_budget_busy1252=matches!(&result,Some(Err(PhysicalExecutionError::Query(kernel_query::RelQueryError::OccurrenceSharedBudgetBusy1252))));
        let (transition,counts_next1255)=match result.and_then(Result::ok){Some((step,counts))=>(Some(step),Some(counts)),None=>(None,None)};
        let mut incompatible = false;
        let pointwise1116 = self.pointwise1116.as_ref().and_then(|plan|
            plan.preview(effect, &self.registry, &mut incompatible).map(|cost| (effect.clone(), cost)));
        let pointwise_incompatible_i0013 = incompatible.then(|| effect.clone());
        PreparedFiniteQueryPreview1107 { counts_pin1255:self.counts1255,counts_next1255,plans: self.plans, revision: self.revision, replay1254, transition, shared_budget_busy1252, pointwise1116, pointwise_incompatible_i0013,
            mixed1118: model.map(|(forward, reverse)| (forward.clone(), reverse.clone())), field_preview_i0002, catalog_work_i0011 }
    }
}
/// A private cardinality successor. Upper counts ignore removals during the
/// source record: each alias must reserve even a transient producer reseed.
struct PreparedSourceCounts1255 {
    next: SourceCounts1259,
    join_work: usize,
}
fn prepare_source_counts1255(counts:&SourceCounts1259,inputs:&[JoinInputAdmission1126],
    effect:&kernel_semantics::CarrierCommitEffect,work:&mut kernel_query::OccurrenceWork1105)
    ->Result<PreparedSourceCounts1255,PhysicalExecutionError>{
    use kernel_semantics::CarrierMutation;
    let invalid=||PhysicalExecutionError::InvalidRevisionTransition;
    let mut next=counts.clone();
    let mut has_count_edits=false;
    let mut creates=PersistentOrdMap::<SemanticId,usize>::default();
    for mutation in effect.mutations(){
        work.charge(1)?;
        let kernel_model::CarrierOwner::Relation(rel)=mutation.owner() else{return Err(invalid())};
        let Some(n)=next.get(&rel).copied() else{continue};
        if !has_count_edits && !matches!(mutation, CarrierMutation::Update{..}) {
            next.set_allocator1257(work.replay_backing_allocator1257()?);
            has_count_edits=true;
        }
        match mutation {
            CarrierMutation::Create{..}=>{
                let insertions=creates.get(&rel).copied().unwrap_or(0).checked_add(1).ok_or_else(invalid)?;
                counts[&rel].checked_add(insertions).ok_or_else(invalid)?;
                work.insert_plan_map1253(&mut creates,rel,insertions)?;
                work.insert_replay_map1257(&mut next,rel,n.checked_add(1).ok_or_else(invalid)?)?;
            },
            CarrierMutation::Delete{..}=>{work.insert_replay_map1257(&mut next,rel,n.checked_sub(1).ok_or_else(invalid)?)?;},
            CarrierMutation::Update{..}=>{},
        }
    }
    let upper=|rel:&SemanticId|counts.get(rel)?.checked_add(creates.get(rel).copied().unwrap_or(0));
    let mut join_work=0usize;
    for input in inputs {
        let bound=input.upper(upper,work)?;
        join_work=join_work.checked_add(bound.checked_mul(8).ok_or_else(invalid)?).ok_or_else(invalid)?;
    }
    let bytes=creates.estimated_heap_bytes();drop(creates);work.release_plan_layout1253(bytes);
    next.set_allocator1257(Default::default());
    Ok(PreparedSourceCounts1255{next,join_work})
}
#[derive(Debug)]
struct NonlinearCharge1107 {
    revision: RevisionId,
    counts: SourceCounts1259,
    graph_work: usize,
    replay: crate::direct_relation_root::OrderedQueryLeaseReplay1107,
}
/// Candidate-bound logical metadata and membership traversal work. The lease's
/// initial multiplier cannot account for carrier catalog keys created by
/// earlier accepted writes. Charge current immutable endpoints independently
/// of that frozen estimate; no catalog scan or new owner inside the FIFO.
fn migration_catalog_work_i0011(source: &kernel_revision::RowlessRevisionCandidate,
    target: &kernel_revision::RowlessRevisionCandidate, forward: &DurableModelDelta,
    reverse: &DurableModelDelta) -> Option<usize> {
    let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0011_catalog_charge");
    let schema = &source.semantic_context().schema;
    let mut work = source.non_relation_view().carriers.len()
        .checked_add(target.non_relation_view().carriers.len())?
        .checked_add(source.dense_type_extents().extent_catalog_len_i0011())?
        .checked_add(target.dense_type_extents().extent_catalog_len_i0011())?;
    for patch in forward.carriers.iter().chain(&reverse.carriers) {
        let members = patch.inserted.len().checked_add(patch.removed.len())?;
        work = work.checked_add(1)?;
        if !patch.target_present {
            work = work.checked_add(schema.inclusions().count())?;
        }
        if members == 0 { continue; }
        let visits = schema.subtype_closure().ancestors(patch.carrier).try_fold(0usize, |n, ancestor| {
            n.checked_add(1)?.checked_add(schema.subtype_closure().descendants(ancestor).count())
        })?;
        work = work.checked_add(members.checked_mul(visits)?)?;
        if work > MIGRATION_SUFFIX_FANOUT_UNITS1090 { return None; }
    }
    Some(work)
}

fn migration_lifecycle_delta1119(delta: &DurableModelDelta) -> bool {
    // The canonical forward/reverse pair and admitted graph prove the
    // exact same memberships under the identity nonrelation contract.
    !delta.is_empty()
}

fn migration_field_delta_i0002(delta: &DurableModelDelta) -> bool {
    !delta.fields.is_empty() && delta.carriers.is_empty() && delta.lifecycle_entities_inserted.is_empty()
        && delta.lifecycle_entities_removed.is_empty() && delta.lifecycle_roots_inserted.is_empty()
        && delta.lifecycle_roots_removed.is_empty() && delta.lifecycle_keeps_alive.is_empty()
}

/// Source and target have the same type extents, so a reference copied
/// from a certified source value cannot lose its actual type in transport.
/// Literal identities are independent of that proof and checked separately.
fn transformed_membership_safe_i0002(transport: &kernel_transport::SchemaMigrationTransport) -> bool {
    transport.source().environment.definitionally_equivalent(&transport.target().environment)
}

fn migration_transformed_delta_i0002(transport: &kernel_transport::SchemaMigrationTransport, delta: &DurableModelDelta) -> bool {
    migration_field_delta_i0002(delta) || (transformed_membership_safe_i0002(transport)
        && !delta.is_empty())
}

/// An incidence column relabeling is admissible only when the verified
/// row-local program is ordinal identity, not merely type compatible.
fn migration_identity_slice_i0010(transport: &kernel_transport::SchemaMigrationTransport, relation: SemanticId) -> bool {
    transport.transport_observation_relation_identity_exact(relation).ok() == Some(relation)
}

fn migration_lifecycle_slices_i0010(transport: &kernel_transport::SchemaMigrationTransport,
    incidence: &kernel_revision::MigrationIncidenceCorrespondenceI0013<'_>) -> bool {
    transport.target().schema.relations().all(|def| match transport.relation_slice(def.id) {
        Some(kernel_transport::MigrationRelationSlice::Passthrough { .. } | kernel_transport::MigrationRelationSlice::Query { .. }) => true,
        Some(kernel_transport::MigrationRelationSlice::RowLocal { source_relation, .. }) => {
            // A verified pointwise transform without identity-bearing input
            // or output cannot change object/cascade incidence. Physical/B1
            // catch-up and its existing pointwise preview still own the
            // transformed relation effect and target validation.
            migration_identity_slice_i0010(transport, def.id)
                || (source_relation == def.id && incidence.covers(def.id))
                || (matches!(&def.semantics, kernel_schema::RelationSemantics::Bag { .. })
                    && transport.target().schema.model_rules().is_empty()
                    && (0..def.columns.len()).all(|i| transport.target().schema.relation_column_rules(def.id, i).is_empty())
                    && !kernel_revision::object_incidence_relation_i0004(&transport.target().schema, def)
                    && transport.source().schema.relation(source_relation).is_some_and(|source|
                        !kernel_revision::object_incidence_relation_i0004(&transport.source().schema, source)))
        },
        None => false,
    })
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum MigrationNonRelationMode1414{Unlicensed,Identity,FieldDerivative}
impl MigrationNonRelationMode1414{
    fn form(transport:&kernel_transport::SchemaMigrationTransport)->Self{
        let Some(incidence)=transport.certify_migration_incidence_i0013() else{return Self::Unlicensed;};
        let identity=transport.preserves_field_coordinates1119()
            && kernel_revision::preserves_identity_nonrelation_contract_i0004(transport.source(),transport.target(),&incidence);
        let mode=if identity{Self::Identity}else if
            (transport.source().schema.fields().next().is_some()||transport.target().schema.fields().next().is_some())
            && kernel_revision::preserves_migration_field_nonrelation_contract_i0007(transport.source(),transport.target(),&incidence){
            Self::FieldDerivative
        }else{return Self::Unlicensed;};
        if migration_lifecycle_slices_i0010(transport,&incidence){mode}else{Self::Unlicensed}
    }
}

/// Reuse the previously certified private target field map. Source graph roots
/// and immutable source endpoints are independently pinned by the caller; no
/// target field catalog is reconstructed on a leased retry.
fn prepare_migration_fields_i0002(
    transport: &kernel_transport::SchemaMigrationTransport, registry: &kernel_semantics::SemanticRegistry,
    previous: Option<&CertifiedMigrationRetry1089>, suffix: Option<&[Arc<DurableRevisionEffectRecord>]>,
    source: &kernel_model::ModelNonRelationState, extents: &kernel_validation::DenseTypeExtents,
    mode:MigrationNonRelationMode1414,
) -> Result<Option<kernel_model::ModelNonRelationState>, PhysicalExecutionError> {
    let (Some(prior), Some(records)) = (previous, suffix) else { return Ok(None); };
    if mode!=MigrationNonRelationMode1414::FieldDerivative { return Ok(None); }
    if !records.iter().all(|record| match &record.change {
        DurableRevisionChange::RelationData { carrier_effect: Some(_), .. } => true,
        DurableRevisionChange::MixedRevision { carrier_effect: Some(_), model_delta, model_complement: Some(reverse), .. } =>
            migration_transformed_delta_i0002(transport, model_delta) && migration_transformed_delta_i0002(transport, reverse),
        _ => false,
    }) { return Ok(None); }
    let deltas = records.iter().filter_map(|record| match &record.change {
        DurableRevisionChange::MixedRevision { model_delta, .. } => Some(model_delta), _ => None,
    });
    let mut state = source.clone();
    *state.non_relation_mut().fields = prior.target.revision.non_relation_view().fields.clone();
    SparseMigrationFieldEffectI0002::compute(transport, registry, prior.source_nonrelation_i0002.view(),
        source.view(), extents, deltas, None).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?.apply_to(&mut state)?;
    Ok(Some(state))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldAdmissionFailureI0002 { Incompatible, Budget }

/// Transient exact target endpoints owned by the prepared candidate, not by
/// a second durable ledger. Empty target effects are legal (dropped or
/// extensional no-op source fields). The input map remains source-pinned.
#[derive(Debug)]
struct SparseMigrationFieldEffectI0002 {
    pairs: Vec<(SemanticId, kernel_types::EntityId, Option<Value>, Option<Value>), cfmd_allocator::MetadataAllocation>,
    cost: AdmissionCost1098,
}
impl SparseMigrationFieldEffectI0002 {
    fn compute<'a>(transport: &kernel_transport::SchemaMigrationTransport,
        registry: &kernel_semantics::SemanticRegistry,
        before: kernel_model::ModelNonRelationView<'_>, after: kernel_model::ModelNonRelationView<'_>,
        extents: &kernel_validation::DenseTypeExtents,
        deltas: impl IntoIterator<Item=&'a DurableModelDelta>,
        cascade_deleted_i0008: Option<&BTreeSet<(SemanticId, kernel_types::EntityId)>>,
    ) -> Result<Self, FieldAdmissionFailureI0002> {
        use FieldAdmissionFailureI0002::{Budget, Incompatible};
        let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0002_field_derivative");
        let same_graph = before.carriers.shares_storage_with(after.carriers) && before.lifecycle.shares_storage_with(after.lifecycle);
        if !same_graph && !transformed_membership_safe_i0002(transport) {
            return Err(Incompatible);
        }
        let mut coordinates = Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut record_coordinates = Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut extent_loss_candidates = Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut record_losses = Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut cost = AdmissionCost1098::default();
        let contract_context = transport.target();
        let check_contracts = contract_context.schema.capabilities().next().is_some()
            || contract_context.schema.all_entity_rules().next().is_some();
        let mut contract_owners = Vec::new_in(cfmd_allocator::MetadataAllocation);
        for delta in deltas {
            record_coordinates.clear();
            record_losses.clear();
            if delta.lifecycle_entities_removed.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
            record_losses.extend(delta.lifecycle_entities_removed.iter().copied());
            if check_contracts {
                contract_owners.extend(delta.lifecycle_entities_removed.iter().chain(&delta.lifecycle_entities_inserted).copied());
            }
            for patch in &delta.fields {
                transport.visit_field_dependents_i0002(patch.field, |target| record_coordinates.push((target, patch.owner)));
                if record_coordinates.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
            }
            for patch in &delta.carriers {
                if patch.removed.len() > MIGRATION_SUFFIX_MUTATIONS1090 - record_losses.len() { return Err(Budget); }
                record_losses.extend(patch.removed.iter().copied());
                if check_contracts { contract_owners.extend(patch.inserted.iter().chain(&patch.removed).copied()); }
                for &entity in patch.inserted.iter().chain(&patch.removed) {
                    transport.visit_owner_field_rewrites_i0002(patch.carrier, |target| record_coordinates.push((target, entity)));
                    if record_coordinates.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
                }
            }
            coordinates.extend_from_slice(&record_coordinates);
            coordinates.sort_unstable(); coordinates.dedup();
            extent_loss_candidates.extend_from_slice(&record_losses);
            extent_loss_candidates.sort_unstable(); extent_loss_candidates.dedup();
            if check_contracts {
                contract_owners.sort_unstable(); contract_owners.dedup();
            }
            if coordinates.len() > MIGRATION_SUFFIX_MUTATIONS1090 || extent_loss_candidates.len() > MIGRATION_SUFFIX_MUTATIONS1090
                || contract_owners.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
        }
        // A surviving target field may refer to an identity which is not a
        // source reference (a literal in a rewrite). Re-evaluate precisely
        // the owner coordinates of affected literal-dependent rewrites.
        // False branches are evaluated normally; a syntactic literal alone
        // is not grounds for rejection. Bounded fanout is charged even for
        // duplicate/no-op coordinates. No target row or field map scan.
        let _loss_phase = cfmd_allocator::AllocationPhase::start("ingress_i0003_literal_loss");
        let mut literal_rewrites = Vec::new_in(cfmd_allocator::MetadataAllocation);
        for entity in extent_loss_candidates {
            let (comparisons, postings) = transport.literal_reference_rewrites_i0003(entity);
            cost.work = cost.work.checked_add(comparisons.checked_add(1).ok_or(Budget)?).ok_or(Budget)?;
            if !cost.fits(AdmissionCost1098::capacity1112()) { return Err(Budget); }
            for (kind, owner_type, field) in postings {
                cost.work = cost.work.checked_add(1).ok_or(Budget)?;
                if !cost.fits(AdmissionCost1098::capacity1112()) { return Err(Budget); }
                if !extents.contains(entity, kind) {
                    literal_rewrites.push((owner_type, field));
                    if literal_rewrites.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
                }
            }
        }
        // The canonical cascade issuer proves no surviving source field
        // references deleted objects. Only literal-origin values can violate
        // that certificate. Ordinary deletions retain historical semantics.
        let mut cascade_ids = Vec::new_in(cfmd_allocator::MetadataAllocation);
        if let Some(deleted) = cascade_deleted_i0008 {
            if !transport.preserves_cascade_field_reference_origin_i0007() {
                for &(_, entity) in deleted {
                    cascade_ids.push(entity);
                    if cascade_ids.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
                    let (comparisons, postings) = transport.literal_cascade_rewrites_i0008(entity);
                    cost.work = cost.work.checked_add(comparisons.checked_add(1).ok_or(Budget)?).ok_or(Budget)?;
                    for posting in postings {
                        cost.work = cost.work.checked_add(1).ok_or(Budget)?;
                        literal_rewrites.push(posting);
                        if literal_rewrites.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
                    }
                    if !cost.fits(AdmissionCost1098::capacity1112()) { return Err(Budget); }
                }
                cascade_ids.sort_unstable(); cascade_ids.dedup();
            }
        }
        literal_rewrites.sort_unstable(); literal_rewrites.dedup();
        for (owner_type, field) in literal_rewrites {
            // Enumerate the sparse direct members of the inherited extent;
            // a dense bitmap scan would charge only its nonzero output.
            for actual in transport.source().schema.subtype_closure().descendants(owner_type) {
                cost.work = cost.work.checked_add(1).ok_or(Budget)?;
                if !cost.fits(AdmissionCost1098::capacity1112()) { return Err(Budget); }
                if let Some(owners) = after.carriers.get(&actual) {
                    for &owner in owners {
                        cost.work = cost.work.checked_add(1).ok_or(Budget)?;
                        coordinates.push((field, owner));
                        if coordinates.len() > MIGRATION_SUFFIX_MUTATIONS1090 * 2 || !cost.fits(AdmissionCost1098::capacity1112()) { return Err(Budget); }
                    }
                }
            }
        }
        coordinates.sort_unstable(); coordinates.dedup();
        if coordinates.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
        drop(_loss_phase);
        let rules = kernel_validation::CompiledRulePlan::compile(transport.target());
        if check_contracts {
            contract_owners.extend(coordinates.iter().map(|&(_, owner)| owner));
            contract_owners.sort_unstable(); contract_owners.dedup();
            if contract_owners.len() > MIGRATION_SUFFIX_MUTATIONS1090 { return Err(Budget); }
        }
        let mut pairs = Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut evaluate = |view: kernel_model::ModelNonRelationView<'_>, field, owner| -> Result<Option<Value>, FieldAdmissionFailureI0002> {
            let mut read_bytes = Some(0usize);
            let (value, nodes) = transport.evaluate_field_coordinate_i0002(view, field, owner, |value| {
                read_bytes = read_bytes.and_then(|n| n.checked_add(kernel_durability::checkpoint_value_encoded_len(value).ok()?));
            }).map_err(|_| Incompatible)?;
            let payload = value.as_ref().map_or(Ok(0), kernel_durability::checkpoint_value_encoded_len).map_err(|_| Budget)?;
            let cascade_work = payload.checked_mul(cascade_ids.len().checked_add(1).ok_or(Budget)?.ilog2() as usize + 1).ok_or(Budget)?;
            let read_bytes = read_bytes.ok_or(Budget)?;
            // Account for all rewrite inputs (including untouched merge
            // dependencies), constant/AST work, both encoded endpoints and
            // metadata. These are logical units, not a latency proof.
            cost.work = cost.work.checked_add(nodes.checked_mul(read_bytes.checked_add(payload).ok_or(Budget)?.max(1)).ok_or(Budget)?).and_then(|n| n.checked_add(if cascade_ids.is_empty() { 0 } else { cascade_work })).ok_or(Budget)?;
            cost.bytes = cost.bytes.checked_add(u64::try_from(payload).map_err(|_| Budget)?.checked_add(48).ok_or(Budget)?).ok_or(Budget)?;
            cost.coordinates = cost.coordinates.checked_add(1).ok_or(Budget)?;
            if !cost.fits(AdmissionCost1098::capacity1112()) { return Err(Budget); }
            Ok(value)
        };
        for (field, owner) in coordinates {
            let pre = evaluate(before, field, owner)?;
            let post = evaluate(after, field, owner)?;
            if let Some(value) = post.as_ref() {
                kernel_validation::validate_checkpoint_field_with_extents1062(transport.target(), registry, extents, &rules, field, owner, value)
                    .map_err(|_| Incompatible)?;
                registry.validate_values(transport.target(), std::iter::once(value)).map_err(|_| Incompatible)?;
                if !kernel_validation::checkpoint_value_has_zero_live_ref_measure1055(value,
                    &kernel_validation::DynamicViolationLocation::Field { field, entity: owner }, extents).map_err(|_| Incompatible)? {
                    return Err(Incompatible);
                }
            }
            if !cascade_ids.is_empty() {
                if let Some(value) = post.as_ref() {
                    let mut forbidden = false;
                    value.visit_entity_reference_ids(&mut |id| {
                        forbidden |= cascade_ids.binary_search(&id).is_ok();
                    });
                    if forbidden { return Err(Incompatible); }
                }
            }
            if pre != post { pairs.push((field, owner, pre, post)); }
        }
        // Evaluate the target projection for only changed owners. Rules may read
        // unchanged fields, so changed field endpoints alone are insufficient.
        // The scratch projection is not a second revision or a durable owner.
        if check_contracts && !contract_owners.is_empty() {
            let _phase = cfmd_allocator::AllocationPhase::start("ingress_i0007_target_contracts");
            let mut projection = kernel_model::ModelNonRelationState::default();
            for &owner in &contract_owners {
                for field in contract_context.schema.fields() {
                    if !extents.contains(owner, field.owner) { continue; }
                    if let Some(value) = evaluate(after, field.id, owner)? {
                        projection.non_relation_mut().fields.insert((field.id, owner), value);
                    }
                }
            }
            drop(evaluate);
            let schema_fields = contract_context.schema.fields().count();
            let required_fields = contract_context.schema.capabilities().try_fold(0usize, |n, cap| n.checked_add(cap.required_fields.len()).and_then(|n| n.checked_add(1))).ok_or(Budget)?;
            let rule_bytes = contract_context.schema.all_entity_rules().try_fold(0usize, |n, (_, rule)| n.checked_add(kernel_schema::canonical_semantic_rule_bytes(rule).len())).ok_or(Budget)?;
            let projected_bytes = projection.view().fields.values().try_fold(0usize, |n, value| n.checked_add(kernel_durability::checkpoint_value_encoded_len(value).ok()?)).ok_or(Budget)?;
            let contract_work = schema_fields.checked_add(required_fields).and_then(|n| n.checked_add(rule_bytes)).and_then(|n| n.checked_mul(contract_owners.len().checked_add(projected_bytes)?)).ok_or(Budget)?;
            cost.work = cost.work.checked_add(contract_work).ok_or(Budget)?;
            if !cost.fits(AdmissionCost1098::capacity1112()) { return Err(Budget); }
            kernel_validation::validate_changed_entity_contracts_i0004(contract_context, registry, projection.view(), extents, &rules, &contract_owners)
                .map_err(|_| Incompatible)?;
        }
        Ok(Self { pairs, cost })
    }

    fn apply_to(self, state: &mut kernel_model::ModelNonRelationState) -> Result<(), PhysicalExecutionError> {
        let fields = state.non_relation_mut().fields;
        for (field, owner, before, _) in &self.pairs {
            if fields.get(&(*field, *owner)) != before.as_ref() { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
        }
        fields.apply_canonical_writes_in1065(self.pairs.iter().map(|(field, owner, _, after)|
            ((*field, *owner), after.as_ref())), cfmd_allocator::MetadataAllocation);
        Ok(())
    }
}

impl NonlinearAdmission1107 {
    fn replay1251(&self)->Option<&crate::direct_relation_root::OrderedQueryLeaseReplay1107> {
        self.exact.as_ref().or_else(||self.bootstrap1251.as_ref()?.ready_replay())
    }
    fn matches_preview1251(&self,prepared:&PreparedFiniteQueryPreview1107)->bool {
        !prepared.shared_budget_busy1252 && Arc::ptr_eq(&self.plans,&prepared.plans) && self.revision==prepared.revision &&
        self.counts.shares_root_with(&prepared.counts_pin1255) &&
        match (self.replay1251(),&prepared.replay1254) {
            (Some(replay),Some(pinned))=>replay.same_cut1254(pinned),
            (None,None)=>true, // failed initialization: no transition can be admitted
            _=>false,
        }
    }
    fn preview_pin1251(&self,remaining:AdmissionCost1098)->FiniteQueryPreviewPin1107 {
        let replay=self.replay1251().cloned();
        let bootstrap1251=if replay.is_none(){self.bootstrap1251.clone()}else{None};
        FiniteQueryPreviewPin1107{counts1255:self.counts.clone(),join_inputs1126:Arc::clone(&self.join_inputs1126),plans:Arc::clone(&self.plans),replay,
            bootstrap1251,revision:self.revision,pointwise1116:self.pointwise1116.clone(),
            registry:self.registry.clone(),field_transport_i0002:self.field_transport_i0002.clone(),
            limit:self.graph_work_left.min(remaining.work),covered_limit1249:self.replay1251().map_or(kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114,|r|r.covered_left1249()),preview_budget1252:Arc::clone(&self.preview_budget1252)}
    }
    fn preview(&self, record: &DurableRevisionEffectRecord, mut cost: AdmissionCost1098,
        prepared: Option<&mut PreparedFiniteQueryPreview1107>, remaining: AdmissionCost1098)
        -> Option<(AdmissionCost1098, NonlinearCharge1107)> {
        if record.source_revision != self.revision { return None; }
        let effect = match &record.change {
            DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. } => effect,
            DurableRevisionChange::MixedRevision { carrier_effect: Some(effect), model_delta, model_complement: Some(reverse), .. } => {
                let multiplier = self.lifecycle_work1119?;
                let prepared = prepared.as_deref()?;
                if !self.matches_preview1251(prepared)
                    || !prepared.mixed1118.as_ref().is_some_and(|(delta, complement)| delta == model_delta && complement == reverse.as_ref())
                    || if let Some(transport) = &self.field_transport_i0002 {
                        !migration_transformed_delta_i0002(transport, model_delta) || !migration_transformed_delta_i0002(transport, reverse)
                    } else { !migration_lifecycle_delta1119(model_delta) || !migration_lifecycle_delta1119(reverse) } {
                    return None;
                }
                let coordinates = migration_model_coordinates1090(model_delta).checked_add(migration_model_coordinates1090(reverse))?;
                cost.work = cost.work.checked_add(coordinates.checked_mul(multiplier)?)?.checked_add(prepared.catalog_work_i0011)?;
                if self.field_transport_i0002.is_some() {
                    let extra = &prepared.field_preview_i0002.as_ref()?.as_ref().ok()?.cost;
                    cost.coordinates = cost.coordinates.checked_add(extra.coordinates)?;
                    cost.bytes = cost.bytes.checked_add(extra.bytes)?;
                    cost.work = cost.work.checked_add(extra.work)?;
                }
                if !cost.fits(remaining) { return None; }
                effect
            }
            _ => return None,
        };
        if self.pointwise1116.is_some() {
            let prepared = prepared.as_deref()?;
            if !self.matches_preview1251(prepared) { return None; }
            let (pinned_effect, extra) = prepared.pointwise1116.as_ref()?;
            if pinned_effect != effect { return None; }
            cost.coordinates = cost.coordinates.checked_add(extra.coordinates)?;
            cost.bytes = cost.bytes.checked_add(extra.bytes)?;
            cost.work = cost.work.checked_add(extra.work)?;
            if !cost.fits(remaining) { return None; }
        }
        // A positive-credit source record always has a transition from the
        // exact initial graph or its acknowledged successor, even in Building.
        let prepared=prepared?;
        if !self.matches_preview1251(prepared) {return None;}
        let replay=self.replay1251()?;
        let join_work=prepared.counts_next1255.as_ref()?.join_work;
        let step=prepared.transition.as_mut()?;
        let graph_work=step.work();
        for target in self.plans.iter() {
            let output=step.output(target.relation);
            cost.coordinates = cost.coordinates.checked_add(output.checked_mul(4)?)?;
            let row_bytes = target.width.checked_mul(32)?.checked_add(128)?;
            let fixed_bytes = u64::try_from(output.checked_mul(row_bytes)?).ok()?;
            let variable_bytes=if target.variable_columns==0||output==0{0}else{step.variable_bytes1112(target.relation)};
            cost.bytes = cost.bytes.checked_add(fixed_bytes)?.checked_add(variable_bytes)?;
            cost.work = cost.work.checked_add(output.checked_mul(4usize.checked_add(self.materialization_work1119)?)?)?;
        }
        // Every accepted source record can cause a private producer reseed,
        // even when its own output delta is empty. Reserve input work by
        // alias (self-Join counts twice), not the changed-output cardinality.
        // Eight logical visits per input cover census/seed and current
        // geometry checkpoint passes; this is not a CPU or history-size bound.
        cost.work = cost.work.checked_add(join_work)?;
        if graph_work > self.graph_work_left { return None; }
        cost.work = cost.work.checked_add(graph_work)?;
        if !cost.fits(remaining) { return None; }
        // The exact replay cut (including retired prefix and page debt) was
        // validated above. The existing WAL callback binds the actual id to
        // a private, pre-admitted log entry, without rebuilding graph/debt.
        if !step.physical_admitted1254(){
            #[cfg(test)]
            self.physical_rejected1114.set(true);
            return None;
        }
        let replay=step.bind_record(replay,record).ok()?;
        let counts=prepared.counts_next1255.take()?.next;
        Some((cost, NonlinearCharge1107 { revision: record.target_revision, counts, graph_work, replay }))
    }
    fn commit(&mut self,charge:NonlinearCharge1107)->RetiredOrdinaryQuery1289{
        self.revision=charge.revision;
        self.graph_work_left-=charge.graph_work;
        RetiredOrdinaryQuery1289{
            _counts:std::mem::replace(&mut self.counts,charge.counts),
            _exact:self.exact.replace(charge.replay),
        }
    }
}

struct RetiredOrdinaryQuery1289 {
    _counts:SourceCounts1259,
    _exact:Option<crate::direct_relation_root::OrderedQueryLeaseReplay1107>,
}

/// Common source ingress acknowledges one receipt on this guard. Additional
/// internal uses can still retain more owners without losing semantics.
#[derive(Default)]
struct DeferredOrdinaryQueries1289{
    first:Option<RetiredOrdinaryQuery1289>,
    more:Vec<RetiredOrdinaryQuery1289>,
}
impl DeferredOrdinaryQueries1289{
    fn push(&mut self,owner:RetiredOrdinaryQuery1289){
        if self.first.is_none(){self.first=Some(owner);}else{self.more.push(owner);}
    }
}

#[derive(Debug)]
struct LeaseRecordCharge1112 {
    source: RevisionId,
    target: RevisionId,
    id: kernel_change::RevisionEffectId,
    cost: AdmissionCost1098,
    graph_work: usize,
}
// A frozen bounded witness for the already admitted effects. Copy only scalar
// coordinates under the lane; payload validation takes place in the pinned
// causal reader, not again under the writer or lease mutex.
struct LeaseSuffixWitness1267 {
    charges: [Option<(RevisionId, RevisionId, kernel_change::RevisionEffectId)>; MIGRATION_SUFFIX_RECORDS1090],
    count: usize,
}
impl LeaseSuffixWitness1267 {
    fn coordinates1403(&self)->impl ExactSizeIterator<Item=(RevisionId,RevisionId,kernel_change::RevisionEffectId)>+'_ {
        self.charges[..self.count].iter().map(|charge|charge.expect("exact initialized suffix coordinates"))
    }
    #[cfg(test)]
    fn matches_validated_page1267(&self, records: &[Arc<DurableRevisionEffectRecord>]) -> bool {
        records.len() == self.count && records.iter().zip(&self.charges[..self.count]).all(|(record, charge)|
            *charge == Some((record.source_revision, record.target_revision, record.id)))
    }
}
/// Modular prefix sums are exact for any outstanding suffix: every component
/// of its credit is strictly below the integer modulus. Retired slots contain
/// only scalars and can be overwritten without dropping any owner.
#[derive(Debug,Default,Clone,Copy)]
struct LeaseChargeTotals1256 { cost:AdmissionCost1098, graph_work:usize }
impl LeaseChargeTotals1256 {
    fn add(self,charge:&LeaseRecordCharge1112)->Self{
        Self{cost:AdmissionCost1098{records:self.cost.records.wrapping_add(charge.cost.records),coordinates:self.cost.coordinates.wrapping_add(charge.cost.coordinates),bytes:self.cost.bytes.wrapping_add(charge.cost.bytes),work:self.cost.work.wrapping_add(charge.cost.work)},graph_work:self.graph_work.wrapping_add(charge.graph_work)}
    }
    fn since(self,earlier:Self)->Self{
        Self{cost:AdmissionCost1098{records:self.cost.records.wrapping_sub(earlier.cost.records),coordinates:self.cost.coordinates.wrapping_sub(earlier.cost.coordinates),bytes:self.cost.bytes.wrapping_sub(earlier.cost.bytes),work:self.cost.work.wrapping_sub(earlier.cost.work)},graph_work:self.graph_work.wrapping_sub(earlier.graph_work)}
    }
}
#[derive(Debug)]
struct LeaseChargeSlot1256 { charge:LeaseRecordCharge1112, through:LeaseChargeTotals1256 }
#[derive(Debug,Clone,Copy)]
struct LeaseChargeRefund1256 { count:usize, through:LeaseChargeTotals1256, refund:LeaseChargeTotals1256 }
#[derive(Debug)]
struct LeaseChargeQueue1255 {
    slots:Vec<Option<LeaseChargeSlot1256>,cfmd_allocator::MetadataAllocation>,
    head:usize,
    len:usize,
    before:LeaseChargeTotals1256,
}
impl LeaseChargeQueue1255 {
    fn new()->Self {
        let mut slots=Vec::with_capacity_in(MIGRATION_SUFFIX_RECORDS1090,cfmd_allocator::MetadataAllocation);
        slots.resize_with(MIGRATION_SUFFIX_RECORDS1090,||None);
        Self{slots,head:0,len:0,before:LeaseChargeTotals1256::default()}
    }
    fn len(&self)->usize{self.len}
    fn is_empty(&self)->bool{self.len==0}
    fn slot(&self,i:usize)->&LeaseChargeSlot1256{
        assert!(i<self.len);self.slots[(self.head+i)%self.slots.len()].as_ref().expect("admitted charge slot")
    }
    fn iter(&self)->impl Iterator<Item=&LeaseRecordCharge1112>{(0..self.len).map(|i|&self.slot(i).charge)}
    fn back(&self)->Option<&LeaseRecordCharge1112>{self.len.checked_sub(1).map(|i|&self.slot(i).charge)}
    fn push_back(&mut self,charge:LeaseRecordCharge1112){
        assert!(self.len<self.slots.len(),"charge exceeds issued record credit");
        let through=self.len.checked_sub(1).map_or(self.before,|i|self.slot(i).through).add(&charge);
        let index=(self.head+self.len)%self.slots.len();
        self.slots[index]=Some(LeaseChargeSlot1256{charge,through});self.len+=1;
    }
    fn prepare_refund1256(&self,prefix:RevisionId)->Option<LeaseChargeRefund1256>{
        let (mut lo,mut hi)=(0,self.len);
        while lo<hi{let mid=lo+(hi-lo)/2;if self.slot(mid).charge.target<prefix{lo=mid+1}else{hi=mid}}
        if lo==self.len || self.slot(lo).charge.target!=prefix{return None;}
        let through=self.slot(lo).through;
        Some(LeaseChargeRefund1256{count:lo+1,through,refund:through.since(self.before)})
    }
    fn apply_refund1256(&mut self,refund:LeaseChargeRefund1256){
        assert!(refund.count<=self.len);
        self.head=(self.head+refund.count)%self.slots.len();self.len-=refund.count;self.before=refund.through;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MigrationLeasePhase1115 { Building, Staged, Closed }

#[derive(Debug, Default)]
struct MigrationLeaseControl1115 {
    retired: Mutex<Option<AdmissionLeaseState1098>>,
}

/// Bounded instrumentation: exact count and max, logarithmic p99 upper
/// bound. No allocations or sorting while the lane lock is held.
#[derive(Debug)]
struct MigrationHolderStats1306 { turns:u64, max_ns:u64, bins:[u64;65] }
impl Default for MigrationHolderStats1306{
    fn default()->Self{Self{turns:0,max_ns:0,bins:[0;65]}}
}
impl MigrationHolderStats1306{
    fn record(&mut self,ns:u64){
        let index=(u64::BITS-ns.leading_zeros()) as usize;
        self.turns=self.turns.saturating_add(1);self.max_ns=self.max_ns.max(ns);
        self.bins[index]=self.bins[index].saturating_add(1);
    }
    fn p99_upper(&self)->u64{
        if self.turns==0{return 0;}
        let rank=(u128::from(self.turns)*99).div_ceil(100);
        let mut seen=0u128;
        for (index,count) in self.bins.iter().enumerate(){
            seen+=u128::from(*count);
            if seen>=rank{
                let upper=(1u128<<index)-1;
                return (upper as u64).min(self.max_ns);
            }
        }
        self.max_ns
    }
}
#[test]
fn cont1306_holder_diagnostic_never_allocates_during_a_turn(){
    let mut m=MigrationHolderStats1306::default();
    for ns in (0..100_000u64).rev(){m.record(ns);}
    assert_eq!((m.turns,m.max_ns),(100_000,99_999));
    assert!((98_999..=99_999).contains(&m.p99_upper()));
    m.record(u64::MAX);
    assert_eq!(m.max_ns,u64::MAX);
    assert!(std::mem::size_of::<MigrationHolderStats1306>()<=544);
}

#[derive(Debug)]
struct AdmissionLeaseState1098 {
    control1115: std::sync::Weak<MigrationLeaseControl1115>,
    phase1115: MigrationLeasePhase1115,
    // Outstanding committed source suffix only. A fully synced private target
    // prefix retires its debt. The WAL remains the sole durable record owner.
    anchor1112: RevisionId,
    charges1112: LeaseChargeQueue1255,
    closed_at1112: Option<std::time::Instant>,
    holder_samples1112:Option<MigrationHolderStats1306>,
    retired_records1112: usize,
    remaining: AdmissionCost1098,
    fanout: usize,
    nonlinear: Option<NonlinearAdmission1107>,
    waiting: bool,
    yield_to_writer: bool,
}
impl AdmissionLeaseState1098 {
    fn closed1115(&self) -> bool { self.phase1115 == MigrationLeasePhase1115::Closed }
    fn building1115(&self) -> bool { self.phase1115 == MigrationLeasePhase1115::Building }
    fn close1112(&mut self) {
        if !self.closed1115() {
            self.closed_at1112 = self.holder_samples1112.as_ref().map(|_|std::time::Instant::now());
            self.phase1115 = MigrationLeasePhase1115::Closed;
        }
    }
    fn record_charge1112(&mut self, charge: LeaseRecordCharge1112) {
        assert_eq!(charge.source, self.charges1112.back().map_or(self.anchor1112, |c| c.target));
        assert!(charge.target > charge.source);
        self.remaining.consume(charge.cost);
        self.charges1112.push_back(charge);
    }
    fn pin_suffix1267(&self, source: RevisionId, target: RevisionId) -> Option<LeaseSuffixWitness1267> {
        if source < self.anchor1112 || target < source || target != self.tail1256() {
            return None;
        }
        let mut witness = LeaseSuffixWitness1267 {
            charges: [None; MIGRATION_SUFFIX_RECORDS1090], count: 0,
        };
        let mut cursor = source;
        for charge in self.charges1112.iter().skip_while(|charge| charge.target <= source) {
            if charge.source != cursor { return None; }
            witness.charges[witness.count] = Some((charge.source, charge.target, charge.id));
            witness.count += 1;
            cursor = charge.target;
        }
        (cursor == target).then_some(witness)
    }
    fn tail1256(&self)->RevisionId{self.charges1112.back().map_or(self.anchor1112,|c|c.target)}
    fn pin_refund1256(&self,prefix:RevisionId)->Option<LeaseRefundPin1256>{
        if self.closed1115() || prefix==self.anchor1112{return None;}
        assert!(prefix>self.anchor1112 && prefix<=self.tail1256(),"synced prefix belongs to admitted source lineage");
        let charge=if self.tail1256()>prefix{Some(self.charges1112.prepare_refund1256(prefix).expect("synced charge prefix"))}else{None};
        Some(LeaseRefundPin1256{stamp:GroupLeaseStamp1237::capture(self),tail:self.tail1256(),prefix,charge})
    }
    // The exact cut was validated on reacquisition. No map construction or
    // prefix traversal is permitted here; old roots leave with the caller.
    fn apply_refund1256(&mut self,prepared:PreparedLeaseRefund1256)->crate::direct_relation_root::RetiredQueryPrefix1254{
        assert!(!self.closed1115() && prepared.matches(self));
        let charge=prepared.pin.charge.expect("advanced synchronized prefix");
        let retired=match (self.nonlinear.as_mut(),prepared.replay){
            (Some(owner),Some(replay))=>{
                let retired=replay.publish(owner.exact.as_mut().expect("active graph after bootstrap"));
                owner.graph_work_left+=charge.refund.graph_work;
                assert!(owner.graph_work_left<=MIGRATION_GRAPH_WORK1090);retired
            }
            (None,None)=>crate::direct_relation_root::RetiredQueryPrefix1254::default(),
            _=>panic!("prepared refund owner mismatch"),
        };
        self.charges1112.apply_refund1256(charge);
        self.remaining.refund1112(charge.refund.cost);
        self.anchor1112=prepared.pin.prefix;
        self.retired_records1112+=charge.count;
        retired
    }

}
#[derive(Debug, Default)]
struct AdmissionLane1098 {
    active: bool,
    holder: bool,
    lease: Option<AdmissionLeaseState1098>,
    #[cfg(test)]
    revoked_physical1115: bool,
}
impl AdmissionLane1098 {
    fn revoke_building1115(&mut self) -> bool {
        if !self.lease.as_ref().is_some_and(AdmissionLeaseState1098::building1115) { return false; }
        let retired = self.lease.take().expect("building lease");
        #[cfg(test)]
        { self.revoked_physical1115 = retired.nonlinear.as_ref().is_some_and(|o| o.physical_rejected1114.get()); }
        let control = retired.control1115.upgrade().expect("live migration owner under lane lock");
        let mut slot = control.retired.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        assert!(slot.is_none());
        *slot = Some(retired);
        true
    }
}
#[derive(Debug)]
struct DurableAdmissionError1090;
const MIGRATION_REVOKED1115: &str = "private migration revoked before synchronized target prefix";
fn migration_revoked1115() -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason: MIGRATION_REVOKED1115 }
}
const ADMISSION_EXHAUSTED1098: &str = "online migration lease requires source fence before publication";
fn admission_exhausted1098(error: &DurableRuntimeCommitError) -> bool {
    matches!(error, DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol { reason, .. }) if *reason == ADMISSION_EXHAUSTED1098)
}
struct DurableAdmissionTurn1090<'a, T> {
    owner: &'a DurableAdmission1090<T>,
    holder: bool,
    acquired1112: Option<std::time::Instant>,
    queue_wait1114: Option<u64>,
    parked_ns1114: u64,
    writer1114: bool,
    #[cfg(test)] migration_phase1651:Option<&'static str>,
}
impl<T> Drop for DurableAdmissionTurn1090<'_, T> {
    fn drop(&mut self) {
        use std::sync::atomic::Ordering::SeqCst;
        let mut lane = self.owner.lane1098();
        debug_assert!(lane.active && lane.holder == self.holder);
        lane.active = false;
        lane.holder = false;
        if self.holder {
            if let Some(lease) = lane.lease.as_mut() {
                lease.yield_to_writer = true;
                if let (Some(samples),Some(start))=(&mut lease.holder_samples1112,self.acquired1112){
                    samples.record(u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX));
                }
            }
        } else {
            if let Some(lease) = lane.lease.as_mut() { lease.yield_to_writer = false; }
            let next = self.owner.serving.fetch_add(1, SeqCst).wrapping_add(1);
            if self.owner.next.load(SeqCst) != next {
                let bucket = self.owner.bucket1091(next);
                let _sleep = bucket.sleep.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                bucket.wake.notify_all();
            }
        }
        self.owner.lane_wake.notify_all();
        drop(lane);
        #[cfg(test)]
        if let (Some(phase),Some(start))=(self.migration_phase1651,self.acquired1112){
            let hold=u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX).saturating_sub(self.parked_ns1114);
            eprintln!("CONT1651_NATIVE_TURN phase={phase} lease_holder={} hold_ns={hold} fifo_wait_ns={}",
                self.holder,self.queue_wait1114.unwrap_or_default());
        }
        if self.writer1114 {
            if let Some(wait)=self.queue_wait1114 {
                let hold_ns = self.acquired1112.map_or(0, |start| u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX)).saturating_sub(self.parked_ns1114);
                eprintln!("CONT1114_FIFO_WRITER wait_ns={wait} parked_ns={} hold_ns={hold_ns}",self.parked_ns1114);
            }
        }
    }
}
impl<T> DurableAdmissionTurn1090<'_, T> {
    fn lock_store1091(&self) -> Result<MutexGuard<'_, T>, DurableAdmissionError1090> {
        self.owner.store.lock().map_err(|_| DurableAdmissionError1090)
    }
    /// No store, root or birth guard may survive this transfer.
    fn park1098(&mut self, release_private:impl FnOnce()) {
        debug_assert!(!self.holder);
        let mut lane = self.owner.lane1098();
        if lane.lease.is_none() { return; }
        debug_assert!(lane.active && !lane.holder);
        if lane.revoke_building1115() { self.owner.lane_wake.notify_all(); return; }
        let parked=self.queue_wait1114.map(|_|std::time::Instant::now());
        self.writer1114=true;
        lane.active = false;
        lane.lease.as_mut().unwrap().close1112();
        self.owner.lane_wake.notify_all();
        drop(lane);
        release_private();
        let mut lane=self.owner.lane1098();
        while lane.active || lane.lease.is_some() { lane = self.owner.wait_lane1098(lane); }
        lane.active = true;
        if let Some(start)=parked {self.parked_ns1114=self.parked_ns1114.saturating_add(u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX));}
    }
}
struct LeaseRefundPin1256 {
    stamp:GroupLeaseStamp1237,
    tail:RevisionId,
    prefix:RevisionId,
    charge:Option<LeaseChargeRefund1256>,
}
struct PreparedLeaseRefund1256 {
    pin:LeaseRefundPin1256,
    replay:Option<crate::direct_relation_root::PreparedQueryPrefix1256>,
}
impl LeaseRefundPin1256 {
    fn prepare(self)->Result<PreparedLeaseRefund1256,PhysicalExecutionError>{
        let replay=if self.charge.is_some(){
            self.stamp.replay.as_ref().map(|r|r.prepare_prefix1256(self.prefix).and_then(|p|p.ok_or(PhysicalExecutionError::InvalidRevisionTransition))).transpose()?
        }else{None};
        Ok(PreparedLeaseRefund1256{pin:self,replay})
    }
}
impl PreparedLeaseRefund1256 {
    fn matches(&self,state:&AdmissionLeaseState1098)->bool{self.pin.tail==state.tail1256() && self.pin.stamp.matches(state)}
}
struct MigrationAdmissionLease1098<'a, T> { owner: &'a DurableAdmission1090<T>, control1115: Arc<MigrationLeaseControl1115> }
impl<T> Drop for MigrationAdmissionLease1098<'_, T> {
    fn drop(&mut self) {
        let mut lane = self.owner.lane1098();
        let mut retired = if self.matches1115(&lane) {
            debug_assert!(!lane.holder);
            lane.lease.as_mut().unwrap().close1112();
            self.owner.lane_wake.notify_all();
            while lane.active { lane = self.owner.wait_lane1098(lane); }
            lane.lease.take()
        } else {
            self.control1115.retired.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
        };
        let closed_ns = retired.as_ref().and_then(|state|state.closed_at1112).map_or(0,|time|time.elapsed().as_nanos());
        self.owner.lane_wake.notify_all();
        drop(lane);
        if let Some(state)=retired.as_mut(){
            if let Some(samples)=state.holder_samples1112.as_ref(){
                eprintln!("CONT1112_LEASE closed_ns={} max_holder_ns={} p99_holder_upper_ns={} holder_turns={} retired_records={} outstanding_records={}",
                    closed_ns,samples.max_ns,samples.p99_upper(),samples.turns,state.retired_records1112,state.charges1112.len());
            }
        }
        drop(retired);
    }
}
impl<'a,T> MigrationAdmissionLease1098<'a,T> {
    fn matches1115(&self, lane: &AdmissionLane1098) -> bool {
        lane.lease.as_ref().is_some_and(|l| l.control1115.as_ptr() == Arc::as_ptr(&self.control1115))
    }
    fn check_live1115(&self) -> Result<(), DurabilityError> {
        if self.matches1115(&self.owner.lane1098()) { Ok(()) } else { Err(migration_revoked1115()) }
    }
    fn initial_bootstrap1251(&self)->Result<Option<Arc<MigrationGraphBootstrap1251>>,DurabilityError> {
        let lane=self.owner.lane1098();
        if !self.matches1115(&lane){return Err(migration_revoked1115());}
        Ok(lane.lease.as_ref().and_then(|l|l.nonlinear.as_ref()).and_then(|o|o.bootstrap1251.clone()))
    }
    fn mark_staged1115(&self) {
        let mut lane = self.owner.lane1098();
        assert!(lane.active && lane.holder && self.matches1115(&lane));
        let lease = lane.lease.as_mut().unwrap();
        if lease.building1115() { lease.phase1115 = MigrationLeasePhase1115::Staged; }
    }
    fn close1098(&self) {
        let mut lane = self.owner.lane1098();
        assert!(self.matches1115(&lane) && lane.active && lane.holder);
        let lease = lane.lease.as_mut().unwrap();
        assert!(!lease.building1115());
        lease.close1112();
        self.owner.lane_wake.notify_all();
    }
    // Open-lease interposition certificate: after a holder releases, it sets
    // yield_to_writer under the same lock used to test queued FIFO tickets.
    // Once a head ticket exists, no second holder can acquire until a
    // non-holder releases. A later FIFO ticket can therefore see at most
    // one open holder before each still-ahead ticket and again at its own
    // head position. Closed lease/cancellation is a separate interval;
    // neither this ordering nor wall-clock samples bound storage service.
    fn enter1098(&self) -> Result<DurableAdmissionTurn1090<'a,T>, DurabilityError> {
        use std::sync::atomic::Ordering::SeqCst;
        let mut lane = self.owner.lane1098();
        if !self.matches1115(&lane) { return Err(migration_revoked1115()); }
        lane.lease.as_mut().unwrap().waiting = true;
        loop {
            if !self.matches1115(&lane) { return Err(migration_revoked1115()); }
            let lease = lane.lease.as_ref().unwrap();
            let queued = self.owner.next.load(SeqCst) != self.owner.serving.load(SeqCst);
            if !lane.active && (lease.closed1115() || !lease.yield_to_writer || !queued) { break; }
            lane = self.owner.wait_lane1098(lane);
        }
        lane.lease.as_mut().unwrap().waiting = false;
        lane.active = true;
        lane.holder = true;
        let acquired1112=lane.lease.as_ref().unwrap().holder_samples1112.as_ref().map(|_|std::time::Instant::now());
        Ok(DurableAdmissionTurn1090 { owner: self.owner, holder: true, acquired1112, queue_wait1114:None, parked_ns1114:0,writer1114:false,#[cfg(test)] migration_phase1651:None })
    }
    fn pin_suffix1267(&self, source: RevisionId, target: RevisionId) -> Option<LeaseSuffixWitness1267> {
        let lane = self.owner.lane1098();
        self.matches1115(&lane).then_some(())?;
        lane.lease.as_ref()?.pin_suffix1267(source, target)
    }
    // A retry can only lose to a new admitted record, or to closure. Until
    // this single holder refunds the fixed prefix, record credit decreases
    // monotonically. There are at most 256 such invalidations, not an
    // unbounded retry loop. Stale candidates are destroyed outside the turn.
    fn enter_with_refund1256(&self,prefix:RevisionId)
        ->Result<(DurableAdmissionTurn1090<'a,T>,Option<PreparedLeaseRefund1256>),DurableRuntimeCommitError>{
        let mut retries=0;
        loop{
            let pin={
                let lane=self.owner.lane1098();
                if !self.matches1115(&lane){return Err(DurableRuntimeCommitError::PrepareDurability(migration_revoked1115()));}
                lane.lease.as_ref().unwrap().pin_refund1256(prefix)
            };
            let prepared=pin.map(LeaseRefundPin1256::prepare).transpose()?;
            let turn=self.enter1098().map_err(DurableRuntimeCommitError::PrepareDurability)?;
            let valid={
                let lane=self.owner.lane1098();let state=lane.lease.as_ref().expect("active migration lease");
                state.closed1115() || prepared.as_ref().is_none_or(|p|p.matches(state))
            };
            if valid{return Ok((turn,prepared));}
            drop(turn);drop(prepared);
            retries+=1;
            if retries>MIGRATION_SUFFIX_RECORDS1090{return Err(PhysicalExecutionError::StalePreparedTransition.into());}
        }
    }
    fn retire_staged_prefix1112(&self,prefix:RevisionId,prepared:&mut Option<PreparedLeaseRefund1256>)
        ->Option<crate::direct_relation_root::RetiredQueryPrefix1254>{
        let mut lane=self.owner.lane1098();
        assert!(lane.active && lane.holder && self.matches1115(&lane));
        let state=lane.lease.as_mut().expect("live migration lease");
        if state.closed1115()||prefix==state.anchor1112{return None;}
        let candidate=prepared.take().expect("preformed synchronized refund");
        assert_eq!(candidate.pin.prefix,prefix);
        Some(state.apply_refund1256(candidate))
    }
    fn is_closed1108(&self) -> bool { { let lane = self.owner.lane1098(); self.matches1115(&lane) && lane.lease.as_ref().is_some_and(AdmissionLeaseState1098::closed1115) } }
    fn has_nonlinear1107(&self) -> bool { { let lane = self.owner.lane1098(); self.matches1115(&lane) && lane.lease.as_ref().is_some_and(|l| l.nonlinear.is_some()) } }
    fn query_replay1107(&self) -> Option<crate::direct_relation_root::OrderedQueryLeaseReplay1107> {
        let lane = self.owner.lane1098();
        if !self.matches1115(&lane) { return None; }
        lane.lease.as_ref()?.nonlinear.as_ref()?.exact.clone()
    }
    #[cfg(test)]
    fn remaining1098(&self) -> AdmissionCost1098 { self.owner.lane1098().lease.as_ref().unwrap().remaining }
}
struct DurableAdmissionGuard1090<'a, T> {
    store: MutexGuard<'a, T>,
    _turn: DurableAdmissionTurn1090<'a, T>,
    pending_charge: Option<(LeaseRecordCharge1112, Option<NonlinearCharge1107>)>,
    finite_query_preview1107: Option<PreparedFiniteQueryPreview1107>,
    relational_observation_charge_i0012: Option<PreparedRelationalObservationChargeI0012>,
    // Field order matters: release store/FIFO before retiring any actual
    // old source-count, graph, replay or observed allocator fund pages.
    retired_queries1289:DeferredOrdinaryQueries1289,
}
impl<T> std::ops::Deref for DurableAdmissionGuard1090<'_, T> {
    type Target = T;
    fn deref(&self) -> &T { &self.store }
}
impl<T> std::ops::DerefMut for DurableAdmissionGuard1090<'_, T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.store }
}
impl<T> DurableAdmissionGuard1090<'_,T> {
    fn park1098(self) {
        let Self { store, mut _turn, pending_charge, finite_query_preview1107, relational_observation_charge_i0012,retired_queries1289 } = self;
        drop(store);
        let mut private=Some((pending_charge,finite_query_preview1107,relational_observation_charge_i0012,retired_queries1289));
        _turn.park1098(||drop(private.take()));
        drop(_turn);
        drop(private);
    }
}
impl<T> DurableAdmission1090<T> {
    fn new(store: T) -> Self {
        Self {
            next: std::sync::atomic::AtomicU64::new(0),
            serving: std::sync::atomic::AtomicU64::new(0),
            waiters: std::array::from_fn(|_| AdmissionWaitBucket1091 { sleep: Mutex::new(()), wake: std::sync::Condvar::new() }),
            lane: Mutex::new(AdmissionLane1098::default()),
            lane_wake: std::sync::Condvar::new(),
            preview_budget1252:Arc::new(kernel_query::CoveredPreviewBudget1252::new(kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114)),
            bootstrap_query_budget1332:Arc::new(kernel_query::CoveredPreviewBudget1252::new(kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114)),
            store: Mutex::new(store),
        }
    }
    fn lane1098(&self) -> MutexGuard<'_,AdmissionLane1098> {
        self.lane.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    fn wait_lane1098<'a>(&self, lane: MutexGuard<'a,AdmissionLane1098>) -> MutexGuard<'a,AdmissionLane1098> {
        self.lane_wake.wait(lane).unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    fn bucket1091(&self, ticket: u64) -> &AdmissionWaitBucket1091 {
        &self.waiters[(ticket % ADMISSION_WAIT_BUCKETS1091 as u64) as usize]
    }
    fn enter1091(&self) -> DurableAdmissionTurn1090<'_, T> { self.enter_mode1098(false) }
    fn enter_mode1098(&self, supported: bool) -> DurableAdmissionTurn1090<'_,T> {
        use std::sync::atomic::Ordering::SeqCst;
        static MEASURE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        let requested=MEASURE.get_or_init(||std::env::var_os("CFMD_FIFO_WAIT1114").is_some()).then(std::time::Instant::now);
        let ticket = self.next.fetch_add(1, SeqCst);
        if self.serving.load(SeqCst) != ticket {
            let bucket = self.bucket1091(ticket);
            let mut sleep = bucket.sleep.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            while self.serving.load(SeqCst) != ticket {
                sleep = bucket.wake.wait(sleep).unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        }
        let mut lane = self.lane1098();
        loop {
            if lane.active { lane = self.wait_lane1098(lane); continue; }
            if !supported && lane.revoke_building1115() { self.lane_wake.notify_all(); }
            if let Some(lease) = lane.lease.as_mut() {
                if !supported { lease.close1112(); self.lane_wake.notify_all(); }
                if lease.closed1115() || lease.waiting && !lease.yield_to_writer {
                    lane = self.wait_lane1098(lane); continue;
                }
            }
            break;
        }
        lane.active = true;
        let acquired = requested.map(|_|std::time::Instant::now());
        DurableAdmissionTurn1090 { owner: self, holder: false, acquired1112: acquired,queue_wait1114:requested.map(|start|u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX)),parked_ns1114:0,writer1114:false,#[cfg(test)] migration_phase1651:None }
    }
    fn begin_lease1098<'a>(&'a self, turn: &DurableAdmissionTurn1090<'_,T>, fanout: usize) -> MigrationAdmissionLease1098<'a,T> {
        self.begin_lease1107(turn, fanout, None, RevisionId::new(0))
    }
    fn begin_lease1107<'a>(&'a self, turn: &DurableAdmissionTurn1090<'_,T>, fanout: usize, nonlinear: Option<NonlinearAdmission1107>, source: RevisionId) -> MigrationAdmissionLease1098<'a,T> {
        debug_assert!(std::ptr::eq(self,turn.owner) && !turn.holder);
        let mut lane = self.lane1098();
        assert!(lane.active && lane.lease.is_none());
        let control1115 = Arc::new(MigrationLeaseControl1115::default());
        #[cfg(test)]
        { lane.revoked_physical1115 = false; }
        lane.lease = Some(AdmissionLeaseState1098 {
            control1115: Arc::downgrade(&control1115), phase1115: MigrationLeasePhase1115::Building,
            anchor1112: source,
            charges1112: LeaseChargeQueue1255::new(),
            closed_at1112: None, holder_samples1112: std::env::var_os("CFMD_MIGRATION_TIMING1112").map(|_|MigrationHolderStats1306::default()), retired_records1112: 0,
            remaining: AdmissionCost1098::capacity1112(),
            fanout, nonlinear, waiting: false, yield_to_writer: false,
        });
        MigrationAdmissionLease1098 { owner: self, control1115 }
    }
    fn lock(&self) -> Result<DurableAdmissionGuard1090<'_, T>, DurableAdmissionError1090> { self.lock_mode1098(false) }
    /// Only explicitly audited reads or exact, receipt-charged writers use this lane.
    fn lock_supported1098(&self) -> Result<DurableAdmissionGuard1090<'_,T>, DurableAdmissionError1090> { self.lock_mode1098(true) }
    fn lock_mode1098(&self, supported: bool) -> Result<DurableAdmissionGuard1090<'_,T>,DurableAdmissionError1090> {
        let turn = self.enter_mode1098(supported);
        let store = self.store.lock().map_err(|_| DurableAdmissionError1090)?;
        Ok(DurableAdmissionGuard1090 { store, _turn: turn, pending_charge: None, finite_query_preview1107: None, relational_observation_charge_i0012: None, retired_queries1289:Default::default() })
    }
    #[cfg(test)]
    fn try_lock(&self) -> Result<DurableAdmissionGuard1090<'_, T>, DurableAdmissionError1090> {
        use std::sync::atomic::Ordering::SeqCst;
        let mut lane = self.lane1098();
        if lane.active || lane.lease.is_some() { return Err(DurableAdmissionError1090); }
        let serving = self.serving.load(SeqCst);
        self.next.compare_exchange(serving, serving.wrapping_add(1), SeqCst, SeqCst)
            .map_err(|_| DurableAdmissionError1090)?;
        lane.active = true;
        drop(lane);
        let turn = DurableAdmissionTurn1090 { owner: self, holder: false, acquired1112: None,queue_wait1114:None,parked_ns1114:0,writer1114:false,#[cfg(test)] migration_phase1651:None };
        let store = self.store.try_lock().map_err(|_| DurableAdmissionError1090)?;
        Ok(DurableAdmissionGuard1090 { store, _turn: turn, pending_charge: None, finite_query_preview1107: None, relational_observation_charge_i0012: None, retired_queries1289:Default::default() })
    }
}
/// Exact lease cut for a private group formation. Credit retirement or graph
/// activation invalidates a preview even when the source HEAD is unchanged.
struct GroupLeaseStamp1237 {
    control: std::sync::Weak<MigrationLeaseControl1115>,
    phase: MigrationLeasePhase1115,
    anchor: RevisionId,
    remaining: AdmissionCost1098,
    fanout: usize,
    plans: Option<Arc<Vec<NonlinearTargetPlan1111>>>,
    replay: Option<crate::direct_relation_root::OrderedQueryLeaseReplay1107>,
    work_left: Option<usize>,
    bootstrap1251: Option<std::sync::Weak<MigrationGraphBootstrap1251>>,
}
impl GroupLeaseStamp1237 {
    fn capture(lease: &AdmissionLeaseState1098) -> Self {
        let owner = lease.nonlinear.as_ref();
        Self { control: lease.control1115.clone(), phase: lease.phase1115,
            anchor: lease.anchor1112, remaining: lease.remaining, fanout: lease.fanout,
            plans: owner.map(|o| Arc::clone(&o.plans)),
            replay: owner.and_then(|o| o.exact.clone()),
            work_left: owner.map(|o| o.graph_work_left),
            bootstrap1251:owner.and_then(|o|o.bootstrap1251.as_ref()).map(Arc::downgrade) }
    }
    fn matches(&self, lease: &AdmissionLeaseState1098) -> bool {
        let owner = lease.nonlinear.as_ref();
        self.control.ptr_eq(&lease.control1115) && self.phase == lease.phase1115
            && self.anchor == lease.anchor1112 && self.remaining == lease.remaining && self.fanout == lease.fanout
            && match (&self.plans, owner) {
                (None,None) => true,
                (Some(plans),Some(owner)) => Arc::ptr_eq(plans,&owner.plans)
                    && self.work_left == Some(owner.graph_work_left)
                    && match (&self.bootstrap1251,&owner.bootstrap1251){
                        (None,None)=>true,
                        (Some(a),Some(b))=>std::ptr::eq(a.as_ptr(),Arc::as_ptr(b)),
                        _=>false,
                    }
                    && match (&self.replay, &owner.exact) {
                        (None,None) => true,
                        (Some(pinned),Some(replay)) => replay.same_cut1254(pinned),
                        _ => false,
                    },
                _ => false,
            }
    }
}
/// Private prefix of an active lease. Immutable graph pages are shared;
/// bounded outstanding step/debt metadata is provisional until WAL ACK.
struct GroupLeasePrefix1168 {
    remaining: AdmissionCost1098,
    fanout: usize,
    source: RevisionId,
    nonlinear: Option<NonlinearAdmission1107>,
    charges: Vec<LeaseRecordCharge1112, cfmd_allocator::MetadataAllocation>,
}
impl GroupLeasePrefix1168 {
    fn admit(&mut self, record: &DurableRevisionEffectRecord,
        source: &kernel_revision::RowlessRevisionCandidate,
        target: &kernel_revision::RowlessRevisionCandidate,
        cascade_deleted: Option<&BTreeSet<(SemanticId, kernel_types::EntityId)>>,
        read_charge: Option<&PreparedRelationalObservationChargeI0012>,
    ) -> Result<(), DurableRuntimeCommitError> {
        let exhausted = || DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol { offset: 0, reason: ADMISSION_EXHAUSTED1098 });
        if record.source_revision != self.source { return Err(exhausted()); }
        let cost = migration_record_cost1098(record, self.fanout).map_err(DurableRuntimeCommitError::PrepareDurability)?.ok_or_else(exhausted)?;
        let cost = if let Some(charge) = read_charge { charge.bind(record, cost).ok_or_else(exhausted)? }
            else if !record.intent.relational_causal_observations().is_empty() { return Err(exhausted()); }
            else { cost };
        if !cost.fits(self.remaining) { return Err(exhausted()); }
        let (cost, graph_work) = if let Some(owner) = self.nonlinear.as_mut() {
            let effect = match &record.change {
                DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. }
                | DurableRevisionChange::MixedRevision { carrier_effect: Some(effect), .. } => effect,
                _ => return Err(exhausted()),
            };
            let mut prepared=owner.preview_pin1251(self.remaining).compute_change_i0002(&record.change, source, target, cascade_deleted).ok_or_else(exhausted)?;
            // Competing private peaks are not permanent lease exhaustion:
            // discard the entire unacknowledged group and retry at a fresh cut.
            if prepared.shared_budget_busy1252 {return Err(PhysicalExecutionError::StalePreparedTransition.into());}
            if owner.field_transport_i0002.is_some() && prepared.mixed1118.is_some()
                && matches!(prepared.field_preview_i0002, Some(Err(FieldAdmissionFailureI0002::Incompatible))) {
                return Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol { offset: 0, reason: "migration field target incompatible with verified transport" }));
            }
            if prepared.pointwise_incompatible_i0013.as_ref() == Some(effect) {
                return Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol { offset: 0, reason: "migration row target incompatible with verified transport" }));
            }
            let (cost, charge) = owner.preview(record, cost, Some(&mut prepared), self.remaining).ok_or_else(exhausted)?;
            let graph_work = charge.graph_work;
            drop(owner.commit(charge)); // group prefix is still wholly detached
            (cost, graph_work)
        } else {
            if !matches!(&record.change, DurableRevisionChange::RelationData { .. }) { return Err(exhausted()); }
            (cost, 0)
        };
        self.remaining.consume(cost);
        self.charges.push(LeaseRecordCharge1112 { source: record.source_revision, target: record.target_revision,
            id: record.id, cost, graph_work });
        self.source = record.target_revision;
        Ok(())
    }
}
impl DurableAdmissionGuard1090<'_,DurableRevisionStore> {
    fn group_lease_stamp1237(&self) -> Option<GroupLeaseStamp1237> {
        self._turn.owner.lane1098().lease.as_ref().map(GroupLeaseStamp1237::capture)
    }
    fn matches_group_lease_stamp1237(&self, stamp: Option<&GroupLeaseStamp1237>) -> bool {
        let lane = self._turn.owner.lane1098();
        match (stamp,lane.lease.as_ref()) {
            (None,None) => true,
            (Some(stamp),Some(lease)) => stamp.matches(lease),
            _ => false,
        }
    }
    fn group_prefix1168(&self) -> Option<GroupLeasePrefix1168> {
        let lane = self._turn.owner.lane1098();
        let lease = lane.lease.as_ref()?;
        Some(GroupLeasePrefix1168 { remaining: lease.remaining, fanout: lease.fanout,
            source: lease.charges1112.back().map_or(lease.anchor1112, |c| c.target),
            nonlinear: lease.nonlinear.clone(), charges: Vec::new_in(cfmd_allocator::MetadataAllocation) })
    }
    fn publish_group_prefix1168(&mut self, prefix: Option<GroupLeasePrefix1168>)->Option<NonlinearAdmission1107> {
        let prefix=prefix?;
        let mut lane=self._turn.owner.lane1098();
        let lease=lane.lease.as_mut().expect("active group turn protects lease");
        for charge in prefix.charges{lease.record_charge1112(charge);}
        debug_assert_eq!(lease.remaining,prefix.remaining);
        // Lease graph and retained output/count pages can be large. Move
        // their original owner back to the caller; never destroy it in ACK.
        std::mem::replace(&mut lease.nonlinear,prefix.nonlinear)
    }
    fn pin_exact_query1107(&self) -> Option<FiniteQueryPreviewPin1107> {
        self.pin_query_preview1118(false)
    }
    fn pin_query_preview1118(&self, _mixed: bool) -> Option<FiniteQueryPreviewPin1107> {
        let lane = self._turn.owner.lane1098();
        let lease = lane.lease.as_ref()?;
        Some(lease.nonlinear.as_ref()?.preview_pin1251(lease.remaining))
    }
    /// A lease can activate or retire while the finite candidate is forming.
    /// Require a fresh pin on an active exact owner mismatch, never recompute
    /// this finite candidate's differential graph under FIFO.
    fn install_finite_query_preview1107(&mut self, prepared: Option<PreparedFiniteQueryPreview1107>) -> bool {
        self.install_query_preview1118(prepared, false)
    }
    fn install_query_preview1118(&mut self, prepared: Option<PreparedFiniteQueryPreview1107>, _mixed: bool) -> bool {
        let matched={
            let lane=self._turn.owner.lane1098();
            lane.lease.as_ref().and_then(|l|l.nonlinear.as_ref()).is_none_or(|owner|
                prepared.as_ref().is_some_and(|p|owner.matches_preview1251(p)))
        };
        // Even a stale/rejected pin is destroyed after the guard's turn,
        // never while validating the authority or holding the lane mutex.
        assert!(self.finite_query_preview1107.is_none());
        self.finite_query_preview1107=prepared;
        matched
    }
    /// The authored effect is a lower bound on the canonical record's work.
    /// No credit is consumed here; exact wire admission still precedes PREPARE.
    fn preflight_finite_effect1101(&self, coordinates: usize) -> bool {
        let owner = self._turn.owner;
        let mut lane = owner.lane1098();
        let Some(lease) = lane.lease.as_mut() else { return true; };
        let lower = AdmissionCost1098 { records: 1, coordinates, bytes: 0,
            work: coordinates.saturating_mul(lease.fanout.max(1)) };
        if lower.fits(lease.remaining) { return true; }
        if lane.revoke_building1115() { owner.lane_wake.notify_all(); return true; }
        lane.lease.as_mut().unwrap().close1112();
        owner.lane_wake.notify_all();
        false
    }

    fn prepare_with_credit1098(&mut self, descriptor: DurableRevisionDescriptor, durable_prepare: bool) -> Result<kernel_durability::DurablePrepareToken,DurabilityError> {
        self._turn.writer1114=true;
        let owner = self._turn.owner;
        let fanout = owner.lane1098().lease.as_ref().map(|lease| lease.fanout);
        let Some(fanout) = fanout else { return self.store.prepare_native_retry1152(descriptor, durable_prepare); };
        let mut charge = None;
        let prepared = &mut self.finite_query_preview1107;
        let relational_charge = self.relational_observation_charge_i0012.as_ref();
        let token = self.store.prepare_owned_admitted1098(descriptor, durable_prepare, |record| {
            let cost = if matches!(&record.change, DurableRevisionChange::RelationData { carrier_effect: Some(_), .. }) {
                migration_record_cost1098(record, fanout)?
            } else if matches!(&record.change, DurableRevisionChange::MixedRevision { carrier_effect: Some(_), .. })
                && prepared.as_ref().is_some_and(|p| p.mixed1118.is_some())
                && owner.lane1098().lease.as_ref().and_then(|l| l.nonlinear.as_ref()).is_some_and(|o| o.lifecycle_work1119.is_some()) {
                migration_record_cost1098(record, fanout)?
            } else { None };
            let cost = cost.and_then(|cost| {
                if let Some(charge) = relational_charge { charge.bind(record, cost) }
                else if record.intent.relational_causal_observations().is_empty() { Some(cost) }
                else { None }
            });
            let mut lane = owner.lane1098();
            let lease = lane.lease.as_mut().expect("active ordinary turn protects lease");
            // Incompatible target values are semantic rejection, not exhausted
            // credit. Revalidate lease identity, exact source and descriptor
            // pair before returning the rejection, before the WAL PREPARE.
            if let (Some(owner), Some(prepared), DurableRevisionChange::MixedRevision { model_delta, model_complement: Some(reverse), .. }) =
                (&lease.nonlinear, prepared.as_ref(), &record.change) {
                if owner.field_transport_i0002.is_some() && owner.revision == record.source_revision
                    && owner.matches_preview1251(prepared)
                    && prepared.mixed1118.as_ref().is_some_and(|(forward, complement)| forward == model_delta && complement == reverse.as_ref())
                    && matches!(prepared.field_preview_i0002, Some(Err(FieldAdmissionFailureI0002::Incompatible))) {
                    return Err(DurabilityError::Protocol { offset: 0, reason: "migration field target incompatible with verified transport" });
                }
            }
            if let (Some(plan), Some(prepared)) = (&lease.nonlinear, prepared.as_ref()) {
                let effect = match &record.change {
                    DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. }
                    | DurableRevisionChange::MixedRevision { carrier_effect: Some(effect), .. } => Some(effect),
                    _ => None,
                };
                if plan.pointwise1116.is_some() && plan.revision == record.source_revision
                    && plan.matches_preview1251(prepared)
                    && effect.is_some() && prepared.pointwise_incompatible_i0013.as_ref() == effect {
                    return Err(DurabilityError::Protocol { offset: 0, reason: "migration row target incompatible with verified transport" });
                }
            }
            let cost = cost.filter(|cost| cost.fits(lease.remaining)).and_then(|cost| match &lease.nonlinear {
                Some(owner) => owner.preview(record, cost, prepared.as_mut(), lease.remaining).map(|(cost, charge)| (cost, Some(charge))),
                None => Some((cost, None)),
            });
            if let Some((cost, nonlinear)) = cost.filter(|(cost, _)| cost.fits(lease.remaining)) {
                charge = Some((LeaseRecordCharge1112 { source: record.source_revision, target: record.target_revision,
                    id: record.id, cost, graph_work: nonlinear.as_ref().map_or(0, |charge| charge.graph_work) }, nonlinear)); Ok(())
            } else if lane.revoke_building1115() {
                owner.lane_wake.notify_all();
                Ok(())
            } else {
                lane.lease.as_mut().unwrap().close1112();
                owner.lane_wake.notify_all();
                Err(DurabilityError::Protocol { offset: 0, reason: ADMISSION_EXHAUSTED1098 })
            }
        });
        // If the WAL prepare fails after the callback, retain the private
        // successor until the guard releases the turn. No credit was ACKed.
        self.pending_charge = charge;
        token
    }
 }
impl RevisionDurability for DurableAdmissionGuard1090<'_,DurableRevisionStore> {
    fn durably_prepare(&mut self, descriptor: &DurableRevisionDescriptor) -> Result<kernel_durability::DurablePrepareToken,DurabilityError> {
        self.prepare_with_credit1098(descriptor.clone(), true)
    }
    fn durably_prepare_owned(&mut self, descriptor: DurableRevisionDescriptor) -> Result<kernel_durability::DurablePrepareToken,DurabilityError> {
        self.prepare_with_credit1098(descriptor, true)
    }
    fn prepare_deferred_owned(&mut self, descriptor: DurableRevisionDescriptor) -> Result<kernel_durability::DurablePrepareToken,DurabilityError> {
        self.prepare_with_credit1098(descriptor, false)
    }
    fn prepared_causal_receipt(&mut self, token: kernel_durability::DurablePrepareToken) -> Result<Option<Arc<DurableRevisionEffectRecord>>,DurabilityError> {
        self.store.prepared_causal_receipt(token)
    }
    fn durably_commit(&mut self, token: kernel_durability::DurablePrepareToken) -> Result<DurableCommitReceipt,DurabilityError> {
        let committed = self.store.durably_commit(token)?;
        if let Some((cost, nonlinear)) = self.pending_charge.take() {
            let mut lane = self._turn.owner.lane1098();
            let lease = lane.lease.as_mut().expect("active ordinary turn protects charged lease");
            assert_eq!(cost.id, token.revision_effect_id());
            assert_eq!(cost.target, token.target_revision());
            lease.record_charge1112(cost);
            if let Some(charge)=nonlinear{
                let retired=lease.nonlinear.as_mut().expect("charged graph owner").commit(charge);
                drop(lane);
                self.retired_queries1289.push(retired);
            }
        }
        Ok(committed)
    }
}
#[cfg(test)]
#[test]
fn cont1090_durable_admission_fifo_poison_and_no_barge() {
    let gate = Arc::new(DurableAdmission1090::new(Vec::<usize>::new()));
    let first = gate.lock().unwrap();
    let mut workers = Vec::new();
    for i in 0..8 {
        let g = Arc::clone(&gate);
        workers.push(std::thread::spawn(move || g.lock().unwrap().push(i)));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while gate.next.load(std::sync::atomic::Ordering::SeqCst) != i as u64 + 2 {
            assert!(std::time::Instant::now() < until, "ticket was not issued");
            std::thread::yield_now();
        }
    }
    assert!(gate.try_lock().is_err());
    drop(first);
    for worker in workers { worker.join().unwrap(); }
    assert_eq!(*gate.lock().unwrap(), (0..8).collect::<Vec<_>>());
    let g = Arc::clone(&gate);
    assert!(std::thread::spawn(move || { let _guard = g.lock().unwrap(); panic!("poison test"); }).join().is_err());
    assert!(gate.lock().is_err());
    assert!(gate.lock().is_err());
    assert!(gate.try_lock().is_err());
}

impl<R> DurableRuntime<R> {
    fn admit_reconstructible_root1090(&self) -> Result<DurableAdmissionGuard1090<'_, DurableRevisionStore>, PhysicalExecutionError> {
        let guard = self.durability.lock().map_err(|_| {
            let _ = self.cell.force_recovery_required();
            PhysicalExecutionError::RuntimePublicationPoisoned
        })?;
        if guard.requires_recovery() {
            let _ = self.cell.force_recovery_required();
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired);
        }
        Ok(guard)
    }
}

/// A panic after releasing the root lock must not leave a reader-visible
/// Serving state over an uncertain durable publication. Normal error paths
/// make their own more precise recovery decision.
struct PublicationUnwind1090<'a, R>(&'a RuntimeRevisionCell<R>);
impl<R> Drop for PublicationUnwind1090<'_, R> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let _ = self.0.force_recovery_required();
        }
    }
}

#[cfg(test)]
#[test]
fn cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo() {
    use std::sync::atomic::Ordering::SeqCst;
    let gate = Arc::new(DurableAdmission1090::new(Vec::<usize>::new()));
    let reservation = gate.enter1091();
    reservation.lock_store1091().unwrap().push(usize::MAX);
    // More than two complete rotations force collisions in every bucket.
    let count = ADMISSION_WAIT_BUCKETS1091 * 2 + 3;
    let mut workers = Vec::new();
    for i in 0..count {
        let worker_gate = Arc::clone(&gate);
        workers.push(std::thread::spawn(move || worker_gate.lock().unwrap().push(i)));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while gate.next.load(SeqCst) != i as u64 + 2 {
            assert!(std::time::Instant::now() < until, "waiter was not queued");
            std::thread::yield_now();
        }
    }
    assert!(gate.try_lock().is_err());
    assert_eq!(gate.serving.load(SeqCst), 0);
    assert_eq!(reservation.lock_store1091().unwrap().as_slice(), &[usize::MAX]);
    // Drop without mutation or publication: the next ordinary admission runs.
    drop(reservation);
    for worker in workers { worker.join().unwrap(); }
    assert_eq!(&gate.lock().unwrap()[1..], (0..count).collect::<Vec<_>>());
    let g = Arc::clone(&gate);
    assert!(std::panic::catch_unwind(move || {
        let _reservation = g.enter1091();
        panic!("cancel private preparation");
    }).is_err());
    assert_eq!(gate.lock().unwrap().len(), count + 1);
}

#[cfg(test)]
#[test]
fn cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane() {
    use std::sync::atomic::Ordering::SeqCst;
    let gate = Arc::new(DurableAdmission1090::new(Vec::<u64>::new()));
    let first = gate.enter1091();
    let lease = gate.begin_lease1098(&first, 1);
    drop(first);
    { let holder = lease.enter1098().unwrap(); lease.mark_staged1115(); drop(holder); }
    let initial = lease.remaining1098();
    let first_writer = gate.lock_supported1098().unwrap();
    assert_eq!(lease.remaining1098(),initial);
    drop(first_writer);
    let mut workers = Vec::new();
    for i in 0..4 {
        let g = Arc::clone(&gate);
        workers.push(std::thread::spawn(move || g.lock().unwrap().push(i)));
        let until = std::time::Instant::now()+std::time::Duration::from_secs(5);
        while gate.next.load(SeqCst) != i+3 {
            assert!(std::time::Instant::now()<until);
            std::thread::yield_now();
        }
    }
    let holder = lease.enter1098().unwrap();
    assert_eq!(gate.serving.load(SeqCst), 2);
    assert!(gate.try_lock().is_err());
    holder.lock_store1091().unwrap().push(100);
    drop(holder);
    drop(lease);
    for worker in workers { worker.join().unwrap(); }
    assert_eq!(*gate.lock().unwrap(), vec![100,0,1,2,3]);
    let turn=gate.enter1091();
    let second=gate.begin_lease1098(&turn,1);
    drop(turn);
    drop(second);
    assert_eq!(gate.lock().unwrap().len(),5);
}

#[cfg(test)]
#[test]
fn cont1115_revoked_lease_cannot_capture_replacement() {
    let gate = DurableAdmission1090::new(Vec::<u64>::new());
    let turn = gate.enter1091();
    let old = gate.begin_lease1098(&turn, 1);
    drop(turn);
    // Unsupported ordinary publisher revokes a building owner without waiting
    // for it to drop or acquiring a second publication lane.
    let turn = gate.enter1091();
    assert!(old.check_live1115().is_err());
    assert!(old.enter1098().is_err());
    turn.lock_store1091().unwrap().push(1);
    let replacement = gate.begin_lease1098(&turn, 1);
    drop(turn);
    drop(old);
    let holder = replacement.enter1098().unwrap();
    replacement.mark_staged1115();
    holder.lock_store1091().unwrap().push(2);
    drop(holder);
    drop(replacement);
    assert_eq!(*gate.lock().unwrap(), vec![1, 2]);
}

#[cfg(test)]
mod cont1150_type_work_tests {
    use super::*;
    use kernel_schema::{TypeExpr, TypeVar, ScalarType};
    #[test]
    fn lexical_guardedness() {
        let a=TypeVar(0); let b=TypeVar(1);
        let mu=|binder, body| TypeExpr::Mu{binder,body:Box::new(body)};
        let opt=|body| TypeExpr::Option(Box::new(body));
        assert!(migration_observation_type_i0019(&TypeExpr::Var(a)).is_none());
        assert!(migration_observation_type_i0019(&mu(a,TypeExpr::Var(a))).is_none());
        assert!(migration_observation_type_i0019(&mu(a,opt(mu(a,TypeExpr::Var(a))))).is_none());
        assert!(migration_observation_type_i0019(&mu(a,opt(mu(b,TypeExpr::Var(a))))).is_some());
        let work=migration_observation_type_i0019(&mu(a,opt(mu(b,opt(TypeExpr::Var(a)))))).unwrap();
        assert!(work.recursive);assert_eq!(work.visits,7);
        assert!(!migration_observation_type_i0019(&opt(TypeExpr::Scalar(ScalarType::Text))).unwrap().recursive);
    }
}



#[cfg(test)]
#[test]
fn cont1255_source_counts_sparse_alias_admission(){
    use kernel_semantics::{CarrierCommitEffect,CarrierMutation,SourceOccurrenceHandle,EquivalenceModule};
    use kernel_schema::{RelationDef,RelationSemantics,ScalarType,Schema,SemanticContext,SemanticEnvironment,TypeExpr};
    use kernel_types::{SchemaRevisionId,SemanticEnvId,StableRowHandle};
    let (a,b,eq)=(SemanticId::new(1),SemanticId::new(2),SemanticId::new(5000));
    let rev=RevisionId::new;let h=|slot|StableRowHandle{slot,generation:0};
    let carrier=|rel,slot,revision|Arc::new(kernel_model::Carrier::new_relation_occurrence(rel,Arc::new(vec![Value::I64(slot as i64)]),revision,h(slot),Arc::from([])));
    let delete=CarrierMutation::Delete{source:SourceOccurrenceHandle::new(rev(1),kernel_model::CarrierOwner::Relation(a),h(0)),old:carrier(a,0,rev(1))};
    let effect=CarrierCommitEffect::new(rev(1),rev(2),vec![delete.clone(),CarrierMutation::Create{new:carrier(a,8,rev(2))},CarrierMutation::Create{new:carrier(a,9,rev(2))},CarrierMutation::Create{new:carrier(SemanticId::new(8000),1,rev(2))}]);
    let mut baseline=SourceCountBootstrap1259::new(4096).unwrap();
    let expected=(1..=4096).map(|id|(SemanticId::new(id),7usize)).collect::<BTreeMap<_,_>>();
    for (&id,&n) in &expected { baseline.observe_source(id,||Some(n)).unwrap(); }
    assert_eq!(baseline.observe_source(a,||panic!("must not recensus an alias")),Some(7));
    assert!(baseline.observe_source(SemanticId::new(8000),||Some(1)).is_none());
    let counts=baseline.finish();
    assert!(counts.iter().eq(expected.iter()));
    let mut registry=kernel_semantics::SemanticRegistry::default();let mut env=SemanticEnvironment::new(SemanticEnvId::new(1));env.pin_module(eq,registry.install_equivalence(EquivalenceModule::I64Exact));
    let mut schema=Schema::new(SchemaRevisionId::new(1));schema.define_relation(RelationDef{id:a,columns:vec![TypeExpr::Scalar(ScalarType::I64)],semantics:RelationSemantics::Bag{column_equivalences:vec![eq]}}).unwrap();
    let context=SemanticContext{schema,environment:env};let expr=RelExpr::Union{left:Box::new(RelExpr::Scan(a)),right:Box::new(RelExpr::Scan(a))};
    let compiled=kernel_query::RelDifferentialProgram::compile(&expr,&context,&registry).unwrap();let plan=kernel_query::OccurrenceAdmissionPlan1107::compile(&compiled).unwrap().unwrap();
    let aliases=[JoinInputAdmission1126::Pointwise(a),JoinInputAdmission1126::Pointwise(a),JoinInputAdmission1126::Pointwise(b),JoinInputAdmission1126::Graph(plan)];
    let pool=Arc::new(kernel_query::CoveredPreviewBudget1252::new(16*1024*1024));
    let run=|cap|{let mut work=kernel_query::OccurrenceWork1105::new(65536).with_covered_scratch_limit1241(cap).with_shared_preview_budget1252(Arc::clone(&pool));let next=prepare_source_counts1255(&counts,&aliases,&effect,&mut work)?;let peak=work.covered_scratch_peak1241();let visits=work.used();assert_eq!(pool.reserved(),peak);Ok::<_,PhysicalExecutionError>((next,peak,visits,work.into_shared_preview_reservation1252()))};
    let (next,peak,visits,reservation)=run(usize::MAX).unwrap();assert_eq!(next.next[&a],8);assert_eq!(next.next[&b],7);assert_eq!(next.next.len(),counts.len());assert_eq!(next.join_work,8*(9*2+7+18));assert_eq!(counts[&a],7);assert!(peak<counts.estimated_heap_bytes());
    drop(next);drop(reservation);assert_eq!(pool.reserved(),0);
    assert!(matches!(run(peak-1),Err(PhysicalExecutionError::Query(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105))));assert_eq!(pool.reserved(),0);
    let (retry,exact,_,reservation)=run(peak).unwrap();assert_eq!(exact,peak);assert_eq!(retry.next[&a],8);assert_eq!(retry.join_work,344);drop(retry);drop(reservation);assert_eq!(pool.reserved(),0);
    let mut zero=SourceCounts1259::default();zero.insert(a,0usize);let bad=CarrierCommitEffect::new(rev(1),rev(2),vec![delete]);assert!(prepare_source_counts1255(&zero,&[],&bad,&mut kernel_query::OccurrenceWork1105::new(65536)).is_err());assert_eq!(zero[&a],0);
    // Emulate ACK followed by replay retirement: the preview token can
    // retire without freeing its live edited count pages. A pinned old cut
    // neither observes the successor nor draws preview-pool baseline bytes.
    let old=counts.clone();
    let (held,_,_,token)=run(peak).unwrap();
    let mut oracle=expected.clone();
    for mutation in effect.mutations() {
        let kernel_model::CarrierOwner::Relation(rel)=mutation.owner() else { unreachable!() };
        if let Some(n)=oracle.get_mut(&rel) {
            match mutation {
                CarrierMutation::Create{..}=>*n+=1,
                CarrierMutation::Delete{..}=>*n-=1,
                CarrierMutation::Update{..}=>{},
            }
        }
    }
    assert!(held.next.iter().eq(oracle.iter()));
    assert!(old.iter().eq(expected.iter()));
    assert!(old.shares_root_with(&counts));
    assert!(!held.next.shares_root_with(&old));
    let successor_pin=held.next.clone();
    drop(token);drop(held);
    let retained=pool.reserved();
    let metadata=kernel_query::OccurrenceWork1105::replay_backing_fund_layout1259();
    assert!(retained>metadata && retained<peak);
    assert!(successor_pin.iter().eq(oracle.iter()));
    drop(successor_pin);
    assert_eq!(pool.reserved(),0);
    assert!(old.iter().eq(expected.iter()));
    println!("CONT1259_COUNTS relations=4096 affected=1 aliases=4 peak={peak} retained={retained} visits={visits} join_work=344 exact=true one_short=true underflow=true pinned=true PASS");
}

#[cfg(test)]
#[test]
fn cont1259_source_counts_retained_exact_layout() {
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation};
    let rel=SemanticId::new(1);
    let mut baseline=SourceCountBootstrap1259::new(3).unwrap();
    let baseline_count=|n| SemanticId::new(n);
    for id in 1..=3 { baseline.observe_source(baseline_count(id),||Some(id as usize)).unwrap(); }
    let baseline_pool=Arc::clone(baseline.pool.as_ref().unwrap());
    let counts=baseline.finish();
    let metadata=kernel_query::OccurrenceWork1105::replay_backing_fund_layout1259();
    assert_eq!(counts.structural_node_count(),1);
    let baseline_bytes=counts.estimated_heap_bytes()+metadata;
    assert_eq!(baseline_pool.reserved(),baseline_bytes);

    let r1=RevisionId::new(1);let r2=RevisionId::new(2);
    let handle=kernel_types::StableRowHandle{slot:1,generation:0};
    let carrier=Arc::new(kernel_model::Carrier::new_relation_occurrence(rel,Arc::new(vec![Value::I64(8)]),r2,handle,Arc::from([])));
    let effect=CarrierCommitEffect::new(r1,r2,vec![CarrierMutation::Create{new:carrier}]);
    let pool=Arc::new(kernel_query::CoveredPreviewBudget1252::new(1<<20));
    let mut work=kernel_query::OccurrenceWork1105::new(8).with_shared_preview_budget1252(Arc::clone(&pool));
    let next=prepare_source_counts1255(&counts,&[JoinInputAdmission1126::Pointwise(rel)],&effect,&mut work).unwrap();
    let expected=[(SemanticId::new(1),2),(SemanticId::new(2),2),(SemanticId::new(3),3)];
    assert!(next.next.iter().map(|(k,v)|(*k,*v)).eq(expected));
    assert_eq!(next.join_work,16);
    assert_eq!(next.next.structural_node_count(),1);
    assert!(!next.next.shares_root_with(&counts));
    let peak=pool.reserved();
    let actual_successor_leaf=next.next.estimated_heap_bytes();
    drop(work);
    // One independent one-leaf oracle: no routes and no shared pages.
    assert_eq!(pool.reserved(),actual_successor_leaf+metadata);
    assert_eq!(baseline_pool.reserved(),baseline_bytes);
    assert!(peak>pool.reserved());
    drop(counts);
    assert_eq!(baseline_pool.reserved(),0);
    assert_eq!(pool.reserved(),actual_successor_leaf+metadata);
    assert!(next.next.iter().map(|(k,v)|(*k,*v)).eq(expected));
    drop(next);
    assert_eq!(pool.reserved(),0);
    println!("CONT1259_COUNTS_EXACT peak={peak} baseline={baseline_bytes} successor={} isolated=true last_release=true PASS",actual_successor_leaf+metadata);
}

#[cfg(test)]
#[test]
fn cont1255_charge_ring_wrap_and_refund(){
    let gate=DurableAdmission1090::new(());let turn=gate.enter1091();let lease=gate.begin_lease1098(&turn,1);drop(turn);
    let holder=lease.enter1098().unwrap();lease.mark_staged1115();
    let mut lane=gate.lane1098();let state=lane.lease.as_mut().unwrap();let capacity=state.charges1112.slots.capacity();let rev=RevisionId::new;
    let charge=|i:u64|LeaseRecordCharge1112{source:rev(i-1),target:rev(i),id:kernel_change::RevisionEffectId(u128::from(i)),cost:AdmissionCost1098{records:1,coordinates:1,bytes:2,work:3},graph_work:0};
    state.charges1112.before=LeaseChargeTotals1256{cost:AdmissionCost1098{records:usize::MAX-3,coordinates:usize::MAX-2,bytes:u64::MAX-1,work:usize::MAX-7},graph_work:usize::MAX};
    for i in 1..=255{state.record_charge1112(charge(i));}
    let stale_append=state.pin_refund1256(rev(128)).unwrap().prepare().unwrap();
    state.record_charge1112(charge(256));assert_eq!(state.remaining.records,0);assert!(!stale_append.matches(state));
    let stale_refund=state.pin_refund1256(rev(128)).unwrap().prepare().unwrap();
    let candidate=state.pin_refund1256(rev(128)).unwrap().prepare().unwrap();drop(state.apply_refund1256(candidate));assert_eq!(state.remaining.records,128);assert!(!stale_refund.matches(state));
    for i in 257..=384{state.record_charge1112(charge(i));}assert_eq!(state.remaining.records,0);assert_eq!(state.charges1112.slots.capacity(),capacity);
    assert!(state.charges1112.iter().map(|c|c.target).eq((129..=384).map(rev)));
    let mut pin=state.pin_refund1256(rev(384)).unwrap();pin.charge=state.charges1112.prepare_refund1256(rev(384));let candidate=pin.prepare().unwrap();drop(state.apply_refund1256(candidate));assert_eq!(state.remaining,AdmissionCost1098::capacity1112());assert!(state.charges1112.is_empty());assert_eq!(state.retired_records1112,384);
    drop(lane);drop(holder);drop(lease);
    println!("CONT1255_CHARGE_RING records=384 refunded=128+256 wrapped=true integer_wrap=true stale_append=true stale_refund=true no_growth=true credit_exact=true PASS");
}

#[cfg(test)]
#[test]
fn cont1255_park_releases_preview_before_wait(){
    use std::{sync::mpsc::sync_channel,time::Duration,sync::atomic::Ordering::SeqCst};
    let gate=DurableAdmission1090::new(());let turn=gate.enter1091();let lease=gate.begin_lease1098(&turn,1);drop(turn);
    let prepared={let holder=lease.enter1098().unwrap();lease.mark_staged1115();let mut lane=gate.lane1098();let state=lane.lease.as_mut().unwrap();
        for i in 1..=2{state.record_charge1112(LeaseRecordCharge1112{source:RevisionId::new(i-1),target:RevisionId::new(i),id:kernel_change::RevisionEffectId(u128::from(i)),cost:AdmissionCost1098{records:1,coordinates:1,bytes:1,work:1},graph_work:0});}
        let pin=state.pin_refund1256(RevisionId::new(1)).unwrap();drop(lane);drop(holder);pin.prepare().unwrap()};
    std::thread::scope(|scope|{
        let (ready,observed)=sync_channel(0);let g=&gate;
        let worker=scope.spawn(move||{
            let mut work=kernel_query::OccurrenceWork1105::new(65536).with_shared_preview_budget1252(Arc::clone(&g.preview_budget1252));
            work.reserve_plan_layout1253(4096).unwrap();let mut turn=g.enter_mode1098(true);
            let ticket=g.serving.load(SeqCst);turn.park1098(||{drop(work);ready.send(ticket).unwrap();});
        });
        let ticket=observed.recv_timeout(Duration::from_secs(5)).unwrap();assert_eq!(gate.serving.load(SeqCst),ticket);assert_eq!(gate.preview_budget1252.reserved(),0);
        {let lane=gate.lane1098();assert!(!lane.active);let state=lane.lease.as_ref().unwrap();assert!(state.closed1115());assert!(!prepared.matches(state));assert_eq!(state.remaining.records,254);}
        {let holder=lease.enter1098().unwrap();let mut candidate=Some(prepared);assert!(lease.retire_staged_prefix1112(RevisionId::new(1),&mut candidate).is_none());assert!(candidate.is_some());drop(holder);drop(candidate);}
        drop(lease);worker.join().unwrap();assert_eq!(gate.serving.load(SeqCst),ticket+1);
    });
    println!("CONT1255_PARK_RELEASE reserved_before=4096 reserved_parked=0 ticket_preserved=true PASS");
}

#[test]
fn cont1323_open_fifo_holder_interleaves_at_most_once_per_head_ticket(){
    use std::sync::atomic::Ordering::SeqCst;
    fn spin(mut f:impl FnMut()->bool){
        let deadline=std::time::Instant::now()+std::time::Duration::from_secs(8);
        while !f(){
            assert!(std::time::Instant::now()<deadline,"controller failed to reach deterministic barrier");
            std::thread::yield_now();
        }
    }
    for n in [1u64,4,16]{
        let gate=DurableAdmission1090::new(Vec::<Option<u64>>::with_capacity(2*n as usize+4));
        let initial=gate.enter1091();
        let lease=gate.begin_lease1098(&initial,1);
        std::thread::scope(|scope|{
            for i in 0..n{
                let gate=&gate;
                scope.spawn(move||gate.lock_supported1098().unwrap().push(Some(i)));
                spin(||gate.next.load(SeqCst)==i+2);
            }
            scope.spawn(||{
                for i in 0..=n{
                    let turn=lease.enter1098().unwrap();
                    if i==0{lease.mark_staged1115();}
                    turn.lock_store1091().unwrap().push(None);
                    drop(turn);
                }
            });
            spin(||gate.lane1098().lease.as_ref().unwrap().waiting);
            drop(initial);
        });
        drop(lease);
        let trace=gate.lock_supported1098().unwrap();
        let mut holders=0;
        let mut expected=0;
        for event in trace.iter(){
            if let Some(writer)=event{
                assert!(holders<=1,"queued head {expected} saw {holders} open holder turns");
                assert_eq!(*writer,expected,"FIFO must not skip parked tickets");
                expected+=1;holders=0;
            }else{holders+=1;}
        }
        assert_eq!(expected,n);
        assert_eq!(trace.len(),2*n as usize+1);
        println!("CONT1323_OPEN_FIFO queued={n} max_one_holder_per_head=true exact_ticket_order=true PASS");
    }
}

#[test]
fn cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide(){
    use kernel_query::{OccurrenceWork1105,RelQueryError};
    let gate=DurableAdmission1090::new(());
    let bound=kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114;
    let boot=&gate.bootstrap_query_budget1332;
    let residual=&gate.preview_budget1252;
    let work=|pool:&Arc<_>|OccurrenceWork1105::new(0).with_shared_preview_budget1252(Arc::clone(pool));
    let mut first=work(boot);let mut second=work(boot);let mut preview=work(residual);
    first.reserve_plan_layout1253(bound-1024).unwrap();
    second.reserve_plan_layout1253(1024).unwrap();
    assert_eq!(boot.reserved(),bound);
    assert_eq!(second.reserve_plan_layout1253(1),Err(RelQueryError::OccurrenceSharedBudgetBusy1252));
    assert_eq!(boot.reserved(),bound,"failed additional reservation does not acquire an owner");
    preview.reserve_plan_layout1253(bound).unwrap();
    assert_eq!(residual.reserved(),bound,"bootstrap does not debit residual admission");
    assert_eq!(boot.reserved().checked_add(residual.reserved()),Some(2*bound));
    drop(first);
    second.reserve_plan_layout1253(bound-1024).unwrap();
    assert_eq!(boot.reserved(),bound);
    drop(second);drop(preview);
    assert_eq!((boot.reserved(),residual.reserved()),(0,0));
    println!("CONT1333_RUNTIME_CLASSES bootstrap={bound} residual={bound} exact_overlap=true one_short_unchanged=true all_released=true PASS");
}
