//! Source-native physical + semantic occurrence lineage.
//!
//! This owner deliberately does not contain or construct `PhysicalStore`.
//! A prepared candidate is an immutable complete successor of the accepted
//! physical/B1 brick. General materialization and WAL cutover remain separate.
use kernel_query::{
    OccurrenceWork1105, OrderedOccurrenceForest1232, OrderedOccurrenceGraph1105,
    ScanOccurrenceChange1105,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock, RwLock};

use kernel_persistent::{PersistentOrdMap, PersistentOrdSet};
type ReplayMap1257<K, V> =
    kernel_persistent::AllocatedOrdMap1257<K, V, kernel_query::ReplayBackingAllocation1257>;
pub(crate) type NativePhysicalLocations1655 = ReplayMap1257<StableRowHandle, PhysicalRowId>;
use kernel_query::{RelType, RelationBaseDeltaAdvance, RelationBaseWitness, RelationDelta, Row};
// Requested-layout ceiling for the covered Query capture/Rank workspace.
// Use the existing residual byte ceiling as an independent scratch policy;
// it is not a debit from suffix wire bytes or a bound on the entire heap.
fn migration_query_work1241(logical: usize) -> OccurrenceWork1105 {
    OccurrenceWork1105::new(logical)
        .with_covered_scratch_limit1241(kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114)
        .with_placement_text_limit1512(kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114)
}

use kernel_schema::SemanticContext;
use kernel_semantics::{
    CarrierCommitEffect, CarrierMutation, SemanticRegistry, SourceOccurrenceHandle,
};
use kernel_types::{RevisionId, SemanticId, StableRowHandle};
mod physical_debt1114;
pub(crate) use physical_debt1114::OrderedPhysicalDebt1114;
use physical_debt1114::{OrderedPhysicalPlacement1114, PageSpans1114, PhysicalPageSpan1114};

use crate::SemanticIndexBinding;
use crate::rnd_cont62_chunk_authority::{ChunkAuthority62, ChunkCodec, PhysicalShape63};
use crate::semantic_quotient_physical::{
    MaterializedSemanticQuotientSupportState, SemanticQuotientSupportBinding,
    build_semantic_quotient_support_state, prepare_semantic_quotient_component_refresh,
};
use crate::storage_impl::{
    DirectSemanticEncodedAuthority169, MaterializedI64IndexState, MaterializedObservableAtomState,
    MaterializedSemanticQuotientFactorState, MaterializedSemanticStatisticsState,
    SemanticKeyStatistics,
};
use crate::{
    I64IndexBinding, LayoutBinding, PhysicalExecutionError, PhysicalRowId, SemanticFiberProfile,
    UnifiedArtifactId,
};

/// Physical codec descriptor, independent of semantic equivalence and client schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectChunkEncoding {
    RowMajor,
    ColumnMajor,
    TypedColumns,
}

impl DirectChunkEncoding {
    const fn codec(self) -> ChunkCodec {
        match self {
            Self::RowMajor => ChunkCodec::RowMajorV1,
            Self::ColumnMajor => ChunkCodec::ColumnMajorV2,
            Self::TypedColumns => ChunkCodec::TypedColumnsV3,
        }
    }
}

/// Sparse touched B1 coordinates issued by one verified residual prefix.
/// Exact replay can share this original backing; copying the relation map
/// never copies the handle roster or extends its reservation separately.
struct NativeTouchedRun1687 {
    handles: Vec<StableRowHandle, kernel_query::ReplayBackingAllocation1257>,
    _charge: kernel_query::ReplayHeaderCharge1257,
}
type NativeTouchedCertificate1687 = Option<Arc<NativeTouchedRun1687>>;
impl NativeTouchedRun1687 {
    fn issue(
        touched: ReplayMap1257<StableRowHandle, ()>,
        work: &mut OccurrenceWork1105,
    ) -> Result<NativeTouchedCertificate1687, PhysicalExecutionError> {
        if touched.is_empty() {
            return Ok(None);
        }
        let budget = || kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let entries = plan_layout1253::<StableRowHandle>(touched.len())?;
        let header = std::alloc::Layout::new::<[usize; 2]>()
            .extend(std::alloc::Layout::new::<Self>())
            .map_err(|_| budget())?
            .0
            .pad_to_align()
            .size();
        let allocator = work.replay_backing_allocator1257()?;
        work.reserve_plan_layout1253(header.checked_add(entries).ok_or_else(budget)?)?;
        let mut handles = Vec::new_in(allocator.clone());
        handles
            .try_reserve_exact(touched.len())
            .map_err(|_| budget())?;
        handles.extend(touched.keys().copied());
        let index = touched.estimated_heap_bytes();
        drop(touched);
        work.release_plan_layout1253(index);
        let charge = allocator.charge_header(header);
        Ok(Some(Arc::new(Self {
            handles,
            _charge: charge,
        })))
    }
}
/// A private, independently admitted migration image cache. A retry can
/// retain exact source and target witnesses, not caller-supplied bytes.
pub(crate) struct CertifiedMigrationReuse1086 {
    source: Arc<DirectRelationSetRoot>,
    target: Arc<DirectRelationSetRoot>,
    images1621: Arc<Vec<kernel_durability::DurablePhysicalRelationImage>>,
    registry_epoch1628: kernel_semantics::RegistryValidationEpoch,
    ordered_required1628: bool,
    transport: Arc<kernel_transport::SchemaMigrationTransport>,
    query_graphs1105: ReplayMap1257<SemanticId, OrderedOccurrenceGraph1105>,
    query_touched1105: ReplayMap1257<SemanticId, NativeTouchedCertificate1687>,
}

/// The lease owns the exact ordered graph transitions of accepted source
/// commits. Graph snapshots share persistent nodes with the initial target.
/// No physical rows, B1 root or alternate WAL authority live in this log.
#[derive(Debug, Clone)]
pub(crate) struct OrderedQueryLeaseReplay1107 {
    anchor: RevisionId,
    graph: Arc<OrderedQueryLeaseGraph1112>,
    steps: ReplayMap1257<RevisionId, OrderedQueryLeaseStep1107>,
    work_used: usize,
    covered_pending1249: usize,
    physical_debt1114: Option<Arc<OrderedPhysicalDebt1114>>,
}
/// Immutable graph roots. A writer also pins the exact outstanding replay
/// cut so physical debt can be prepared against the current retired prefix.
#[derive(Debug, Clone)]
pub(crate) struct OrderedQueryLeaseGraph1112 {
    cursor: RevisionId,
    semantic: kernel_types::SemanticRevision,
    dependencies: Arc<BTreeSet<SemanticId>>,
    graphs: PersistentOrdMap<
        SemanticId,
        (
            Arc<BTreeSet<SemanticId>>,
            OrderedOccurrenceGraph1105,
            OrderedPhysicalPlacement1114,
        ),
    >,
}
#[derive(Debug)]
pub(crate) struct OrderedQueryLeasePreview1107 {
    semantic: kernel_types::SemanticRevision,
    effect: kernel_semantics::CarrierCommitEffect,
    successor: Arc<OrderedQueryLeaseGraph1112>,
    edits: PersistentOrdMap<SemanticId, (Arc<Vec<kernel_query::OccurrenceChange1105>>, u64)>,
    work: usize,
    covered_peak1249: usize,
    retirement_headroom1256: usize,
    capture_bytes1250: usize,
    page_spans1114: PageSpans1114,
    // Last field: release only after the preview-owned backing is destroyed.
    _covered_reservation1252: Option<kernel_query::CoveredPreviewReservation1252>,
}
#[derive(Debug, Clone)]
struct OrderedQueryLeaseStep1107 {
    // The private successor has exactly one unbound entry. The WAL assigns
    // the real id under authority; no predicted identity or second journal.
    id: Option<kernel_change::RevisionEffectId>,
    preview: Arc<OrderedQueryLeasePreview1107>,
}
/// A fully formed graph, page debt and replay-map successor, except for the
/// canonical record id assigned by the existing durable admission callback.
/// The exact predecessor remains pinned through ACK or stale rejection.
#[derive(Debug)]
pub(crate) struct PreparedOrderedQueryReplay1254 {
    predecessor: OrderedQueryLeaseReplay1107,
    transition: Arc<OrderedQueryLeasePreview1107>,
    successor: Option<OrderedQueryLeaseReplay1107>,
}
impl PreparedOrderedQueryReplay1254 {
    pub(crate) fn work(&self) -> usize {
        self.transition.work
    }
    pub(crate) fn output(&self, relation: SemanticId) -> usize {
        self.transition
            .edits
            .get(&relation)
            .map_or(0, |(delta, _)| delta.len())
    }
    pub(crate) fn variable_bytes1112(&self, relation: SemanticId) -> u64 {
        self.transition
            .edits
            .get(&relation)
            .map_or(0, |(_, bytes)| *bytes)
    }
    pub(crate) fn physical_admitted1254(&self) -> bool {
        self.successor.is_some()
    }
    pub(crate) fn bind_record(
        &mut self,
        live: &OrderedQueryLeaseReplay1107,
        record: &kernel_durability::DurableRevisionEffectRecord,
    ) -> Result<OrderedQueryLeaseReplay1107, PhysicalExecutionError> {
        if ordered_query_record_effect1107(record, self.transition.semantic)?
            != &self.transition.effect
            || record.validate_identity().is_err()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        self.bind_id1254(live, record.id)
    }
    fn bind_id1254(
        &mut self,
        live: &OrderedQueryLeaseReplay1107,
        id: kernel_change::RevisionEffectId,
    ) -> Result<OrderedQueryLeaseReplay1107, PhysicalExecutionError> {
        if !self.predecessor.same_cut1254(live) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let mut next = self
            .successor
            .take()
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let target = self.transition.effect.target_revision();
        // Consuming insertion already privatized this exact path. Binding a
        // scalar id is allocation-free, even while the old cut is pinned.
        assert_eq!(
            next.steps.cow_path_layout1245(&target, false),
            Some(0),
            "prepared replay entry must be private"
        );
        let entry = next.steps.get_mut(&target).expect("prepared replay entry");
        assert!(entry.id.is_none() && Arc::ptr_eq(&entry.preview, &self.transition));
        entry.id = Some(id);
        Ok(next)
    }
}
/// Single private retirement candidate. The original preview tokens escrow
/// its temporary COW layout; the predecessor pins them even at a full pool.
#[derive(Debug)]
pub(crate) struct PreparedQueryPrefix1256 {
    successor: OrderedQueryLeaseReplay1107,
    loan: Option<kernel_query::RetirementBackingLoan1257>,
    predecessor: OrderedQueryLeaseReplay1107,
    count: usize,
    requested: usize,
}
impl PreparedQueryPrefix1256 {
    pub(crate) fn publish(
        mut self,
        live: &mut OrderedQueryLeaseReplay1107,
    ) -> RetiredQueryPrefix1254 {
        assert!(
            self.predecessor.same_cut1254(live),
            "stale prefix retirement"
        );
        if let Some(loan) = self.loan.as_mut() {
            loan.commit();
        }
        let old = std::mem::replace(live, self.successor);
        RetiredQueryPrefix1254 {
            _loan: self.loan,
            _pin: Some(old),
            #[cfg(test)]
            count: self.count,
        }
    }
}
/// Keep the superseded replay and debt roots alive until the holder releases
/// its FIFO turn, rather than collecting/cloning every retired step in it.
#[derive(Debug, Default)]
pub(crate) struct RetiredQueryPrefix1254 {
    _loan: Option<kernel_query::RetirementBackingLoan1257>,
    _pin: Option<OrderedQueryLeaseReplay1107>,
    #[cfg(test)]
    count: usize,
}
#[cfg(test)]
impl RetiredQueryPrefix1254 {
    fn len(&self) -> usize {
        self.count
    }
}
fn plan_layout1253<T>(count: usize) -> Result<usize, kernel_query::RelQueryError> {
    std::alloc::Layout::array::<T>(count)
        .map(|layout| layout.size())
        .map_err(|_| kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)
}
fn plan_arc_layout1253<T>() -> Result<usize, kernel_query::RelQueryError> {
    std::alloc::Layout::new::<[usize; 2]>()
        .extend(std::alloc::Layout::new::<T>())
        .map(|(layout, _)| layout.pad_to_align().size())
        .map_err(|_| kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)
}
#[cfg(test)]
impl OrderedQueryLeaseGraph1112 {
    pub(crate) fn cursor(&self) -> RevisionId {
        self.cursor
    }
}
impl OrderedQueryLeaseReplay1107 {
    #[cfg(test)]
    pub(crate) fn preview_effect(
        &self,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &SemanticRegistry,
        limit: usize,
        covered_limit1249: usize,
        shared_budget1252: Arc<kernel_query::CoveredPreviewBudget1252>,
    ) -> Result<PreparedOrderedQueryReplay1254, PhysicalExecutionError> {
        self.preview_effect_with1255(
            effect,
            registry,
            limit,
            covered_limit1249,
            shared_budget1252,
            |_| Ok(()),
        )
        .map(|(preview, _)| preview)
    }
    pub(crate) fn preview_effect_with1255<T>(
        &self,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &SemanticRegistry,
        limit: usize,
        covered_limit1249: usize,
        shared_budget1252: Arc<kernel_query::CoveredPreviewBudget1252>,
        prepare: impl FnOnce(&mut OccurrenceWork1105) -> Result<T, PhysicalExecutionError>,
    ) -> Result<(PreparedOrderedQueryReplay1254, T), PhysicalExecutionError> {
        let graph_pin = &self.graph;
        let _phase = cfmd_allocator::AllocationPhase::start("migration1107_graph_preflight");
        if effect.source_revision() != graph_pin.cursor
            || effect.target_revision() <= graph_pin.cursor
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut work = migration_query_work1241(limit)
            .with_covered_scratch_limit1241(covered_limit1249.min(self.covered_left1249()))
            .with_raw_text_limit1262(kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114)
            .with_shared_preview_budget1252(shared_budget1252);
        let prepared = prepare(&mut work)?;
        let mut edits = PersistentOrdMap::<
            SemanticId,
            (Arc<Vec<kernel_query::OccurrenceChange1105>>, u64),
        >::default();
        let mut computed = PersistentOrdMap::<usize, SemanticId>::default();
        let changes = ordered_query_effect_changes1107(effect, &graph_pin.dependencies, &mut work)?;
        // Exact shallow capture is diagnostic only; admission uses the complete covered peak.
        let capture_bytes1250 = work.source_capture_live1255();
        let mut forest = graph_pin.graphs.values().next().map(|(_, graph, _)| {
            OrderedOccurrenceForest1232::transition(graph.semantic_context1232(), registry, changes)
        });
        let mut next_graphs = graph_pin.graphs.clone();
        let mut page_spans1114 = Vec::new_in(cfmd_allocator::MetadataAllocation);
        for (&relation, (deps, graph, placement)) in &graph_pin.graphs {
            let owner = graph.compilation_owner1231();
            let shared = computed.get(&owner).copied().filter(|prior| {
                graph_pin
                    .graphs
                    .get(&prior)
                    .is_some_and(|(prior_deps, prior_graph, _)| {
                        deps == prior_deps && graph.shares_state1231(prior_graph)
                    })
            });
            let (next, delta) = if let Some(prior) = shared {
                let (delta, _) = edits
                    .get(&prior)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                let (_, next, _) = next_graphs
                    .get(&prior)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                work.charge(delta.len())?;
                (next.clone(), Arc::clone(delta))
            } else {
                let forest = forest
                    .as_mut()
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                if !forest.affects(deps) {
                    continue;
                }
                let result = forest.advance_shared1253(graph, &mut work)?;
                work.insert_plan_map1253(&mut computed, owner, relation)?;
                result
            };
            let mut bytes = 0u64;
            for entry in delta
                .iter()
                .flat_map(|d| d.before.iter().chain(d.after.iter()))
            {
                for value in entry.row.iter() {
                    let n = match value {
                        kernel_model::Value::Unit
                        | kernel_model::Value::Bool(_)
                        | kernel_model::Value::I64(_)
                        | kernel_model::Value::F64Bits(_) => continue,
                        kernel_model::Value::Text(text) => {
                            kernel_durability::checkpoint_text_encoded_len(text)
                        }
                        _ => kernel_durability::checkpoint_value_encoded_len(value),
                    }
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
                    bytes = bytes
                        .checked_add(
                            u64::try_from(n)
                                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                        )
                        .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                }
            }
            let (placement, spans) =
                placement.preview(relation, graph, &next, &delta, &mut work)?;
            let needed = page_spans1114
                .len()
                .checked_add(spans.len())
                .ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            if needed > page_spans1114.capacity() {
                let old = plan_layout1253::<PhysicalPageSpan1114>(page_spans1114.capacity())?;
                work.reserve_plan_layout1253(plan_layout1253::<PhysicalPageSpan1114>(needed)?)?;
                page_spans1114
                    .try_reserve_exact(spans.len())
                    .map_err(|_| kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                work.release_plan_layout1253(old);
            }
            page_spans1114.extend_from_slice(&spans);
            let span_bytes = plan_layout1253::<PhysicalPageSpan1114>(spans.capacity())?;
            drop(spans);
            work.release_plan_layout1253(span_bytes);
            work.reserve_plan_layout1253(
                next_graphs
                    .cow_path_layout1245(&relation, false)
                    .ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?,
            )?;
            let (_, graph, old_placement) = next_graphs
                .get_mut(&relation)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            *graph = next;
            *old_placement = placement;
            work.insert_plan_map1253(&mut edits, relation, (delta, bytes))?;
        }
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
            eprintln!(
                "CONT1232_FOREST_PREVIEW shared_nodes={} work={} payload={} rank_scratch_peak={} rank_scratch_requested={} covered_scratch_peak={} normalization_peak={} key_backing_reserved={} message_peak={}",
                forest
                    .as_ref()
                    .map_or(0, OrderedOccurrenceForest1232::reused_nodes),
                work.used(),
                work.payload_used(),
                work.rank_scratch_peak_bytes1235(),
                work.rank_scratch_requested_bytes1235(),
                work.covered_scratch_peak1241(),
                work.normalization_peak1242(),
                work.key_backing_reserved1243(),
                work.message_peak1244()
            );
        }
        let computed_bytes = computed.estimated_heap_bytes();
        drop(computed);
        work.release_plan_layout1253(computed_bytes);
        // The current prefix can retire while this candidate is being built.
        // Prepare its exact debt successor against the pinned replay cut; a
        // changed cut invalidates it, never merge it again under FIFO.
        let debt = self
            .physical_debt1114
            .as_deref()
            .unwrap_or(&OrderedPhysicalDebt1114::default())
            .reserve(effect.target_revision(), &page_spans1114, &mut work)?;
        let mut next_steps = self.steps.clone();
        next_steps.set_allocator1257(work.replay_backing_allocator1257()?);
        if debt.is_some() {
            work.reserve_plan_layout1253(plan_arc_layout1253::<OrderedPhysicalDebt1114>()?)?;
            // Reserve the entire insertion envelope before moving the ledger
            // into the preview. The log owns only the Arc, not copied rows.
            let path = next_steps
                .cow_path_layout1245(&effect.target_revision(), true)
                .ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            let growth = next_steps
                .private_insert_layout_bound1240()
                .ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.reserve_plan_layout1253(
                path.checked_add(growth)
                    .ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?,
            )?;
        }
        work.reserve_plan_layout1253(plan_arc_layout1253::<OrderedQueryLeaseGraph1112>()?)?;
        let successor = Arc::new(OrderedQueryLeaseGraph1112 {
            cursor: effect.target_revision(),
            semantic: graph_pin.semantic,
            dependencies: Arc::clone(&graph_pin.dependencies),
            graphs: next_graphs,
        });
        work.reserve_plan_layout1253(plan_arc_layout1253::<OrderedQueryLeasePreview1107>()?)?;
        let retirement_headroom1256 = if debt.is_some() {
            let bytes = Self::retirement_headroom1256(page_spans1114.len())?;
            work.reserve_retirement_headroom1256(bytes)?;
            bytes
        } else {
            0
        };
        let transition = Arc::new(OrderedQueryLeasePreview1107 {
            semantic: graph_pin.semantic,
            effect: effect.clone(),
            successor,
            edits,
            work: work.used(),
            covered_peak1249: work.covered_scratch_peak1241(),
            retirement_headroom1256,
            capture_bytes1250,
            page_spans1114,
            _covered_reservation1252: work.into_shared_preview_reservation1252(),
        });
        let successor = if let Some(debt) = debt {
            let (steps, old) = next_steps.into_insert1085(
                effect.target_revision(),
                OrderedQueryLeaseStep1107 {
                    id: None,
                    preview: Arc::clone(&transition),
                },
            );
            assert!(old.is_none(), "monotone replay target");
            let debt = debt.into_shared1258(steps.allocator1257());
            Some(Self {
                anchor: self.anchor,
                graph: Arc::clone(&transition.successor),
                steps,
                work_used: self
                    .work_used
                    .checked_add(transition.work)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
                covered_pending1249: self
                    .covered_pending1249
                    .checked_add(transition.covered_peak1249)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
                physical_debt1114: Some(debt),
            })
        } else {
            None
        };
        Ok((
            PreparedOrderedQueryReplay1254 {
                predecessor: self.clone(),
                transition,
                successor,
            },
            prepared,
        ))
    }
    pub(crate) fn cursor(&self) -> RevisionId {
        self.graph.cursor
    }
    pub(crate) fn work_used(&self) -> usize {
        self.work_used
    }
    // Covered requested-layout debt of outstanding committed transitions only.
    // A synchronized prefix transfers to the resident anchor; this is neither
    // a process heap limit nor a concurrent preview or physical I/O bound.
    pub(crate) fn covered_left1249(&self) -> usize {
        kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114 - self.covered_pending1249
    }
    pub(crate) fn same_cut1254(&self, other: &Self) -> bool {
        self.anchor == other.anchor
            && Arc::ptr_eq(&self.graph, &other.graph)
            && self.steps.shares_root_with(&other.steps)
            && (match (&self.physical_debt1114, &other.physical_debt1114) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            })
            && self.work_used == other.work_used
            && self.covered_pending1249 == other.covered_pending1249
    }
    #[cfg(test)]
    pub(crate) fn graph_pin1112(&self) -> Arc<OrderedQueryLeaseGraph1112> {
        Arc::clone(&self.graph)
    }
    pub(crate) fn covered_used1250(&self) -> usize {
        self.covered_pending1249
    }
    #[cfg(test)]
    pub(crate) fn capture_used1251(&self) -> usize {
        self.steps
            .values()
            .map(|step| step.preview.capture_bytes1250)
            .sum()
    }
    pub(crate) fn physical_debt_totals1114(&self) -> (usize, usize, usize) {
        self.physical_debt1114
            .as_deref()
            .map_or((0, 0, 0), OrderedPhysicalDebt1114::totals)
    }
    fn retirement_headroom1256(spans: usize) -> Result<usize, kernel_query::RelQueryError> {
        use kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
        let replay=ReplayMap1257::<RevisionId,OrderedQueryLeaseStep1107>::private_remove_layout_for_entries1256(crate::runtime_impl::MIGRATION_SUFFIX_RECORDS1090).ok_or(Budget)?;
        replay
            .checked_add(plan_arc_layout1253::<OrderedPhysicalDebt1114>()?)
            .and_then(|n| {
                n.checked_add(kernel_query::RetirementBackingLoan1257::metadata_layout1257(1)?)
            })
            .and_then(|n| n.checked_add(OrderedPhysicalDebt1114::retirement_headroom1256(spans)?))
            .ok_or(Budget)
    }
    pub(crate) fn prepare_prefix1256(
        &self,
        prefix: RevisionId,
    ) -> Result<Option<PreparedQueryPrefix1256>, PhysicalExecutionError> {
        use kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
        if prefix <= self.anchor || prefix > self.cursor() || !self.steps.contains_key(&prefix) {
            return Ok(None);
        }
        let count = self
            .steps
            .partition_point_keys1210(|target| *target <= prefix);
        let (escrow, work_refund, byte_refund) = self
            .steps
            .iter()
            .take(count)
            .try_fold((0usize, 0usize, 0usize), |(h, w, b), (_, step)| {
                assert!(step.id.is_some(), "retire only bound records");
                Some((
                    h.checked_add(step.preview.retirement_headroom1256)?,
                    w.checked_add(step.preview.work)?,
                    b.checked_add(step.preview.covered_peak1249)?,
                ))
            })
            .ok_or(Budget)?;
        let mut work = OccurrenceWork1105::new(usize::MAX).with_covered_scratch_limit1241(escrow);
        work.reserve_plan_layout1253(plan_arc_layout1253::<OrderedPhysicalDebt1114>()?)?;
        work.reserve_plan_layout1253(
            kernel_query::RetirementBackingLoan1257::metadata_layout1257(count).ok_or(Budget)?,
        )?;
        let loan = if self
            .steps
            .values()
            .take(count)
            .all(|s| s.preview._covered_reservation1252.is_some())
        {
            Some(kernel_query::RetirementBackingLoan1257::new(
                count,
                self.steps.values().take(count).map(|s| {
                    (
                        s.preview._covered_reservation1252.as_ref().unwrap(),
                        s.preview.retirement_headroom1256,
                    )
                }),
            )?)
        } else {
            #[cfg(not(test))]
            {
                return Err(Budget.into());
            }
            #[cfg(test)]
            {
                assert!(
                    self.steps
                        .values()
                        .take(count)
                        .all(|s| s.preview._covered_reservation1252.is_none())
                );
                None
            }
        };
        let alloc = loan.as_ref().map(|l| l.allocator()).unwrap_or_default();
        let mut successor = self.clone();
        if count == self.steps.len() {
            successor.steps = ReplayMap1257::default();
            successor.physical_debt1114 = None;
        } else {
            let mut debt = successor.physical_debt1114.as_deref().map_or_else(
                OrderedPhysicalDebt1114::default,
                OrderedPhysicalDebt1114::clone_for_edit1258,
            );
            successor.steps.set_allocator1257(alloc.clone());
            for (&target, step) in self.steps.iter().take(count) {
                debt.retire(target, &step.preview.page_spans1114, &mut work, &alloc)?;
                work.reserve_plan_layout1253(
                    successor.steps.private_remove_layout1256().ok_or(Budget)?,
                )?;
                let (next, removed) = std::mem::take(&mut successor.steps).into_remove1085(&target);
                assert!(removed.is_some());
                successor.steps = next;
            }
            successor.physical_debt1114 = Some(debt.into_shared1258(&alloc));
        }
        successor.work_used = successor
            .work_used
            .checked_sub(work_refund)
            .expect("exact work refund");
        successor.covered_pending1249 = successor
            .covered_pending1249
            .checked_sub(byte_refund)
            .expect("exact layout refund");
        successor.anchor = prefix;
        let requested = work.covered_scratch_peak1241();
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
            eprintln!("CONT1256_RETIRE_PREP count={count} escrow={escrow} requested={requested}");
        }
        Ok(Some(PreparedQueryPrefix1256 {
            successor,
            loan,
            predecessor: self.clone(),
            count,
            requested,
        }))
    }
    #[cfg(test)]
    pub(crate) fn retire_prefix1112(
        &mut self,
        prefix: RevisionId,
    ) -> Option<RetiredQueryPrefix1254> {
        if prefix == self.anchor {
            return Some(RetiredQueryPrefix1254::default());
        }
        self.prepare_prefix1256(prefix)
            .unwrap()
            .map(|candidate| candidate.publish(self))
    }
    fn steps_for_suffix1108(
        &self,
        source: RevisionId,
        target: RevisionId,
        records: &[Arc<kernel_durability::DurableRevisionEffectRecord>],
    ) -> Option<usize> {
        if source < self.anchor || source > target || self.cursor() != target {
            return None;
        }
        let start = self
            .steps
            .partition_point_keys1210(|revision| *revision <= source);
        if self.steps.len().checked_sub(start)? != records.len() {
            return None;
        }
        let mut cursor = source;
        for ((key, step), record) in self.steps.iter_from_rank1103(start).zip(records) {
            if record.source_revision != cursor
                || record.target_revision <= cursor
                || *key != record.target_revision
                || step.preview.effect.source_revision() != record.source_revision
                || step.preview.effect.target_revision() != record.target_revision
                || step.id != Some(record.id)
                || record.validate_identity().is_err()
            {
                return None;
            }
            cursor = record.target_revision;
        }
        (cursor == target).then_some(start)
    }
}

/// One read-only proof for the complete original suffix shared by every
/// target. The causal records and the exact replay map are immutable.
struct VerifiedMigrationSuffix1460<'a> {
    records: &'a [Arc<kernel_durability::DurableRevisionEffectRecord>],
    replay: Option<(&'a OrderedQueryLeaseReplay1107, usize)>,
}
impl<'a> VerifiedMigrationSuffix1460<'a> {
    fn new(
        source: RevisionId,
        target: RevisionId,
        records: &'a [Arc<kernel_durability::DurableRevisionEffectRecord>],
        replay: Option<&'a OrderedQueryLeaseReplay1107>,
    ) -> Result<Self, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if let Some(replay) = replay {
            let rank = replay
                .steps_for_suffix1108(source, target, records)
                .ok_or_else(invalid)?;
            return Ok(Self {
                records,
                replay: Some((replay, rank)),
            });
        }
        let mut cursor = source;
        for record in records {
            if record.source_revision != cursor
                || record.target_revision <= cursor
                || record.validate_identity().is_err()
            {
                return Err(invalid());
            }
            cursor = record.target_revision;
        }
        if cursor != target {
            return Err(invalid());
        }
        Ok(Self {
            records,
            replay: None,
        })
    }
    fn replay_steps(
        &self,
    ) -> Option<impl Iterator<Item = (&RevisionId, &OrderedQueryLeaseStep1107)>> {
        self.replay
            .map(|(replay, rank)| replay.steps.iter_from_rank1103(rank))
    }
}

/// Compose the certified occurrence path into the smallest legal placement
/// windows. A derivation that dies/reappears must cross a window boundary so
/// its original stable slot remains consumed, even if absent at cutover.
struct PrivatePlacementWindow1112 {
    start: OrderedOccurrenceGraph1105,
    records: usize,
    pending: PersistentOrdMap<StableRowHandle, kernel_query::OccurrenceChange1105>,
    removals: Vec<StableRowHandle, cfmd_allocator::MetadataAllocation>,
}
impl PrivatePlacementWindow1112 {
    fn new(start: &OrderedOccurrenceGraph1105) -> Self {
        Self {
            start: start.clone(),
            records: 0,
            pending: PersistentOrdMap::default(),
            removals: Vec::new_in(cfmd_allocator::MetadataAllocation),
        }
    }
    fn needs_barrier(&self, delta: &[kernel_query::OccurrenceChange1105]) -> bool {
        delta.iter().any(|edit| match (&edit.before, &edit.after) {
            (Some(a), None) => self.start.placed_handle1106(&a.identity).is_none(),
            (None, Some(b)) => self.start.placed_handle1106(&b.identity).is_some(),
            _ => false,
        })
    }
    fn push(
        &mut self,
        old: &OrderedOccurrenceGraph1105,
        new: &OrderedOccurrenceGraph1105,
        delta: &[kernel_query::OccurrenceChange1105],
        work: &mut OccurrenceWork1105,
    ) -> Result<(), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if self.needs_barrier(delta) {
            return Err(invalid());
        }
        // Exact live removal backing plus the new allocation during grow.
        let deletes = delta
            .iter()
            .filter(|edit| edit.before.is_some() && edit.after.is_none())
            .count();
        let wanted = self
            .removals
            .len()
            .checked_add(deletes)
            .ok_or_else(invalid)?;
        if wanted > self.removals.capacity() {
            let previous = plan_layout1253::<StableRowHandle>(self.removals.capacity())?;
            let next = plan_layout1253::<StableRowHandle>(wanted)?;
            work.reserve_plan_layout1253(next)?;
            self.removals
                .try_reserve_exact(deletes)
                .map_err(|_| kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.release_plan_layout1253(previous);
        }
        for edit in delta {
            let h = match (&edit.before, &edit.after) {
                (Some(a), Some(b)) if a.identity == b.identity => {
                    let h = old.placed_handle1106(&a.identity).ok_or_else(invalid)?;
                    if new.placed_handle1106(&b.identity) != Some(h) {
                        return Err(invalid());
                    }
                    h
                }
                (Some(a), None) => {
                    if new.placed_handle1106(&a.identity).is_some() {
                        return Err(invalid());
                    }
                    let h = old.placed_handle1106(&a.identity).ok_or_else(invalid)?;
                    self.removals.push(h);
                    h
                }
                (None, Some(b)) => {
                    if old.placed_handle1106(&b.identity).is_some() {
                        return Err(invalid());
                    }
                    new.placed_handle1106(&b.identity).ok_or_else(invalid)?
                }
                _ => return Err(invalid()),
            };
            if let Some(prior) = self.pending.get_mut(&h) {
                if prior.after != edit.before {
                    return Err(invalid());
                }
                prior.after = edit.after.clone();
            } else {
                work.insert_plan_map1253(&mut self.pending, h, edit.clone())?;
            }
        }
        self.records += 1;
        Ok(())
    }
    fn finish(
        &mut self,
        target: &Arc<DirectRelationRoot>,
        new: &OrderedOccurrenceGraph1105,
        revision: RevisionId,
        work: &mut OccurrenceWork1105,
        registry: &SemanticRegistry,
    ) -> Result<(Arc<DirectRelationRoot>, Vec<StableRowHandle>, usize), PhysicalExecutionError>
    {
        self.finish_into_touched1693(target, new, revision, work, registry, None)
    }
    fn finish_into_touched1693(
        &mut self,
        target: &Arc<DirectRelationRoot>,
        new: &OrderedOccurrenceGraph1105,
        revision: RevisionId,
        work: &mut OccurrenceWork1105,
        registry: &SemanticRegistry,
        sink: Option<&mut ReplayMap1257<StableRowHandle, ()>>,
    ) -> Result<(Arc<DirectRelationRoot>, Vec<StableRowHandle>, usize), PhysicalExecutionError>
    {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if self.records == 0 {
            return Err(invalid());
        }
        let net_bytes = plan_layout1253::<kernel_query::OccurrenceChange1105>(self.pending.len())?;
        work.reserve_plan_layout1253(net_bytes)?;
        let mut net = Vec::new_in(cfmd_allocator::MetadataAllocation);
        net.try_reserve_exact(self.pending.len())
            .map_err(|_| kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        // Keep physical free-stack order identical to sequential removals.
        for &h in self.removals.iter() {
            let edit = work.remove_plan_map1468(&mut self.pending, &h)?;
            if edit.before.is_none() || edit.after.is_some() {
                return Err(invalid());
            }
            net.push(edit);
        }
        let removal_bytes = plan_layout1253::<StableRowHandle>(self.removals.capacity())?;
        let removals = std::mem::replace(
            &mut self.removals,
            Vec::new_in(cfmd_allocator::MetadataAllocation),
        );
        drop(removals);
        work.release_plan_layout1253(removal_bytes);
        let pending = std::mem::take(&mut self.pending);
        for edit in pending.values() {
            if edit.after.is_none() {
                return Err(invalid());
            }
            if edit.before != edit.after {
                net.push(edit.clone());
            }
        }
        let mapped = pending.estimated_heap_bytes();
        drop(pending);
        work.release_plan_layout1253(mapped);
        let outcome = target.advance_private_graph_to_sink1693(
            revision,
            &self.start,
            new,
            &net,
            Some((work, registry)),
            sink,
        );
        let net_count = net.len();
        drop(net);
        work.release_plan_layout1253(net_bytes);
        let (successor, touched) = outcome?;
        self.records = 0;
        self.start = new.clone();
        Ok((successor, touched, net_count))
    }
}

pub(crate) fn source_derived_type1112(ty: &kernel_schema::TypeExpr) -> bool {
    // The frozen nonrelation authority, typed source-derived payload,
    // canonical codec and exact B1 handles cover finite compound refs too.
    ty.validate().is_ok()
}

fn ordered_query_record_effect1107(
    record: &kernel_durability::DurableRevisionEffectRecord,
    semantic: kernel_types::SemanticRevision,
) -> Result<&kernel_semantics::CarrierCommitEffect, PhysicalExecutionError> {
    let effect = match &record.change {
        kernel_durability::DurableRevisionChange::RelationData {
            semantic_revision,
            carrier_effect: Some(effect),
            ..
        }
        | kernel_durability::DurableRevisionChange::MixedRevision {
            semantic_revision,
            carrier_effect: Some(effect),
            ..
        } if *semantic_revision == semantic => effect,
        _ => {
            return Err(PhysicalExecutionError::Query(
                kernel_query::RelQueryError::UnsupportedOccurrenceOrder1105,
            ));
        }
    };
    if effect.source_revision() != record.source_revision
        || effect.target_revision() != record.target_revision
    {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    Ok(effect)
}
fn ordered_query_record_changes1107(
    record: &kernel_durability::DurableRevisionEffectRecord,
    semantic: kernel_types::SemanticRevision,
    dependencies: &BTreeSet<SemanticId>,
    work: &mut OccurrenceWork1105,
) -> Result<PersistentOrdMap<SemanticId, Vec<ScanOccurrenceChange1105>>, PhysicalExecutionError> {
    ordered_query_effect_changes1107(
        ordered_query_record_effect1107(record, semantic)?,
        dependencies,
        work,
    )
}
fn ordered_query_effect_changes1107(
    effect: &kernel_semantics::CarrierCommitEffect,
    dependencies: &BTreeSet<SemanticId>,
    work: &mut OccurrenceWork1105,
) -> Result<PersistentOrdMap<SemanticId, Vec<ScanOccurrenceChange1105>>, PhysicalExecutionError> {
    let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
    let cursor = effect.source_revision();
    let target = effect.target_revision();
    let mut changes = PersistentOrdMap::<SemanticId, Vec<ScanOccurrenceChange1105>>::default();
    let mut counts = PersistentOrdMap::<SemanticId, usize>::default();
    work.charge(effect.mutations().len())?;
    for mutation in effect.mutations() {
        if let kernel_model::CarrierOwner::Relation(dep) = mutation.owner() {
            if dependencies.contains(&dep) {
                let count = counts
                    .get(&dep)
                    .copied()
                    .unwrap_or(0)
                    .checked_add(1)
                    .ok_or_else(invalid)?;
                work.insert_plan_map1253(&mut counts, dep, count)?;
            }
        }
    }
    for (&dep, &count) in &counts {
        let rows = work.capture_changes1241(count)?;
        work.insert_plan_map1253(&mut changes, dep, rows)?;
    }
    let bytes = counts.estimated_heap_bytes();
    drop(counts);
    work.release_plan_layout1253(bytes);
    work.charge(effect.mutations().len())?;
    for mutation in effect.mutations() {
        let kernel_model::CarrierOwner::Relation(dep) = mutation.owner() else {
            continue;
        };
        if !dependencies.contains(&dep) {
            continue;
        }
        if let Some(h) = mutation.source() {
            let previous = mutation.previous().ok_or_else(invalid)?;
            if h.revision != cursor
                || h.owner != mutation.owner()
                || previous.owner() != h.owner
                || previous.occurrence() != h.occurrence
            {
                return Err(invalid());
            }
        }
        let (handle, before, after) = match mutation {
            CarrierMutation::Delete { source, old } => (
                source.occurrence,
                Some(work.capture_row1241(old.relation_row().ok_or_else(invalid)?)?),
                None,
            ),
            CarrierMutation::Update { source, old, new } => {
                if new.occurrence() != source.occurrence
                    || new.owner() != source.owner
                    || new.source_revision() != target
                {
                    return Err(invalid());
                }
                (
                    source.occurrence,
                    Some(work.capture_row1241(old.relation_row().ok_or_else(invalid)?)?),
                    Some(work.capture_row1241(new.relation_row().ok_or_else(invalid)?)?),
                )
            }
            CarrierMutation::Create { new } => {
                if new.source_revision() != target || new.owner() != mutation.owner() {
                    return Err(invalid());
                }
                (
                    new.occurrence(),
                    None,
                    Some(work.capture_row1241(new.relation_row().ok_or_else(invalid)?)?),
                )
            }
        };
        assert_eq!(
            changes.cow_path_layout1245(&dep, false),
            Some(0),
            "private capture path"
        );
        changes
            .get_mut(&dep)
            .ok_or_else(invalid)?
            .push(ScanOccurrenceChange1105 {
                handle,
                before,
                after,
            });
    }
    Ok(changes)
}

pub(crate) struct MigrationSemanticDelta1089 {
    pub(crate) relation: SemanticId,
    pub(crate) removed: Vec<usize, cfmd_allocator::NativeAllocation>,
    pub(crate) inserted: Vec<Row, cfmd_allocator::NativeAllocation>,
    pub(crate) inserted_handles: Vec<StableRowHandle, cfmd_allocator::NativeAllocation>,
    pub(crate) replacements: Vec<(usize, usize), cfmd_allocator::NativeAllocation>,
    pub(crate) touched: Vec<StableRowHandle, cfmd_allocator::NativeAllocation>,
    may_reorder1193: bool,
}

/// Exact transition between two private targets of one verified migration.
/// The semantic edits are exhaustive for those roots, including the absence
/// of visible edits when only a hidden occurrence frontier has advanced.
pub(crate) struct CertifiedMigrationTargetTransition1193 {
    prior: Arc<DirectRelationSetRoot>,
    target: Arc<DirectRelationSetRoot>,
    edits: Vec<MigrationSemanticDelta1089, cfmd_allocator::NativeAllocation>,
}
impl CertifiedMigrationTargetTransition1193 {
    pub(crate) fn binds(
        &self,
        prior: &DirectRelationSetRoot,
        target: &DirectRelationSetRoot,
    ) -> bool {
        std::ptr::eq(self.prior.as_ref(), prior) && std::ptr::eq(self.target.as_ref(), target)
    }
    pub(crate) fn edits(&self) -> &[MigrationSemanticDelta1089] {
        &self.edits
    }
    pub(crate) fn relation_changes(
        &self,
        relation: SemanticId,
        old: &DirectRelationRoot,
        new: &DirectRelationRoot,
    ) -> Option<(&[StableRowHandle], bool)> {
        let prior = self.prior.relation(relation)?;
        let target = self.target.relation(relation)?;
        if !old.shares_passthrough_content1118(prior) || !std::ptr::eq(target.as_ref(), new) {
            return None;
        }
        Some(
            self.edits
                .iter()
                .find(|edit| edit.relation == relation)
                .map_or((&[][..], false), |edit| {
                    (edit.touched.as_slice(), edit.may_reorder1193)
                }),
        )
    }
}

impl CertifiedMigrationReuse1086 {
    pub(crate) fn source_revision1087(&self) -> RevisionId {
        self.source.revision()
    }

    pub(crate) fn ordered_query_lease_replay1107(
        &self,
    ) -> Result<OrderedQueryLeaseReplay1107, PhysicalExecutionError> {
        let mut graphs = PersistentOrdMap::default();
        let mut dependencies = BTreeSet::new();
        for def in self.transport.target().schema.relations() {
            let Some(kernel_transport::MigrationRelationSlice::Query {
                source_relations, ..
            }) = self.transport.relation_slice(def.id)
            else {
                continue;
            };
            if self.transport.bag_occurrence_query1104(def.id).is_some() {
                continue;
            }
            let graph = self
                .query_graphs1105
                .get(&def.id)
                .ok_or(PhysicalExecutionError::Query(
                    kernel_query::RelQueryError::UnsupportedOccurrenceOrder1105,
                ))?;
            let leaf = self
                .target
                .relation(def.id)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let placement = OrderedPhysicalPlacement1114::initial(leaf, graph)?;
            dependencies.extend(source_relations.iter().copied());
            graphs.insert(
                def.id,
                (Arc::new(source_relations), graph.clone(), placement),
            );
        }
        Ok(OrderedQueryLeaseReplay1107 {
            anchor: self.source.revision(),
            graph: Arc::new(OrderedQueryLeaseGraph1112 {
                cursor: self.source.revision(),
                semantic: self.source.semantic_context().revision(),
                dependencies: Arc::new(dependencies),
                graphs,
            }),
            steps: ReplayMap1257::default(),
            work_used: 0,
            covered_pending1249: 0,
            physical_debt1114: None,
        })
    }

    /// Public online retries without a lease may reuse arbitrary Query outputs
    /// only when every nonlinear Query's complete dependency set is unchanged.
    /// This is an optimistic certificate, not a bounded-progress class.
    pub(crate) fn has_nonlinear_query1104(&self) -> bool {
        self.transport.target().schema.relations().any(|def| {
            matches!(
                self.transport.relation_slice(def.id),
                Some(kernel_transport::MigrationRelationSlice::Query { .. })
            ) && self.transport.bag_occurrence_query1104(def.id).is_none()
        })
    }

    pub(crate) fn supports_nonlinear_retry1105(&self, source: &DirectRelationSetRoot) -> bool {
        if self.source.semantic_context() != source.semantic_context()
            || !self.has_nonlinear_query1104()
        {
            return false;
        }
        self.transport.target().schema.relations().all(|def| {
            let Some(kernel_transport::MigrationRelationSlice::Query {
                source_relations, ..
            }) = self.transport.relation_slice(def.id)
            else {
                return true;
            };
            self.transport.bag_occurrence_query1104(def.id).is_some()
                || self.query_graphs1105.contains_key(&def.id)
                || source_relations.iter().all(|&dep| {
                    self.source
                        .relation(dep)
                        .zip(source.relation(dep))
                        .is_some_and(|(old, new)| {
                            Arc::ptr_eq(old, new)
                                || new.certifies_unchanged_epoch_lift_from(
                                    old,
                                    new.revision(),
                                    source.semantic_context(),
                                )
                        })
                })
        })
    }

    /// Net positional reference-index edit from the same admitted Physical/B1
    /// prefix. RowLocal and Passthrough preserve numerical handles and append
    /// fresh births. Total Bag Query projections carry the same occurrence-order certificate.
    pub(crate) fn semantic_delta_from_prior1089(
        &self,
        prior: &Self,
        suffix: &[Arc<kernel_durability::DurableRevisionEffectRecord>],
    ) -> Result<Option<CertifiedMigrationTargetTransition1193>, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if self.transport.as_ref() != prior.transport.as_ref()
            || self.source.semantic_context() != prior.source.semantic_context()
            || prior.source.revision() >= self.source.revision()
            || prior.target.semantic_context() != self.transport.target()
            || self.target.semantic_context() != self.transport.target()
            || prior.target.revision() >= self.target.revision()
        {
            return Ok(None);
        }
        let mut cursor = prior.source.revision();
        let mut touched =
            Vec::<(SemanticId, StableRowHandle), _>::new_in(cfmd_allocator::NativeAllocation);
        for record in suffix {
            if record.source_revision != cursor
                || record.target_revision <= cursor
                || record.validate_identity().is_err()
            {
                return Err(invalid());
            }
            let effect = match &record.change {
                kernel_durability::DurableRevisionChange::RelationData {
                    semantic_revision,
                    carrier_effect: Some(effect),
                    ..
                }
                | kernel_durability::DurableRevisionChange::MixedRevision {
                    semantic_revision,
                    carrier_effect: Some(effect),
                    ..
                } if *semantic_revision == self.source.semantic_context().revision() => effect,
                _ => return Ok(None),
            };
            if effect.source_revision() != cursor
                || effect.target_revision() != record.target_revision
            {
                return Err(invalid());
            }
            for mutation in effect.mutations() {
                let kernel_model::CarrierOwner::Relation(relation) = mutation.owner() else {
                    continue;
                };
                if let Some(source) = mutation.source() {
                    if source.revision != cursor || source.owner != mutation.owner() {
                        return Err(invalid());
                    }
                    touched.push((relation, source.occurrence));
                }
                match mutation {
                    CarrierMutation::Create { new } | CarrierMutation::Update { new, .. } => {
                        if new.source_revision() != record.target_revision
                            || new.owner() != mutation.owner()
                        {
                            return Err(invalid());
                        }
                        if let Some(source) = mutation.source() {
                            if source.occurrence != new.occurrence() {
                                return Err(invalid());
                            }
                        }
                        touched.push((relation, new.occurrence()));
                    }
                    CarrierMutation::Delete { .. } => {}
                }
            }
            cursor = record.target_revision;
        }
        if cursor != self.source.revision() {
            return Err(invalid());
        }
        touched.sort_unstable();
        touched.dedup();
        let mut changes = Vec::new_in(cfmd_allocator::NativeAllocation);
        for def in self.transport.target().schema.relations() {
            let relation = def.id;
            let partial = self
                .transport
                .bag_occurrence_query1104(relation)
                .is_some_and(|plan| !plan.is_total());
            let original = match self
                .transport
                .relation_slice(relation)
                .ok_or_else(invalid)?
            {
                kernel_transport::MigrationRelationSlice::Passthrough { relation } => relation,
                kernel_transport::MigrationRelationSlice::RowLocal {
                    source_relation, ..
                } => source_relation,
                kernel_transport::MigrationRelationSlice::Query {
                    source_relations, ..
                } => match self.transport.bag_occurrence_query1104(relation) {
                    Some(plan) => plan.source_relation(),
                    None => {
                        // Arbitrary unchanged Query output needs no semantic
                        // transition. Require both the exact causal footprint
                        // and the retained target-content certificate.
                        let before = prior.target.relation(relation).ok_or_else(invalid)?;
                        let after = self.target.relation(relation).ok_or_else(invalid)?;
                        if let Some(run) = self.query_touched1105.get(&relation) {
                            let handles =
                                run.as_deref().map_or(&[][..], |run| run.handles.as_slice());
                            let mut removed = Vec::new_in(cfmd_allocator::NativeAllocation);
                            let mut inserted = Vec::new_in(cfmd_allocator::NativeAllocation);
                            let mut inserted_handles =
                                Vec::new_in(cfmd_allocator::NativeAllocation);
                            let mut replacements = Vec::new_in(cfmd_allocator::NativeAllocation);
                            let mut live_touched = Vec::new_in(cfmd_allocator::NativeAllocation);
                            let mut births = Vec::new_in(cfmd_allocator::NativeAllocation);
                            for &handle in handles {
                                let old = before.occurrence().logical_position_of_handle(handle);
                                let new = after.occurrence().logical_position_of_handle(handle);
                                if old.is_some() || new.is_some() {
                                    live_touched.push(handle);
                                }
                                match (old, new) {
                                    (Some(rank), Some(_)) => {
                                        removed.push(rank);
                                        replacements.push((rank, inserted.len()));
                                        inserted.push(after.row(handle).ok_or_else(invalid)?);
                                        inserted_handles.push(handle);
                                    }
                                    (Some(rank), None) => removed.push(rank),
                                    (None, Some(rank)) => births.push((rank, handle)),
                                    (None, None) => {}
                                }
                            }
                            removed.sort_unstable();
                            births.sort_unstable_by_key(|(rank, _)| *rank);
                            if before
                                .occurrence()
                                .occurrence_count()
                                .checked_sub(removed.len() - replacements.len())
                                .and_then(|n| n.checked_add(births.len()))
                                != Some(after.occurrence().occurrence_count())
                            {
                                return Err(invalid());
                            }
                            for (_, h) in births {
                                inserted.push(after.row(h).ok_or_else(invalid)?);
                                inserted_handles.push(h);
                            }
                            // B1/Physical owns the potentially nonmonotone order;
                            // semantic reverse postings receive the exact handles.
                            if !removed.is_empty() || !inserted.is_empty() {
                                changes.push(MigrationSemanticDelta1089 {
                                    relation,
                                    removed,
                                    inserted,
                                    inserted_handles,
                                    replacements,
                                    touched: live_touched,
                                    may_reorder1193: true,
                                });
                            }
                        } else if touched
                            .iter()
                            .any(|(source, _)| source_relations.contains(source))
                            || (!Arc::ptr_eq(before, after)
                                && !after.certifies_unchanged_epoch_lift_from(
                                    before,
                                    after.revision(),
                                    self.transport.target(),
                                ))
                        {
                            return Ok(None);
                        }
                        continue;
                    }
                },
            };
            let before = prior.target.relation(relation).ok_or_else(invalid)?;
            let after = self.target.relation(relation).ok_or_else(invalid)?;
            let mut removed = Vec::new_in(cfmd_allocator::NativeAllocation);
            let mut inserted = Vec::new_in(cfmd_allocator::NativeAllocation);
            let mut inserted_handles = Vec::new_in(cfmd_allocator::NativeAllocation);
            let mut replacements = Vec::new_in(cfmd_allocator::NativeAllocation);
            let mut appended = Vec::new_in(cfmd_allocator::NativeAllocation);
            let mut live_touched = Vec::new_in(cfmd_allocator::NativeAllocation);
            let start = touched.partition_point(|(relation, _)| *relation < original);
            let end = touched.partition_point(|(relation, _)| *relation <= original);
            {
                for &(_, handle) in &touched[start..end] {
                    let old = before.occurrence().logical_position_of_handle(handle);
                    let new = after.occurrence().logical_position_of_handle(handle);
                    if old.is_some() || new.is_some() {
                        live_touched.push(handle);
                    }
                    match (old, new) {
                        (Some(position), Some(_)) => {
                            removed.push(position);
                            replacements.push((position, inserted.len()));
                            inserted.push(after.row(handle).ok_or_else(invalid)?);
                            inserted_handles.push(handle);
                        }
                        (Some(position), None) => removed.push(position),
                        (None, Some(position)) => appended.push((position, handle)),
                        (None, None) => {}
                    }
                }
            }
            removed.sort_unstable();
            appended.sort_unstable_by_key(|(position, _)| *position);
            let survivors = before
                .occurrence()
                .occurrence_count()
                .checked_sub(removed.len() - replacements.len())
                .ok_or_else(invalid)?;
            if survivors.checked_add(appended.len()) != Some(after.occurrence().occurrence_count())
            {
                return Err(invalid());
            }
            for (index, (position, handle)) in appended.into_iter().enumerate() {
                // Partial Bag projections may restore a handle at its original rank.
                if !partial && survivors.checked_add(index) != Some(position) {
                    return Err(invalid());
                }
                inserted.push(after.row(handle).ok_or_else(invalid)?);
                inserted_handles.push(handle);
            }
            if !removed.is_empty() || !inserted.is_empty() {
                changes.push(MigrationSemanticDelta1089 {
                    relation,
                    removed,
                    inserted,
                    inserted_handles,
                    replacements,
                    touched: live_touched,
                    may_reorder1193: false,
                });
            }
        }
        Ok(Some(CertifiedMigrationTargetTransition1193 {
            prior: Arc::clone(&prior.target),
            target: Arc::clone(&self.target),
            edits: changes,
        }))
    }

    /// The source and target have already been admitted by the same private
    /// migration certificate. Archive raw source rows once; advance only the
    /// affected stable slot pages on a causal retry. Cold recovery reissues
    /// the full source/target witness independently.
    pub(crate) fn issue_row_local_preimages1095(
        &self,
        prior: Option<(&Self, &[kernel_durability::DurableRowLocalPreimage718])>,
        suffix: Option<&[Arc<kernel_durability::DurableRevisionEffectRecord>]>,
    ) -> Result<Vec<kernel_durability::DurableRowLocalPreimage718>, PhysicalExecutionError> {
        let _phase = cfmd_allocator::AllocationPhase::start("migration1095_preimage_owner");
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if self.source.semantic_context() != self.transport.source()
            || self.target.semantic_context() != self.transport.target()
        {
            return Err(invalid());
        }
        let mut proofs = Vec::new();
        let prior = match (prior, suffix) {
            (Some((prior, proofs)), Some(records))
                if prior.transport.as_ref() == self.transport.as_ref()
                    && prior.source.semantic_context() == self.source.semantic_context()
                    && prior.source.revision() < self.source.revision() =>
            {
                let mut cursor = prior.source.revision();
                for record in records {
                    if record.source_revision != cursor
                        || record.target_revision <= cursor
                        || record.validate_identity().is_err()
                    {
                        return Err(invalid());
                    }
                    let effect = match &record.change {
                        kernel_durability::DurableRevisionChange::RelationData {
                            semantic_revision,
                            carrier_effect: Some(effect),
                            ..
                        }
                        | kernel_durability::DurableRevisionChange::MixedRevision {
                            semantic_revision,
                            carrier_effect: Some(effect),
                            ..
                        } if *semantic_revision == self.source.semantic_context().revision() => {
                            effect
                        }
                        _ => return Err(invalid()),
                    };
                    if effect.source_revision() != cursor
                        || effect.target_revision() != record.target_revision
                    {
                        return Err(invalid());
                    }
                    cursor = record.target_revision;
                }
                if cursor != self.source.revision() {
                    return Err(invalid());
                }
                Some((prior, proofs, records))
            }
            _ => None,
        };
        for def in self.transport.target().schema.relations() {
            let kernel_transport::MigrationRelationSlice::RowLocal {
                source_relation,
                target_relation,
            } = self.transport.relation_slice(def.id).ok_or_else(invalid)?
            else {
                continue;
            };
            let source = self.source.relation(source_relation).ok_or_else(invalid)?;
            let target = self.target.relation(target_relation).ok_or_else(invalid)?;
            let count = source.occurrence().occurrence_count();
            let frontier = source.occurrence().next_occurrence_slot();
            if count != target.occurrence().occurrence_count()
                || frontier != target.occurrence().next_occurrence_slot()
            {
                return Err(invalid());
            }
            let old_occurrences = if let Some((previous, archived, records)) = prior {
                let old = previous
                    .source
                    .relation(source_relation)
                    .ok_or_else(invalid)?;
                let proof = archived
                    .iter()
                    .find(|p| p.target_relation == target_relation)
                    .ok_or_else(invalid)?;
                if proof.source_revision != previous.source.revision()
                    || proof.target_revision != previous.target.revision()
                    || proof.source_relation != source_relation
                    || proof.old_occurrences.len() != old.occurrence().occurrence_count()
                    || proof.source_next_occurrence_slot719
                        != Some(
                            u64::try_from(old.occurrence().next_occurrence_slot())
                                .map_err(|_| invalid())?,
                        )
                {
                    return Err(invalid());
                }
                let mut next = proof.old_occurrences.clone();
                for record in records {
                    let effect = match &record.change {
                        kernel_durability::DurableRevisionChange::RelationData {
                            carrier_effect: Some(effect),
                            ..
                        }
                        | kernel_durability::DurableRevisionChange::MixedRevision {
                            carrier_effect: Some(effect),
                            ..
                        } => effect,
                        _ => unreachable!("validated causal suffix"),
                    };
                    for mutation in effect.mutations() {
                        if mutation.owner() != kernel_model::CarrierOwner::Relation(source_relation)
                        {
                            continue;
                        }
                        if let Some(h) = mutation.source() {
                            let old = mutation.previous().ok_or_else(invalid)?;
                            if h.revision != record.source_revision
                                || h.owner != old.owner()
                                || h.occurrence != old.occurrence()
                                || next.get(h.occurrence) != old.relation_row()
                            {
                                return Err(invalid());
                            }
                        }
                        match mutation {
                            CarrierMutation::Delete { source, .. } => next
                                .set_slot(source.occurrence.slot, None)
                                .map_err(|_| invalid())?,
                            CarrierMutation::Update { source, new, .. } => {
                                if new.occurrence() != source.occurrence
                                    || new.owner() != source.owner
                                    || new.source_revision() != record.target_revision
                                {
                                    return Err(invalid());
                                }
                                next.set_slot(
                                    source.occurrence.slot,
                                    Some((
                                        source.occurrence,
                                        new.relation_row().ok_or_else(invalid)?.clone(),
                                    )),
                                )
                                .map_err(|_| invalid())?;
                            }
                            CarrierMutation::Create { new } => {
                                let handle = new.occurrence();
                                if new.source_revision() != record.target_revision
                                    || next.contains_slot(handle.slot)
                                {
                                    return Err(invalid());
                                }
                                next.set_slot(
                                    handle.slot,
                                    Some((handle, new.relation_row().ok_or_else(invalid)?.clone())),
                                )
                                .map_err(|_| invalid())?;
                            }
                        }
                    }
                }
                if next.len() != count {
                    return Err(invalid());
                }
                next
            } else {
                kernel_durability::RowLocalPreimages1095::try_from_ordered(
                    source
                        .occurrence()
                        .iter_occurrence_handles_by_identity1109()
                        .map(|handle| {
                            source
                                .row(handle)
                                .map(|row| (handle, row))
                                .ok_or("missing admitted source row")
                        }),
                )
                .map_err(|_| invalid())?
            };
            proofs.push(kernel_durability::DurableRowLocalPreimage718 {
                source_revision: self.source.revision(),
                target_revision: self.target.revision(),
                source_relation,
                target_relation,
                source_next_occurrence_slot719: Some(
                    u64::try_from(frontier).map_err(|_| invalid())?,
                ),
                old_occurrences,
            });
        }
        proofs.sort_by_key(|p| p.target_relation);
        Ok(proofs)
    }

    /// Advance the admitted target Physical/B1 owner using the exact source causal prefix.
    /// Numeric handles and frontier survive RowLocal; semantic identity is epoch-scoped.
    /// Transfer exact occurrence changes into independent identity and order owners.
    fn catch_up_ordered_query1105(
        &self,
        source: &DirectRelationSetRoot,
        relation: SemanticId,
        suffix: &VerifiedMigrationSuffix1460<'_>,
        registry: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<
        (
            Arc<DirectRelationRoot>,
            OrderedOccurrenceGraph1105,
            NativeTouchedCertificate1687,
        ),
        PhysicalExecutionError,
    > {
        let _phase = cfmd_allocator::AllocationPhase::start("migration1105_ordered_query");
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let unsupported = || {
            PhysicalExecutionError::Query(
                kernel_query::RelQueryError::UnsupportedOccurrenceOrder1105,
            )
        };
        let mut graph = self
            .query_graphs1105
            .get(&relation)
            .ok_or_else(unsupported)?
            .clone();
        let mut target = Arc::clone(self.target.relation(relation).ok_or_else(invalid)?);
        let dependencies = self
            .transport
            .query_dependencies1462(relation)
            .ok_or_else(invalid)?;
        let mut cursor = self.source.revision();
        let mut touched = ReplayMap1257::<StableRowHandle, ()>::default();
        let records = suffix.records;
        let mut certified = suffix.replay_steps();
        let mut window = PrivatePlacementWindow1112::new(&graph);
        let mut placements = 0usize;
        let mut input_edits = 0usize;
        let mut output_edits = 0usize;
        let mut flush = |target: &mut Arc<DirectRelationRoot>,
                         window: &mut PrivatePlacementWindow1112,
                         graph: &OrderedOccurrenceGraph1105,
                         cursor: RevisionId,
                         work: &mut OccurrenceWork1105|
         -> Result<(), PhysicalExecutionError> {
            let revision = cursor
                .raw()
                .checked_add(1)
                .map(RevisionId::new)
                .ok_or_else(invalid)?;
            let (successor, local, count) = window.finish_into_touched1693(
                target,
                graph,
                revision,
                work,
                registry,
                Some(&mut touched),
            )?;
            debug_assert!(local.is_empty());
            *target = successor;
            placements += 1;
            output_edits += count;
            Ok(())
        };
        for record in records {
            let owned_delta;
            let (next_graph, delta) = if let Some(steps) = certified.as_mut() {
                let (_, step) = steps.next().ok_or_else(invalid)?;
                if let Some((delta, _)) = step.preview.edits.get(&relation) {
                    let (_, next, _) = step
                        .preview
                        .successor
                        .graphs
                        .get(&relation)
                        .ok_or_else(invalid)?;
                    (next.clone(), delta.as_slice())
                } else {
                    (graph.clone(), &[][..])
                }
            } else {
                let (next, delta) =
                    work.with_capture_scope1241(|work| -> Result<_, PhysicalExecutionError> {
                        let changes = ordered_query_record_changes1107(
                            record,
                            source.semantic_context().revision(),
                            dependencies,
                            work,
                        )?;
                        let result = graph.advance(&changes, registry, work);
                        let bytes = changes.estimated_heap_bytes();
                        drop(changes);
                        work.release_plan_layout1253(bytes);
                        Ok(result?)
                    })?;
                owned_delta = delta;
                (next, owned_delta.as_slice())
            };
            input_edits += delta.len();
            if window.needs_barrier(delta) {
                flush(&mut target, &mut window, &graph, cursor, work)?;
            }
            window.push(&graph, &next_graph, delta, work)?;
            graph = next_graph;
            cursor = record.target_revision;
        }
        if cursor != source.revision() {
            return Err(invalid());
        }
        if window.records != 0 {
            flush(&mut target, &mut window, &graph, cursor, work)?;
        }
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
            eprintln!(
                "CONT1112_RESIDUAL records={} placements={} input_edits={} output_edits={}",
                records.len(),
                placements,
                input_edits,
                output_edits
            );
        }
        let touched = NativeTouchedRun1687::issue(touched, work)?;
        Ok((target, graph, touched))
    }

    fn catch_up_occurrences1104(
        &self,
        source: &DirectRelationSetRoot,
        source_relation: SemanticId,
        relation: SemanticId,
        transport: &kernel_transport::SchemaMigrationTransport,
        suffix: &VerifiedMigrationSuffix1460<'_>,
        registry: &SemanticRegistry,
    ) -> Result<Arc<DirectRelationRoot>, PhysicalExecutionError> {
        let _phase = cfmd_allocator::AllocationPhase::start("migration1088_b1_catchup");
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        let old = self.source.relation(source_relation).ok_or_else(invalid)?;
        let mut target = Arc::clone(self.target.relation(relation).ok_or_else(invalid)?);
        let latest = source.relation(source_relation).ok_or_else(invalid)?;
        let query = transport.bag_occurrence_query1104(relation);
        let partial = query.as_ref().is_some_and(|plan| !plan.is_total());
        if (!partial && old.occurrence.occurrence_count() != target.occurrence.occurrence_count())
            || old.occurrence.next_occurrence_slot() != target.occurrence.next_occurrence_slot()
        {
            return Err(invalid());
        }
        let mut frontier = old.occurrence.next_occurrence_slot();
        let mut cursor = self.source.revision();
        if query
            .as_ref()
            .is_some_and(|plan| plan.source_relation() != source_relation)
        {
            return Err(invalid());
        }
        let row_local = if query.is_none() {
            let plan = transport
                .verified_row_local_slice1380(relation)
                .map_err(PhysicalExecutionError::MigrationTransport)?;
            if plan.source_relation() != source_relation {
                return Err(invalid());
            }
            Some(plan)
        } else {
            None
        };
        let project = |carrier: &kernel_model::Carrier| {
            let row = carrier.relation_row().ok_or_else(invalid)?;
            match &query {
                Some(plan) => plan
                    .project(row, transport.source(), registry)
                    .map_err(PhysicalExecutionError::Query),
                None => row_local
                    .as_ref()
                    .expect("verified RowLocal cut")
                    .transform(row)
                    .map(Some)
                    .map_err(PhysicalExecutionError::MigrationTransport),
            }
        };
        for record in suffix.records {
            let effect = match &record.change {
                kernel_durability::DurableRevisionChange::RelationData {
                    semantic_revision,
                    carrier_effect: Some(effect),
                    ..
                }
                | kernel_durability::DurableRevisionChange::MixedRevision {
                    semantic_revision,
                    carrier_effect: Some(effect),
                    ..
                } if *semantic_revision == source.semantic_context().revision() => effect,
                _ => return Err(invalid()),
            };
            if effect.source_revision() != cursor
                || effect.target_revision() != record.target_revision
            {
                return Err(invalid());
            }
            let mut removed = Vec::new();
            let mut created = Vec::new();
            let mut births = Vec::new_in(cfmd_allocator::NativeAllocation);
            let mut updated = Vec::new();
            for mutation in effect.mutations() {
                if mutation.owner() != kernel_model::CarrierOwner::Relation(source_relation) {
                    continue;
                }
                if let Some(h) = mutation.source() {
                    let previous = mutation.previous().ok_or_else(invalid)?;
                    if h.revision != cursor
                        || h.occurrence != previous.occurrence()
                        || h.owner != previous.owner()
                    {
                        return Err(invalid());
                    }
                }
                match mutation {
                    CarrierMutation::Delete { source, old } => {
                        if let Some(row) = project(old)? {
                            removed.push((source.occurrence, row));
                        } else if target
                            .occurrence
                            .contains_occurrence_handle1056(source.occurrence)
                        {
                            return Err(invalid());
                        }
                    }
                    CarrierMutation::Update { source, old, new } => {
                        if new.occurrence() != source.occurrence
                            || new.owner() != source.owner
                            || new.source_revision() != record.target_revision
                        {
                            return Err(invalid());
                        }
                        let h = source.occurrence;
                        match (project(old)?, project(new)?) {
                            (Some(old), Some(new)) => updated.push((h, old, new)),
                            (Some(old), None) => removed.push((h, old)),
                            (None, Some(new)) => {
                                births.push(h);
                                created.push(new);
                            }
                            (None, None) => {
                                if target.occurrence.contains_occurrence_handle1056(h) {
                                    return Err(invalid());
                                }
                            }
                        }
                    }
                    CarrierMutation::Create { new } => {
                        if new.source_revision() != record.target_revision
                            || new.occurrence().slot != frontier
                            || new.occurrence().generation != 0
                        {
                            return Err(invalid());
                        }
                        frontier = frontier.checked_add(1).ok_or_else(invalid)?;
                        if let Some(row) = project(new)? {
                            births.push(new.occurrence());
                            created.push(row);
                        }
                    }
                }
            }
            let next = record
                .target_revision
                .raw()
                .checked_add(1)
                .map(RevisionId::new)
                .ok_or_else(invalid)?;
            target = if partial {
                let mut pairs = births.into_iter().zip(created).collect::<Vec<_>>();
                pairs.sort_unstable_by_key(|(h, _)| *h);
                let (births, created): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
                target.prepare_private_query_mixed1104(
                    next,
                    &removed,
                    &updated,
                    &created,
                    &births,
                    frontier,
                    old.occurrence(),
                )?
            } else if removed.is_empty() && updated.is_empty() && created.is_empty() {
                target
                    .prepare_unchanged_revision(next, transport.target())?
                    .successor
            } else {
                let candidate = target.prepare_exact_mixed652(
                    next,
                    &removed,
                    &updated,
                    &created,
                    target.occurrence(),
                    registry,
                )?;
                if candidate.inserted_handles.as_slice() != births.as_slice() {
                    return Err(invalid());
                }
                candidate.successor
            };
            cursor = record.target_revision;
        }
        if cursor != source.revision()
            || (!partial
                && target.occurrence.occurrence_count() != latest.occurrence.occurrence_count())
            || frontier != latest.occurrence.next_occurrence_slot()
            || target.occurrence.next_occurrence_slot() != frontier
        {
            return Err(invalid());
        }
        Ok(target)
    }
}

/// One complete immutable relation root. Physical and semantic occurrence IDs
/// have separate namespaces; codec selection is private to the physical chunks.
#[derive(Debug)]
pub struct DirectRelationRoot {
    relation: SemanticId,
    layout: LayoutBinding,
    // Native layout recipe is immutable metadata, not a retained native row store.
    durable_layout_kind: kernel_durability::DurableRelationLayoutKind,
    physical: ChunkAuthority62,
    occurrence: RelationBaseWitness,
    locations: NativePhysicalLocations1655,
}

/// A borrowed Γ/physical source admitted by exactly one immutable relation-set
/// root. Its epoch and semantic contract come from the parent root, not from a
/// caller-selected standalone leaf or from ambient Rust equality.
///
/// The issuer decides whether an unchanged leaf's older birth stamp belongs
/// to this exact immutable root. A raw leaf never grants epoch authority.
/// This does not change the mathematical Revision=(S,Γ,M) semantics.
#[derive(Clone, Copy)]
pub(crate) struct RootPinnedRelationEpoch<'a> {
    revision: RevisionId,
    context: &'a SemanticContext,
    relation: SemanticId,
    leaf: &'a Arc<DirectRelationRoot>,
}

/// Read-only certificate for one audited, immutable source leaf. Only the
/// root-pinned epoch may issue it; later visits cannot substitute a leaf.
#[derive(Debug)]
pub(crate) struct HistoricalAdmittedLeaf1055 {
    leaf: Arc<DirectRelationRoot>,
}

impl HistoricalAdmittedLeaf1055 {
    pub(crate) fn leaf(&self) -> &DirectRelationRoot {
        &self.leaf
    }

    pub(crate) fn visit_handle(
        &self,
        handle: StableRowHandle,
        scratch: &mut Vec<kernel_model::Value, cfmd_allocator::NativeAllocation>,
        visit: impl FnOnce(&[kernel_model::Value]) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        let id = self.leaf.physical_id(handle).ok_or(
            PhysicalExecutionError::LogicalPhysicalStateMismatch(self.leaf.relation),
        )?;
        self.leaf.physical.visit_row_at1053(id, scratch, visit)
    }

    pub(crate) fn visit(
        &self,
        visit: impl FnMut(
            StableRowHandle,
            &[kernel_model::Value],
        ) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        self.leaf.visit_historical_occurrences1055::<false>(visit)
    }
}

impl<'a> RootPinnedRelationEpoch<'a> {
    fn admit(
        root: &'a DirectRelationSetRoot,
        relation: SemanticId,
    ) -> Result<Self, PhysicalExecutionError> {
        let leaf = root.relations.get(&relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        if leaf.relation != relation
            || leaf.occurrence.relation() != relation
            || !root.admits_leaf_epoch329(leaf.revision())
            || leaf.occurrence.semantic_context() != root.context.as_ref()
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        Ok(Self {
            revision: root.revision,
            context: root.context.as_ref(),
            relation,
            leaf,
        })
    }

    pub(crate) fn source(self) -> &'a Arc<DirectRelationRoot> {
        self.leaf
    }

    pub(crate) fn occurrence(self) -> &'a RelationBaseWitness {
        &self.leaf.occurrence
    }

    /// The root, rather than the leaf's creation stamp, issues the B1 source.
    /// The exact Γ-content and source witness Arc remain unchanged.
    pub(crate) fn admitted_b1_source330(
        self,
    ) -> Result<RelationBaseWitness, PhysicalExecutionError> {
        Ok(self
            .occurrence()
            .admitted_source_epoch(self.revision, self.context)?)
    }

    pub(crate) fn certify_historical_leaf1055(
        self,
    ) -> Result<HistoricalAdmittedLeaf1055, PhysicalExecutionError> {
        let admitted = self.admitted_b1_source330()?;
        if admitted.relation() != self.relation {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        // Cold construction and exact immutable transitions establish the
        // leaf invariant. The root pin, not a cache, admits it at HEAD.
        if cfg!(test) || std::env::var_os("CFMD_HISTORY1055_AUDIT").is_some() {
            self.leaf.audit_source_leaf1056()?;
        }
        Ok(HistoricalAdmittedLeaf1055 {
            leaf: Arc::clone(self.leaf),
        })
    }

    pub(crate) fn certify_receipt(
        self,
        target: RevisionId,
        delta: &RelationDelta,
        receipt: &RelationBaseDeltaAdvance,
    ) -> Result<(), PhysicalExecutionError> {
        if target <= self.revision
            || self.leaf.occurrence.semantic_context() != self.context
            || self.leaf.occurrence.relation() != self.relation
            || !receipt.certifies_transition(&self.admitted_b1_source330()?, target, delta)
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        Ok(())
    }

    /// The sole P08 issuer for a relation bound to a pinned catalog source.
    /// The source epoch and Γ context are admitted before B1 computes a
    /// source-relative receipt, rather than inferred from a raw leaf by the
    /// runtime. A sparse future catalog can keep the same issuance boundary.
    pub(crate) fn derive_receipt320(
        self,
        target: RevisionId,
        delta: &RelationDelta,
        registry: &SemanticRegistry,
    ) -> Result<RelationBaseDeltaAdvance, PhysicalExecutionError> {
        if target <= self.revision
            || self.leaf.occurrence.semantic_context() != self.context
            || self.leaf.occurrence.relation() != self.relation
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let receipt = self
            .admitted_b1_source330()?
            .advance_with_source_positions(target, delta, registry)?;
        self.certify_receipt(target, delta, &receipt)?;
        Ok(receipt)
    }

    fn prepare_from_receipt(
        self,
        target: RevisionId,
        delta: &RelationDelta,
        receipt: &RelationBaseDeltaAdvance,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        self.certify_receipt(target, delta, receipt)?;
        self.leaf
            .prepare_from_root_certified_receipt330(delta, receipt)
    }

    fn prepare_unchanged_revision(
        self,
        target: RevisionId,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        if target <= self.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        self.leaf.prepare_unchanged_revision(target, self.context)
    }

    fn prepare(
        self,
        target: RevisionId,
        delta: &RelationDelta,
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        if target <= self.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let receipt = self.derive_receipt320(target, delta, registry)?;
        self.leaf
            .prepare_from_root_certified_receipt330(delta, &receipt)
    }
}

// Borrow the actual occurrence order and resolve generational physical IDs.
// SAMF construction must not materialize a second vector of row payloads.
impl crate::OrderedPhysicalIdSource for DirectRelationRoot {
    fn ordered_physical_ids(
        &self,
    ) -> Box<dyn Iterator<Item = Result<PhysicalRowId, PhysicalExecutionError>> + '_> {
        Box::new(
            self.occurrence
                .occurrence_handles_in_logical_order()
                .into_iter()
                .map(|handle| {
                    self.physical_id(handle).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
                    )
                }),
        )
    }
}

// CONT121: physical-only checkpoint plus stable B1 occurrence bindings.
// Reconstructs exact snapshot semantics from the same direct chunks, without
// creating any retained InstalledRelation or a second physical owner.
// This is an in-memory structured checkpoint; a durable *byte codec* and the
// full Database WAL/history publication boundary are still separate gates.
#[derive(Debug, Clone)]
pub(crate) struct DirectRelationCheckpoint121 {
    revision: RevisionId,
    relation: SemanticId,
    layout: LayoutBinding,
    durable_layout_kind: kernel_durability::DurableRelationLayoutKind,
    result_type: RelType,
    semantic_next_occurrence_slot: usize,
    physical: ChunkAuthority62,
    bindings: NativePhysicalLocations1655,
}

impl DirectRelationRoot {
    pub fn physical_page_root_digest121(&self) -> [u8; 32] {
        self.physical.page_root_digest121()
    }

    #[cfg(test)]
    pub(crate) fn verify_physical_directory_rebuild121(
        &self,
    ) -> Result<bool, PhysicalExecutionError> {
        self.physical.verify_full_page_directory121()
    }

    #[cfg(test)]
    pub(crate) fn prove_physical_page121(
        &self,
        kind: u8,
        index: u64,
    ) -> crate::physical_page_directory121::PhysicalPageProof121 {
        self.physical.page_proof121(kind, index)
    }

    /// Initial installation; no intermediate InstalledRelation/PhysicalStore.
    pub fn install(
        revision: RevisionId,
        relation: SemanticId,
        rows: &[Row],
        result_type: RelType,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let occurrence =
            RelationBaseWitness::build(revision, relation, rows, result_type, context, registry)?;
        // The encoding descriptors are independent of the semantic schema.
        // Typed columns specialize from values, not a permanent schema layout.
        let physical = ChunkAuthority62::install_rows(
            &vec![PhysicalShape63::Any; occurrence.result_type().columns.len()],
            rows.iter().cloned(),
            ChunkCodec::TypedColumnsV3,
        )?;
        let bindings = (0..rows.len()).map(|slot| {
            (
                StableRowHandle {
                    slot,
                    generation: 0,
                },
                PhysicalRowId {
                    slot,
                    generation: 0,
                },
            )
        });
        let locations = NativePhysicalLocations1655::from_sorted_compact_stream1655(
            bindings,
            rows.len(),
            Default::default(),
        )
        .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
            relation,
        ))?;
        Self {
            relation,
            layout: LayoutBinding::RECOVERY_ROW_STORE,
            durable_layout_kind: kernel_durability::DurableRelationLayoutKind::RowStore,
            physical,
            occurrence,
            locations,
        }
        .seal_source_leaf1056()
    }

    /// CONT160: import sparse native physical slots while retaining the *source*
    /// B1 high-watermark, not just currently alive occurrence handles. Rebuilding
    /// B1 from live rows could reuse an already retired semantic occurrence ID.
    /// The enclosing RuntimeRevisionBundle certifies this B1 against its real
    /// logical revision, schema binding and physical locator authority.
    pub(crate) fn import_runtime_source160(
        source_b1: &RelationBaseWitness,
        layout: LayoutBinding,
        durable_layout_kind: kernel_durability::DurableRelationLayoutKind,
        physical: ChunkAuthority62,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let ordered = physical.ordered()?;
        let handles = source_b1.occurrence_handles_in_logical_order();
        if ordered.len() != handles.len() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                source_b1.relation(),
            ));
        }
        let mut locations = NativePhysicalLocations1655::default();
        for (handle, (id, _)) in handles.into_iter().zip(ordered) {
            if locations.insert(handle, id).is_some() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    source_b1.relation(),
                ));
            }
        }
        Self {
            relation: source_b1.relation(),
            layout,
            durable_layout_kind,
            physical,
            occurrence: source_b1.clone(),
            locations,
        }
        .seal_source_leaf1056()
    }

    /// Decode exact physical bytes against the independently reconstructed B1.
    /// Layout identity is supplied by the durable relation recipe, never guessed
    /// from the row payload or normalized to a fresh native allocation.
    pub(crate) fn recover_durable_image190(
        witness: &RelationBaseWitness,
        layout: LayoutBinding,
        kind: kernel_durability::DurableRelationLayoutKind,
        bytes: &kernel_durability::PhysicalImageBytes1032,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let physical = ChunkAuthority62::recover_native_image1032(bytes)?;
        let ordered = physical.ordered()?;
        let relation = witness.relation();
        if !witness.certify_borrowed_live_rows(
            ordered.iter().map(|(_, row)| row),
            witness.result_type(),
            context,
            registry,
        )? {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        if ordered.len() != witness.occurrence_count() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        let mut locations = NativePhysicalLocations1655::default();
        for ((id, _), handle) in ordered
            .into_iter()
            .zip(witness.iter_occurrence_handles_in_logical_order())
        {
            if locations.insert(handle, id).is_some() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
        }
        Self {
            relation,
            layout,
            durable_layout_kind: kind,
            physical,
            occurrence: witness.clone(),
            locations,
        }
        .seal_source_leaf1056()
    }

    /// Pins the already-admitted physical and locator owners without materializing rows.
    pub(crate) fn checkpoint121(&self) -> DirectRelationCheckpoint121 {
        DirectRelationCheckpoint121 {
            revision: self.revision(),
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            result_type: self.occurrence.result_type().clone(),
            semantic_next_occurrence_slot: self.occurrence.next_occurrence_slot(),
            physical: self.physical.clone(),
            bindings: self.locations.clone(),
        }
    }

    /// Encodes the sole direct physical image; semantic B1 and layout metadata
    /// are independently authoritative and are not inferred from these bytes.
    pub(crate) fn checkpoint_physical_bytes177(&self) -> Result<Vec<u8>, PhysicalExecutionError> {
        self.physical.encode_checkpoint1030()
    }

    /// Exact physical checkpoint size, without serializing or materializing rows.
    pub(crate) fn checkpoint_physical_len177(&self) -> Result<usize, PhysicalExecutionError> {
        self.physical.checkpoint_encoded_len177()
    }

    /// Restore the exact physical payload against the externally supplied
    /// B1/layout checkpoint. A bad image never publishes a partial root.
    pub(crate) fn recover_physical_bytes177(
        mut image: DirectRelationCheckpoint121,
        bytes: &[u8],
        expected_b1: &RelationBaseWitness,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let encoded = kernel_durability::PhysicalImageBytes1032::parse_serialized(bytes)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        image.physical = ChunkAuthority62::recover_native_image1032(&encoded)?;
        Self::recover_checkpoint121(image, expected_b1, context, registry)
    }

    pub(crate) fn checkpoint_physical_image1032(
        &self,
    ) -> Result<kernel_durability::PhysicalImageBytes1032, PhysicalExecutionError> {
        self.physical.encode_checkpoint_frames1032()
    }

    pub(crate) fn restore_durable_physical187(
        &self,
        bytes: &kernel_durability::PhysicalImageBytes1032,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        Self::recover_durable_image190(
            &self.occurrence,
            self.layout,
            self.durable_layout_kind,
            bytes,
            self.occurrence.semantic_context(),
            registry,
        )
    }

    /// Restores physical slots and generational IDs then independently
    /// recertifies the exact B1 relation with the supplied semantic authority.
    /// An inconsistent physical/B1 order or payload rejects the whole image.
    pub(crate) fn recover_checkpoint121(
        image: DirectRelationCheckpoint121,
        expected_b1: &RelationBaseWitness,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if expected_b1.revision() != image.revision || expected_b1.relation() != image.relation {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        if expected_b1.next_occurrence_slot() != image.semantic_next_occurrence_slot {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                image.relation,
            ));
        }
        let physical = image.physical;
        let ordered = physical.ordered()?;
        if ordered.len() != image.bindings.len() {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        let mut locations = NativePhysicalLocations1655::default();
        let mut handles = Vec::with_capacity(ordered.len());
        let mut rows = Vec::with_capacity(ordered.len());
        for ((id, row), handle) in ordered
            .into_iter()
            .zip(expected_b1.iter_occurrence_handles_in_logical_order())
        {
            if image.bindings.get(&handle) != Some(&id) || locations.insert(handle, id).is_some() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            handles.push(handle);
            rows.push(row);
        }
        let rebuilt = RelationBaseWitness::build_with_occurrence_handles_and_schema_binding(
            image.revision,
            image.relation,
            &rows,
            &handles,
            image.result_type,
            context,
            registry,
            Some(expected_b1.schema_binding()),
        )?
        .admit_recovered_order1106(&handles)?;
        // Exact extensional checks are still independent of the source B1;
        // retain the source's monotone high-watermark, including retired IDs.
        if !expected_b1.certifies_live_reconstruction(&rebuilt) {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                image.relation,
            ));
        }
        Self {
            relation: image.relation,
            layout: image.layout,
            durable_layout_kind: image.durable_layout_kind,
            physical,
            occurrence: expected_b1.clone(),
            locations,
        }
        .seal_source_leaf1056()
    }

    /// Bind the layout recipe to a freshly installed direct relation without
    /// serializing/rebuilding its physical chunks or changing B1 authority.
    pub(crate) fn with_fresh_layout191(
        self: &Arc<Self>,
        layout: LayoutBinding,
        kind: kernel_durability::DurableRelationLayoutKind,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if matches!(
            kind,
            kernel_durability::DurableRelationLayoutKind::I64Columnar
        ) {
            for (_, row) in self.physical.ordered()? {
                if row
                    .iter()
                    .any(|cell| !matches!(cell, kernel_model::Value::I64(_)))
                {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
            }
        }
        Ok(Arc::new(Self {
            relation: self.relation,
            layout,
            durable_layout_kind: kind,
            physical: self.physical.clone(),
            occurrence: self.occurrence.clone(),
            locations: self.locations.clone(),
        }))
    }

    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.occurrence.revision()
    }

    #[must_use]
    pub fn relation(&self) -> SemanticId {
        self.relation
    }

    /// Exact physical layout identity from the installed authoritative runtime.
    #[must_use]
    pub fn layout(&self) -> LayoutBinding {
        self.layout
    }

    #[must_use]
    pub fn durable_layout_kind176(&self) -> kernel_durability::DurableRelationLayoutKind {
        self.durable_layout_kind
    }

    /// Source-relative visit without constructing a full relation row array.
    pub fn visit_logical_rows(
        &self,
        visitor: &mut dyn FnMut(&[kernel_model::Value]) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        let mut visited = 0usize;
        let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
        let visit = self
            .physical
            .visit_physical_fifo_borrowed(|_, physical_row| {
                physical_row.visit_values(&mut scratch, |row| {
                    visitor(row).map_err(PhysicalExecutionError::Query)
                })?;
                visited += 1;
                Ok(())
            });
        if let Err(error) = visit {
            return Err(match error {
                PhysicalExecutionError::Query(error) => error,
                _ => kernel_query::RelQueryError::InvalidRevisionTransition,
            });
        }
        if visited != self.occurrence.occurrence_count() {
            return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
        }
        Ok(())
    }

    /// Independent physical FIFO and stable-handle bijection, with one scan
    /// scratch buffer and no materialized row or handle array.
    pub(crate) fn visit_certified_logical_occurrences1039(
        &self,
        mut visit: impl FnMut(
            StableRowHandle,
            &[kernel_model::Value],
        ) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation);
        if self.locations.len() != self.occurrence.occurrence_count() {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        let mut handles = self.occurrence.iter_occurrence_handles_in_logical_order();
        let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
        self.physical
            .visit_physical_fifo_borrowed(|physical_id, physical_row| {
                let handle = handles.next().ok_or_else(invalid)?;
                if self.physical_id(handle) != Some(physical_id) {
                    return Err(invalid());
                }
                physical_row.visit_values(&mut scratch, |row| {
                    if !self
                        .occurrence
                        .certifies_physical_row_for_handle(handle, row)?
                    {
                        return Err(invalid());
                    }
                    visit(handle, row).map_err(PhysicalExecutionError::Query)
                })
            })
            .map_err(|error| match error {
                PhysicalExecutionError::Query(error) => error,
                _ => kernel_query::RelQueryError::InconsistentIncrementalDelta,
            })?;
        if handles.next().is_some() {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(())
    }

    pub(crate) fn visit_certified_handle1188(
        &self,
        handle: StableRowHandle,
        scratch: &mut Vec<kernel_model::Value, cfmd_allocator::NativeAllocation>,
        visit: impl FnOnce(&[kernel_model::Value]) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let id = self.physical_id(handle).ok_or_else(invalid)?;
        self.physical
            .visit_row_at1053(id, scratch, |row| {
                if !self
                    .occurrence
                    .certifies_physical_row_for_handle(handle, row)?
                {
                    return Err(PhysicalExecutionError::Query(invalid()));
                }
                visit(row).map_err(PhysicalExecutionError::Query)
            })
            .map_err(|error| match error {
                PhysicalExecutionError::Query(error) => error,
                _ => invalid(),
            })
    }

    /// Complete cold admission before an immutable leaf escapes.
    fn seal_source_leaf1056(self) -> Result<Arc<Self>, PhysicalExecutionError> {
        let _phase = crate::allocation_phase1037::Phase::start("leaf1056_cold_admission");
        self.audit_source_leaf1056()?;
        Ok(Arc::new(self))
    }

    fn cold_arc_layout1398<T>() -> Result<usize, PhysicalExecutionError> {
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        Ok(Layout::new::<(AtomicUsize, AtomicUsize)>()
            .extend(Layout::new::<T>())
            .map_err(|_| kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?
            .0
            .pad_to_align()
            .size())
    }
    fn seal_native_cold_leaf1398(
        self,
        work: &mut OccurrenceWork1105,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.occurrence.relation() != self.relation
            || !self.occurrence.certifies_typed_scalar_posting_mass1054()
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        self.occurrence.certify_cold_gamma_partition1398(work)?;
        let scratch = std::alloc::Layout::array::<kernel_model::Value>(
            self.occurrence.result_type().columns.len(),
        )
        .map_err(|_| kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?
        .size();
        work.reserve_native_cold_layout1348(scratch)?;
        self.visit_historical_occurrences1055::<false>(|handle, row| {
            if handle.generation != 0
                || !self
                    .occurrence
                    .certifies_cold_physical_gamma1399(handle, row, work)?
                || !self
                    .occurrence
                    .certifies_typed_scalar_postings_for_row1054(handle, row)
            {
                return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
            }
            Ok(())
        })?;
        work.release_native_cold_layout1348(scratch);
        let owner = Self::cold_arc_layout1398::<Self>()?;
        work.reserve_native_cold_layout1348(owner)?;
        let sealed = Arc::new(self);
        work.retain_native_cold_placement1349(owner, owner)?;
        Ok(sealed)
    }

    fn audit_source_leaf1056(&self) -> Result<(), PhysicalExecutionError> {
        if self.occurrence.relation() != self.relation
            || !self.occurrence.certifies_typed_scalar_posting_mass1054()
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        self.occurrence
            .visit_exhaustive_gamma_page_ranges_in1055::<kernel_query::RelQueryError>(
                256,
                &mut |_, _, _, _, _| Ok(()),
                cfmd_allocator::MetadataAllocation,
            )?;
        self.visit_historical_occurrences1055::<true>(|handle, _| {
            if handle.generation != 0 {
                return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
            }
            Ok(())
        })?;
        Ok(())
    }

    /// The caller consumes an exact source-authorized B1 receipt and the
    /// matching Physical admission. B1 class/ordered/posting changes are
    /// computed together from those same rows by the receipt producer; the
    /// independent cross-owner obligation is locator/live generation and raw
    /// physical equality. Do not canonicalize the produced rows a second time.
    /// Full Γ/typed-posting validation remains available as an independent audit.
    fn certify_sparse_leaf1056<'a>(
        &self,
        source: &Self,
        removed: impl Iterator<Item = StableRowHandle>,
        removed_count: usize,
        created: &[StableRowHandle],
        changed: impl Iterator<Item = (StableRowHandle, &'a [kernel_model::Value])>,
    ) -> Result<(), PhysicalExecutionError> {
        let _phase = crate::allocation_phase1037::Phase::start("leaf1056_sparse_admission");
        let invalid = || PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation);
        let count = source
            .occurrence
            .occurrence_count()
            .checked_sub(removed_count)
            .and_then(|n| n.checked_add(created.len()))
            .ok_or_else(invalid)?;
        let frontier = source.occurrence.next_occurrence_slot();
        if self.relation != source.relation
            || self.occurrence.relation() != self.relation
            || self.occurrence.semantic_context() != source.occurrence.semantic_context()
            || self.occurrence.result_type() != source.occurrence.result_type()
            || self.occurrence.occurrence_count() != count
            || self.locations.len() != count
            || self.physical.live_count_for_snapshot() != count
            || frontier.checked_add(created.len()) != Some(self.occurrence.next_occurrence_slot())
        {
            return Err(invalid());
        }
        for h in removed {
            if self.locations.contains_key(&h) || self.occurrence.contains_occurrence_handle1056(h)
            {
                return Err(invalid());
            }
        }
        for (i, &h) in created.iter().enumerate() {
            if h.generation != 0
                || frontier.checked_add(i) != Some(h.slot)
                || source.locations.contains_key(&h)
                || self.physical_id(h).is_none()
            {
                return Err(invalid());
            }
        }
        for (h, expected) in changed {
            let id = self.physical_id(h).ok_or_else(invalid)?;
            if !self.occurrence.contains_occurrence_handle1056(h)
                || !self.physical.matches_raw_row1057(id, expected)
            {
                return Err(invalid());
            }
        }
        if std::env::var_os("CFMD_HISTORY1055_AUDIT").is_some() {
            self.audit_source_leaf1056()?;
        }
        Ok(())
    }

    /// Historical reads are ordered by the admitted B1 handle order, also for
    /// external-order native layouts. No temporary row or locator catalog.
    fn visit_historical_occurrences1055<const AUDIT: bool>(
        &self,
        mut visit: impl FnMut(
            StableRowHandle,
            &[kernel_model::Value],
        ) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation);
        let count = self.occurrence.occurrence_count();
        if self.locations.len() != count || self.physical.live_count_for_snapshot() != count {
            return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);
        }
        let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut handles = self.occurrence.iter_occurrence_handles_in_logical_order();
        let mut locations = self.locations.iter();
        let mut next_location =
            || -> Result<Option<(StableRowHandle, PhysicalRowId)>, PhysicalExecutionError> {
                if self.occurrence.has_explicit_occurrence_order1106() {
                    return handles
                        .next()
                        .map(|handle| {
                            self.locations
                                .get(&handle)
                                .copied()
                                .map(|id| (handle, id))
                                .ok_or_else(invalid)
                        })
                        .transpose();
                }
                match (handles.next(), locations.next()) {
                    (Some(handle), Some((&key, &id))) if handle == key => Ok(Some((handle, id))),
                    (None, None) => Ok(None),
                    _ => Err(invalid()),
                }
            };
        let mut consume = |handle, row: &[kernel_model::Value]| {
            if AUDIT
                && (!self
                    .occurrence
                    .certifies_physical_row_for_handle(handle, row)?
                    || !self
                        .occurrence
                        .certifies_typed_scalar_postings_for_row1054(handle, row))
            {
                return Err(invalid());
            }
            visit(handle, row).map_err(PhysicalExecutionError::Query)
        };
        let result = (|| {
            if self.physical.has_external_order1055() {
                while let Some((handle, id)) = next_location()? {
                    self.physical
                        .visit_row_at1053(id, &mut scratch, |row| consume(handle, row))?;
                }
            } else {
                self.physical
                    .visit_physical_fifo_borrowed(|id, physical_row| {
                        let (handle, expected) = next_location()?.ok_or_else(invalid)?;
                        if expected != id {
                            return Err(invalid());
                        }
                        physical_row.visit_values(&mut scratch, |row| consume(handle, row))
                    })?;
                if next_location()?.is_some() {
                    return Err(invalid());
                }
            }
            Ok(())
        })();
        result.map_err(|error| match error {
            PhysicalExecutionError::Query(error) => error,
            _ => kernel_query::RelQueryError::InconsistentIncrementalDelta,
        })
    }

    pub fn logical_row_count(&self) -> usize {
        self.occurrence.occurrence_count()
    }

    /// Compare the requested column before creating any owned row. The source-
    /// bound occurrence ordering remains authoritative, including Bag FIFO.
    pub fn filter_equal_rows(
        &self,
        column: usize,
        value: &kernel_model::Value,
        equivalence: SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<Row>, kernel_query::RelQueryError> {
        use kernel_model::Value;
        use kernel_query::RelQueryError;
        use kernel_schema::{ScalarType, TypeExpr};
        use kernel_semantics::EquivalenceModule;
        if context != self.occurrence.semantic_context() {
            return Err(RelQueryError::InvalidRevisionTransition);
        }
        if let Value::HistoricalEntityId { entity_type, id } = value
            && self.occurrence.result_type().columns.get(column)
                == Some(&TypeExpr::Scalar(ScalarType::HistoricalEntityId(
                    *entity_type,
                )))
            && registry
                .resolve_primitive_equivalence(context, equivalence)?
                .is_some_and(|resolved| {
                    resolved.contract() == EquivalenceModule::HistoricalEntityIdExact(*entity_type)
                })
        {
            let invalid = || RelQueryError::InvalidRevisionTransition;
            if self.locations.len() != self.occurrence.occurrence_count() {
                return Err(invalid());
            }
            let count = self
                .occurrence
                .typed_entity_occurrence_count(column, *entity_type, *id);
            let mut handles =
                self.occurrence
                    .iter_typed_entity_handles1054(column, *entity_type, *id);
            let read = |handle| {
                let row = self.row(handle).ok_or_else(invalid)?;
                if row.get(column) != Some(value)
                    || !self
                        .occurrence
                        .certifies_physical_row_for_handle(handle, &row)?
                {
                    return Err(invalid());
                }
                Ok(row)
            };
            if count <= 1 {
                return match (count, handles.next(), handles.next()) {
                    (0, None, None) => Ok(Vec::new()),
                    (1, Some(handle), None) => Ok(vec![read(handle)?]),
                    _ => Err(invalid()),
                };
            }
            let mut ranked = Vec::with_capacity_in(count, cfmd_allocator::NativeAllocation);
            for handle in handles {
                ranked.push((
                    self.occurrence
                        .logical_position_of_handle(handle)
                        .ok_or_else(invalid)?,
                    handle,
                ));
            }
            if ranked.len() != count {
                return Err(invalid());
            }
            ranked.sort_unstable_by_key(|&(rank, _)| rank);
            if ranked.windows(2).any(|pair| pair[0].0 == pair[1].0) {
                return Err(invalid());
            }
            let mut result = Vec::with_capacity(count);
            for (_, handle) in ranked {
                result.push(read(handle)?);
            }
            return Ok(result);
        }
        let mut result = Vec::new();
        let mut visited = 0usize;
        let visit = self
            .physical
            .visit_physical_fifo_borrowed(|id, physical_row| {
                let candidate = physical_row.cell(column)?.to_owned();
                if registry
                    .equivalent(context, equivalence, &candidate, value)
                    .map_err(|error| PhysicalExecutionError::Query(error.into()))?
                {
                    result.push(self.physical.row(id).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
                    )?);
                }
                visited += 1;
                Ok(())
            });
        if let Err(error) = visit {
            return Err(match error {
                PhysicalExecutionError::Query(error) => error,
                _ => kernel_query::RelQueryError::InvalidRevisionTransition,
            });
        }
        if visited != self.occurrence.occurrence_count() {
            return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
        }
        Ok(result)
    }

    /// Resolve one exact Γ class through the existing source B1 root, then
    /// the current owner's stable→physical locator. This is a borrowed path,
    /// not a row scan or a second physical/Γ writer. It is a bridge for the
    /// certified page-root cut-over, not an authenticated committed-page read.
    pub fn visit_gamma_class_physical_ids(
        &self,
        row: &[kernel_model::Value],
        visitor: &mut dyn FnMut(
            StableRowHandle,
            PhysicalRowId,
        ) -> Result<(), PhysicalExecutionError>,
    ) -> Result<usize, PhysicalExecutionError> {
        if self.relation != self.occurrence.relation() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        let mut count = 0usize;
        for handle in self.occurrence.live_gamma_class_handles(row)? {
            let id = self.physical_id(handle).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
            )?;
            visitor(handle, id)?;
            count += 1;
        }
        Ok(count)
    }

    /// Explicit, source-bound global Γ↔physical bijection audit for a future
    /// single page-owner cut-over. It borrows the existing B1 class pages and
    /// verifies both directions against the one physical owner, including
    /// generation-aware physical IDs. No new index or row replica is retained.
    /// Not a WAL/committed-root proof and deliberately not on the open path.
    pub fn certify_exhaustive_gamma_physical_pages(
        &self,
        page_capacity: usize,
    ) -> Result<kernel_query::GammaPagePartitionEvidence, PhysicalExecutionError> {
        if self.relation != self.occurrence.relation() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        let invalid = || PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation);
        let evidence = self.occurrence.visit_exhaustive_gamma_page_ranges(
            page_capacity,
            &mut |_, _, _, _, handles| {
                for handle in handles {
                    let id = self.physical_id(*handle).ok_or_else(invalid)?;
                    if !self.physical.contains_live_id(id) {
                        return Err(invalid());
                    }
                }
                Ok(())
            },
        )?;
        if self.locations.len() != evidence.occurrences {
            return Err(invalid());
        }
        // Independent physical FIFO enumeration establishes the inverse of the
        // stable→physical mapping, and checks that even a two-way locator swap
        // cannot pass by preserving cardinality. No O(N) ID set is necessary.
        let mut ordered_handles = self.occurrence.iter_occurrence_handles_in_logical_order();
        let mut physical_count = 0usize;
        self.physical.visit_physical_fifo_borrowed(|id, _| {
            let handle = ordered_handles.next().ok_or_else(invalid)?;
            if self.physical_id(handle) != Some(id) {
                return Err(invalid());
            }
            let row = self.physical.row(id).ok_or_else(invalid)?;
            if !self
                .occurrence
                .certifies_physical_row_for_handle(handle, &row)?
            {
                return Err(invalid());
            }
            physical_count += 1;
            Ok(())
        })?;
        if ordered_handles.next().is_some() || physical_count != evidence.occurrences {
            return Err(invalid());
        }
        Ok(evidence)
    }

    #[must_use]
    pub fn row(&self, handle: StableRowHandle) -> Option<Row> {
        self.physical.row(*self.locations.get(&handle)?)
    }

    /// Borrow only certified removed preimages of the private migration edge.
    pub(crate) fn visit_migration_ranks1119(
        &self,
        ranks: &[usize],
        mut visit: impl FnMut(&[kernel_model::Value]) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
        let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut previous = None;
        for &rank in ranks {
            if previous.is_some_and(|p| p >= rank) {
                return Err(invalid());
            }
            let handle = self
                .occurrence
                .occurrence_handle_at_position(rank)
                .ok_or_else(invalid)?;
            let id = self.physical_id(handle).ok_or_else(invalid)?;
            self.physical
                .visit_row_at1053(id, &mut scratch, |row| {
                    visit(row).map_err(PhysicalExecutionError::Query)
                })
                .map_err(|error| match error {
                    PhysicalExecutionError::Query(error) => error,
                    _ => invalid(),
                })?;
            previous = Some(rank);
        }
        Ok(())
    }

    /// Compare an exact source occurrence through its generational locator.
    pub(crate) fn matches_raw_row1060(
        &self,
        handle: StableRowHandle,
        expected: &[kernel_model::Value],
    ) -> bool {
        self.physical_id(handle)
            .is_some_and(|id| self.physical.matches_raw_row1057(id, expected))
    }

    #[must_use]
    pub fn i64_at(&self, handle: StableRowHandle, column: usize) -> Option<i64> {
        self.physical.i64_at(*self.locations.get(&handle)?, column)
    }

    #[must_use]
    pub fn physical_id(&self, handle: StableRowHandle) -> Option<PhysicalRowId> {
        self.locations.get(&handle).copied()
    }

    #[cfg(test)]
    pub(crate) fn audit_bootstrap_shared_fixed_owners1562(
        &self,
        prior: &Self,
        unchanged: &BTreeSet<usize>,
    ) {
        self.physical
            .audit_bootstrap_shared_fixed_owners1562(&prior.physical, unchanged)
    }
    #[cfg(test)]
    pub(crate) fn audit_i64_fixed_owners1543(
        &self,
        changed: &BTreeSet<usize>,
        width: usize,
    ) -> usize {
        self.physical.audit_i64_fixed_owners1543(changed, width)
    }

    pub fn ordered(&self) -> Result<Vec<(PhysicalRowId, Row)>, PhysicalExecutionError> {
        self.physical.ordered()
    }

    // The runtime's semantic and physical occurrence identity is owned here,
    // not copied into a second resident B1/locator catalog.
    pub(crate) fn locations_map(&self) -> &NativePhysicalLocations1655 {
        &self.locations
    }

    #[cfg(test)]
    pub(crate) fn with_forged_locator_for_test215(
        &self,
        handle: StableRowHandle,
        id: PhysicalRowId,
    ) -> Arc<Self> {
        let mut locations = self.locations.clone();
        locations.insert(handle, id);
        Arc::new(Self {
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            physical: self.physical.clone(),
            occurrence: self.occurrence.clone(),
            locations,
        })
    }

    #[must_use]
    pub fn occurrence(&self) -> &RelationBaseWitness {
        &self.occurrence
    }

    /// Consume one previously computed B1/B2 receipt. No independent B1
    /// search, no second physical authority, no eager logical target Revision.
    pub fn prepare_from_receipt(
        self: &Arc<Self>,
        delta: &RelationDelta,
        receipt: &RelationBaseDeltaAdvance,
        target: RevisionId,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        if !receipt.certifies_transition(&self.occurrence, target, delta)
            || self.relation != self.occurrence.relation()
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        self.prepare_from_root_certified_receipt330(delta, receipt)
    }

    /// Called only after RootPinnedRelationEpoch has certified the exact
    /// receipt against the current root's immutable B1 source authority.
    fn prepare_from_root_certified_receipt330(
        self: &Arc<Self>,
        delta: &RelationDelta,
        receipt: &RelationBaseDeltaAdvance,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        if self.relation != self.occurrence.relation() || !receipt.matches_exact_delta(delta) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        if receipt.removed_handles().len() != delta.removed.len()
            || receipt.inserted_handles().len() != delta.inserted.len()
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        for (&handle, row) in receipt.removed_handles().iter().zip(&delta.removed) {
            if !self.occurrence.certifies_source_live_row1056(handle, row)? {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    self.relation,
                ));
            }
        }
        let removed = receipt
            .removed_handles()
            .iter()
            .map(|handle| {
                self.locations.get(handle).copied().ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let admission = self.physical.plan(&removed, &delta.inserted)?;
        let inserted = admission.inserted();
        if inserted.len() != receipt.inserted_handles().len() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        let mut locations = self.locations.clone();
        for handle in receipt.removed_handles() {
            locations.remove(handle);
        }
        let new_bindings = receipt
            .inserted_handles()
            .iter()
            .copied()
            .zip(inserted.iter().map(|(id, _)| *id))
            .collect::<Vec<_>>();
        if !locations.append_disjoint_sorted_suffix(new_bindings.clone()) {
            for (handle, id) in new_bindings {
                locations.insert(handle, id);
            }
        }
        let physical = self.physical.apply(admission)?;
        let successor = Arc::new(Self {
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            physical,
            occurrence: receipt.successor().clone(),
            locations,
        });
        successor.certify_sparse_leaf1056(
            self,
            receipt.removed_handles().iter().copied(),
            receipt.removed_handles().len(),
            receipt.inserted_handles(),
            receipt
                .inserted_handles()
                .iter()
                .copied()
                .zip(delta.inserted.iter().map(Vec::as_slice)),
        )?;
        Ok(DirectRelationCandidate {
            source: Arc::clone(self),
            successor,
            removed_handles: receipt.removed_handles().to_vec(),
            inserted_handles: receipt.inserted_handles().to_vec(),
            updated_handles: Vec::new(),
            update_advance648: None,
            mixed_advance653: None,
            carrier: OnceLock::new(),
        })
    }

    /// Stage a same-handle physical/B1 replacement. The current physical root
    /// certifies exact old bytes; B1 certifies semantic class membership and
    /// stable identities. Physical slot and generation remain stable while the
    /// immutable root identity changes.
    /// This does not publish WAL or grant a durable transaction capability.
    pub fn prepare_same_handle_updates644(
        self: &Arc<Self>,
        target: RevisionId,
        updates: &[(StableRowHandle, Row, Row)],
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationUpdateCandidate644, PhysicalExecutionError> {
        for (handle, old, _) in updates {
            if !self
                .physical_id(*handle)
                .is_some_and(|id| self.physical.matches_raw_row1057(id, old))
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    self.relation,
                ));
            }
        }
        let issued = self
            .occurrence
            .advance_exact_source_updates644(target, updates, registry)?;
        if !issued.certifies_transition(&self.occurrence, target, updates) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let replacements = updates
            .iter()
            .map(|(handle, _, new)| {
                Ok((
                    self.locations.get(handle).copied().ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
                    )?,
                    new.clone(),
                ))
            })
            .collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        let physical = self.physical.replace_live_rows644(&replacements)?;
        let locations = self.locations.clone();
        let successor = Arc::new(Self {
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            physical,
            occurrence: issued.successor().clone(),
            locations,
        });
        successor.certify_sparse_leaf1056(
            self,
            std::iter::empty(),
            0,
            &[],
            updates.iter().map(|(h, _, row)| (*h, row.as_slice())),
        )?;
        Ok(DirectRelationUpdateCandidate644 {
            source: Arc::clone(self),
            successor,
            updates: updates.to_vec(),
            issued,
            carrier: OnceLock::new(),
        })
    }

    /// Prepare one mixed finite occurrence edit against the root-issued B1
    /// authority. Deletes, updates and fresh births are certified together;
    /// only the final B1 successor is admitted to the physical catalog.
    pub fn prepare_exact_mixed652(
        self: &Arc<Self>,
        target: RevisionId,
        removed: &[(StableRowHandle, Row)],
        updated: &[(StableRowHandle, Row, Row)],
        created: &[Row],
        source_b1: &RelationBaseWitness,
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        let admitted_leaf = self
            .occurrence
            .admitted_source_epoch(source_b1.revision(), self.occurrence.semantic_context())?;
        if !source_b1.certifies_source_authority647(&admitted_leaf)
            || target <= source_b1.revision()
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        for (handle, old) in removed {
            if !self
                .physical_id(*handle)
                .is_some_and(|id| self.physical.matches_raw_row1057(id, old))
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    self.relation,
                ));
            }
        }
        for (handle, old, _) in updated {
            if !self
                .physical_id(*handle)
                .is_some_and(|id| self.physical.matches_raw_row1057(id, old))
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    self.relation,
                ));
            }
        }
        let issued =
            source_b1.advance_exact_source_mixed652(target, removed, updated, created, registry)?;
        if !issued.certifies_transition(source_b1, target, removed, updated, created) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let removed_ids = removed
            .iter()
            .map(|(handle, _)| {
                self.locations.get(handle).copied().ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let admission = self.physical.plan(&removed_ids, created)?;
        let inserted = admission.inserted();
        if inserted.len() != issued.created_handles().len() {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        let mut locations = self.locations.clone();
        for (handle, _) in removed {
            locations.remove(handle);
        }
        for (&handle, (id, _)) in issued.created_handles().iter().zip(inserted) {
            if locations.insert(handle, *id).is_some() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    self.relation,
                ));
            }
        }
        let physical = self.physical.apply(admission)?;
        let replacements = updated
            .iter()
            .map(|(handle, _, new)| {
                Ok((
                    self.locations.get(handle).copied().ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation),
                    )?,
                    new.clone(),
                ))
            })
            .collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        let physical = if replacements.is_empty() {
            physical
        } else {
            physical.replace_live_rows644(&replacements)?
        };
        let successor = Arc::new(Self {
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            physical,
            occurrence: issued.successor().clone(),
            locations,
        });
        for (handle, _, _) in updated {
            if successor.physical_id(*handle) != self.physical_id(*handle) {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    self.relation,
                ));
            }
        }
        successor.certify_sparse_leaf1056(
            self,
            removed.iter().map(|(h, _)| *h),
            removed.len(),
            issued.created_handles(),
            updated
                .iter()
                .map(|(h, _, row)| (*h, row.as_slice()))
                .chain(
                    issued
                        .created_handles()
                        .iter()
                        .copied()
                        .zip(created.iter().map(Vec::as_slice)),
                ),
        )?;
        Ok(DirectRelationCandidate {
            source: Arc::clone(self),
            successor,
            removed_handles: removed.iter().map(|(handle, _)| *handle).collect(),
            inserted_handles: issued.created_handles().to_vec(),
            updated_handles: updated.iter().map(|(handle, _, _)| *handle).collect(),
            update_advance648: None,
            mixed_advance653: Some(issued),
            carrier: OnceLock::new(),
        })
    }

    /// The graph's stable placement is authoritative for this private image.
    /// Logical order changes touch only edited structural keys and FIFO links;
    /// no untouched survivor is reborn or assigned a rank-derived identity.
    pub(crate) fn advance_private_graph1106(
        self: &Arc<Self>,
        target: RevisionId,
        old: &OrderedOccurrenceGraph1105,
        new: &OrderedOccurrenceGraph1105,
        delta: &[kernel_query::OccurrenceChange1105],
    ) -> Result<(Arc<Self>, Vec<StableRowHandle>), PhysicalExecutionError> {
        self.advance_private_graph_to_sink1693(target, old, new, delta, None, None)
    }

    fn advance_private_graph_to_sink1693(
        self: &Arc<Self>,
        target: RevisionId,
        old: &OrderedOccurrenceGraph1105,
        new: &OrderedOccurrenceGraph1105,
        delta: &[kernel_query::OccurrenceChange1105],
        authority: Option<(&mut OccurrenceWork1105, &SemanticRegistry)>,
        sink: Option<&mut ReplayMap1257<StableRowHandle, ()>>,
    ) -> Result<(Arc<Self>, Vec<StableRowHandle>), PhysicalExecutionError> {
        let mut authority = authority;
        let budget = || kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let (mut deletes, mut replacements, mut inserts) = (0usize, 0usize, 0usize);
        for edit in delta {
            match (&edit.before, &edit.after) {
                (Some(_), None) => deletes = deletes.checked_add(1).ok_or_else(budget)?,
                (None, Some(_row)) => {
                    inserts = inserts.checked_add(1).ok_or_else(budget)?;
                }
                (Some(_), Some(_)) => {
                    replacements = replacements.checked_add(1).ok_or_else(budget)?
                }
                _ => return Err(PhysicalExecutionError::InvalidRevisionTransition),
            }
        }
        let moves = replacements.checked_add(inserts).ok_or_else(budget)?;
        use kernel_query::RetainedOrder1295;
        let scoped = if authority.is_some() {
            [
                plan_layout1253::<(StableRowHandle, &Row)>(deletes)?,
                plan_layout1253::<(StableRowHandle, &Row, &Row)>(replacements)?,
                plan_layout1253::<(StableRowHandle, &[kernel_model::Value])>(inserts)?,
                plan_layout1253::<(StableRowHandle, RetainedOrder1295)>(moves)?,
                plan_layout1253::<StableRowHandle>(inserts)?,
                plan_layout1253::<&[kernel_model::Value]>(inserts)?,
                plan_layout1253::<PhysicalRowId>(deletes)?,
                plan_layout1253::<(PhysicalRowId, &[kernel_model::Value])>(replacements)?,
                plan_layout1253::<(usize, PhysicalRowId, Option<PhysicalRowId>)>(moves)?,
                plan_layout1253::<(PhysicalRowId, Option<PhysicalRowId>)>(moves)?,
                plan_layout1253::<StableRowHandle>(if sink.is_some() { 0 } else { delta.len() })?,
            ]
            .into_iter()
            .try_fold(0usize, |sum, n| sum.checked_add(n))
            .ok_or_else(budget)?
        } else {
            0
        };
        if let Some((work, _)) = &mut authority {
            work.reserve_plan_layout1253(scoped)?;
        }
        let outcome = match authority.as_mut() {
            Some((work, registry)) => work.with_physical_plan_scope1646(|work| {
                self.advance_private_graph_placed1494(
                    target,
                    old,
                    new,
                    delta,
                    deletes,
                    replacements,
                    inserts,
                    moves,
                    Some((work, *registry)),
                    sink,
                )
            }),
            None => self.advance_private_graph_placed1494(
                target,
                old,
                new,
                delta,
                deletes,
                replacements,
                inserts,
                moves,
                None,
                sink,
            ),
        };
        // Only these scratch arrays retire here; the resulting native
        // physical/B1 pages and touched-set owner remain separate.
        if let Some((work, _)) = authority {
            work.release_plan_layout1253(scoped);
        }
        outcome
    }

    fn advance_private_graph_placed1494(
        self: &Arc<Self>,
        target: RevisionId,
        old: &OrderedOccurrenceGraph1105,
        new: &OrderedOccurrenceGraph1105,
        delta: &[kernel_query::OccurrenceChange1105],
        deletes: usize,
        replacements: usize,
        inserts: usize,
        move_count: usize,
        mut authority: Option<(&mut OccurrenceWork1105, &SemanticRegistry)>,
        mut sink: Option<&mut ReplayMap1257<StableRowHandle, ()>>,
    ) -> Result<(Arc<Self>, Vec<StableRowHandle>), PhysicalExecutionError> {
        let _phase = cfmd_allocator::AllocationPhase::start("migration1106_graph_placement");
        let invalid = || PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation);
        if self.occurrence.occurrence_count() != old.len()
            || self.occurrence.next_occurrence_slot() != old.placement_frontier1106()
            || !self.occurrence.has_explicit_occurrence_order1106()
        {
            return Err(invalid());
        }
        let mut removed = Vec::with_capacity_in(deletes, cfmd_allocator::NativeAllocation);
        let mut updated = Vec::with_capacity_in(replacements, cfmd_allocator::NativeAllocation);
        let mut created = Vec::with_capacity_in(inserts, cfmd_allocator::NativeAllocation);
        let mut order_edits = Vec::with_capacity_in(move_count, cfmd_allocator::MetadataAllocation);
        let mut touched = Vec::with_capacity(if sink.is_some() { 0 } else { delta.len() });
        let mut record = |h,
                          authority: &mut Option<(&mut OccurrenceWork1105, &SemanticRegistry)>|
         -> Result<(), PhysicalExecutionError> {
            if let Some(sink) = &mut sink {
                let Some((work, _)) = authority else {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                };
                // This certificate is private to the entire residual.
                // A failed placement drops it before any authority is issued.
                work.edit_explicit_index1666(sink, h, Some(()), |a, b, w| {
                    w.charge(1)?;
                    Ok(a.cmp(b))
                })?;
            } else {
                touched.push(h);
            }
            Ok(())
        };
        fn exact1495(
            root: &DirectRelationRoot,
            handle: StableRowHandle,
            expected: &[kernel_model::Value],
            authority: &mut Option<(&mut OccurrenceWork1105, &SemanticRegistry)>,
        ) -> Result<bool, PhysicalExecutionError> {
            if let Some((work, _)) = authority {
                let Some(id) = root.physical_id(handle) else {
                    return Ok(false);
                };
                if !root.physical.contains_live_id(id)
                    || root.occurrence().result_type().columns.len() != expected.len()
                {
                    return Ok(false);
                }
                for (column, value) in expected.iter().enumerate() {
                    let actual = root.physical.borrowed_cell_at(id, column)?;
                    if !work.certify_native_raw_cell1495(value, |charge| {
                        actual.try_matches_value1262(value, &mut |event| charge(event))
                    })? {
                        return Ok(false);
                    }
                }
                Ok(true)
            } else {
                Ok(root.matches_raw_row1060(handle, expected))
            }
        }
        for edit in delta {
            match (&edit.before, &edit.after) {
                (Some(a), Some(b)) if a.identity == b.identity => {
                    let h = old.placed_handle1106(&a.identity).ok_or_else(invalid)?;
                    if new.placed_handle1106(&b.identity) != Some(h)
                        || !exact1495(self, h, &a.row, &mut authority)?
                    {
                        return Err(invalid());
                    }
                    let equal = if let Some((work, _)) = &mut authority {
                        work.raw_rows_equal1262(&a.row, &b.row)?
                    } else {
                        a.row == b.row
                    };
                    if !equal {
                        updated.push((h, a.row.as_ref(), b.row.as_ref()));
                    }
                    let order_changed = if let Some((work, _)) = &mut authority {
                        work.compare_retained_placement_order1675(&a.order, &b.order)?
                            .is_ne()
                    } else {
                        a.order != b.order
                    };
                    if order_changed {
                        order_edits.push((h, b.order.clone()));
                    }
                    if !equal || order_changed {
                        record(h, &mut authority)?;
                    }
                }
                (Some(a), None) => {
                    let h = old.placed_handle1106(&a.identity).ok_or_else(invalid)?;
                    if new.placed_handle1106(&a.identity).is_some()
                        || !exact1495(self, h, &a.row, &mut authority)?
                    {
                        return Err(invalid());
                    }
                    removed.push((h, a.row.as_ref()));
                    record(h, &mut authority)?;
                }
                (None, Some(b)) => {
                    let h = new.placed_handle1106(&b.identity).ok_or_else(invalid)?;
                    if old.placed_handle1106(&b.identity).is_some()
                        || h.generation != 0
                        || h.slot < old.placement_frontier1106()
                    {
                        return Err(invalid());
                    }
                    created.push((h, b.row.as_ref().as_slice()));
                    order_edits.push((h, b.order.clone()));
                    record(h, &mut authority)?;
                }
                _ => return Err(invalid()),
            }
        }
        if let Some((work, _)) = &mut authority {
            kernel_semantics::checked_canonical_sort1307(&mut created, |a, b| {
                work.charge(1)?;
                Ok::<_, kernel_query::RelQueryError>(a.0.cmp(&b.0))
            })?;
        } else {
            created.sort_unstable_by_key(|(h, _)| *h);
        }
        if old.placement_frontier1106().checked_add(created.len())
            != Some(new.placement_frontier1106())
            || created
                .iter()
                .enumerate()
                .any(|(i, (h, _))| h.slot != old.placement_frontier1106() + i)
        {
            return Err(invalid());
        }
        let mut births = Vec::with_capacity(created.len());
        let mut rows = Vec::with_capacity(created.len());
        for (h, row) in created {
            births.push(h);
            rows.push(row);
        }
        let occurrence = if let Some((work, registry)) = &mut authority {
            kernel_semantics::checked_canonical_sort1307(&mut order_edits, |a, b| {
                work.charge(1)?;
                Ok::<_, kernel_query::RelQueryError>(a.0.cmp(&b.0))
            })?;
            self.occurrence.advance_private_query_fused_order1675(
                target,
                &removed,
                &updated,
                &rows,
                &births,
                new.placement_frontier1106(),
                &order_edits,
                work,
                *registry,
            )?
        } else {
            self.occurrence
                .advance_private_query_borrowed1485(
                    target,
                    &removed,
                    &updated,
                    &rows,
                    &births,
                    new.placement_frontier1106(),
                    None,
                )?
                .patch_private_graph_order1106(&order_edits)?
        };
        let mut locations = self.locations.clone();
        let mut ids = Vec::with_capacity(removed.len());
        if (!removed.is_empty() || !births.is_empty()) && authority.is_some() {
            locations.set_allocator1257(
                authority
                    .as_mut()
                    .unwrap()
                    .0
                    .replay_backing_allocator1257()?,
            );
        }
        for (h, _) in &removed {
            let old = if let Some((work, _)) = &mut authority {
                work.remove_replay_map1264(&mut locations, h)?
            } else {
                locations.remove(h).ok_or_else(invalid)?
            };
            ids.push(old);
        }
        let fresh = if !removed.is_empty() || !rows.is_empty() {
            let plan = self.physical.plan_private_fresh_borrowed1559(&ids, &rows)?;
            for (&h, id) in births.iter().zip(plan.issued_ids()) {
                if h.slot != id.slot || h.generation != id.generation {
                    return Err(invalid());
                }
                let existing = if let Some((work, _)) = &mut authority {
                    work.insert_replay_map1257(&mut locations, h, id)?
                } else {
                    locations.insert(h, id)
                };
                if existing.is_some() {
                    return Err(invalid());
                }
            }
            Some(plan)
        } else {
            None
        };
        locations.set_allocator1257(Default::default());
        let mut edits = Vec::with_capacity(updated.len());
        for (h, _, r) in &updated {
            edits.push((*locations.get(h).ok_or_else(invalid)?, r.as_slice()));
        }
        let mut moves = Vec::with_capacity(order_edits.len());
        for (h, _) in &order_edits {
            let rank = if let Some((work, _)) = &mut authority {
                occurrence.logical_position_of_handle_admitted1660(*h, work)?
            } else {
                occurrence.logical_position_of_handle(*h)
            }
            .ok_or_else(invalid)?;
            let loc = |h: &StableRowHandle,
                       authority: &mut Option<(&mut OccurrenceWork1105, &SemanticRegistry)>|
             -> Result<PhysicalRowId, PhysicalExecutionError> {
                let found = if let Some((work, _)) = authority {
                    locations
                        .try_get_by1276(|key| {
                            work.charge(1)?;
                            Ok::<_, kernel_query::RelQueryError>(key.cmp(h))
                        })?
                        .map(|(_, value)| value)
                } else {
                    locations.get(h)
                };
                found.copied().ok_or_else(invalid)
            };
            let id = loc(h, &mut authority)?;
            let predecessor = if let Some(p) = rank.checked_sub(1) {
                let previous = if let Some((work, _)) = &mut authority {
                    occurrence.occurrence_handle_at_position_admitted1660(p, work)?
                } else {
                    occurrence.occurrence_handle_at_position(p)
                }
                .ok_or_else(invalid)?;
                Some(loc(&previous, &mut authority)?)
            } else {
                None
            };
            moves.push((rank, id, predecessor));
        }
        if let Some((work, _)) = &mut authority {
            kernel_semantics::checked_canonical_sort1307(&mut moves, |a, b| {
                work.charge(1)?;
                Ok::<_, kernel_query::RelQueryError>(a.0.cmp(&b.0))
            })?;
        } else {
            moves.sort_unstable_by_key(|(rank, _, _)| *rank);
        }
        let mut relink = Vec::with_capacity(moves.len());
        for (_, id, previous) in moves {
            relink.push((id, previous));
        }
        let physical = self.physical.edit_private_graph_fresh1633(
            fresh,
            &edits,
            &relink,
            authority.as_mut().map(|(work, _)| &mut **work),
        )?;
        let successor = Arc::new(Self {
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            physical,
            occurrence,
            locations,
        });
        if successor.occurrence.occurrence_count() != new.len()
            || successor.locations.len() != new.len()
            || successor.physical.live_count_for_snapshot() != new.len()
        {
            return Err(invalid());
        }
        for (h, _, row) in &updated {
            if successor.physical_id(*h) != self.physical_id(*h)
                || !exact1495(&successor, *h, row, &mut authority)?
            {
                return Err(invalid());
            }
        }
        for (h, row) in births.iter().zip(&rows) {
            if !exact1495(&successor, *h, row, &mut authority)? {
                return Err(invalid());
            }
        }
        for (h, _) in &removed {
            if successor.physical_id(*h).is_some()
                || successor.occurrence.contains_occurrence_handle1056(*h)
            {
                return Err(invalid());
            }
        }
        if std::env::var_os("CFMD_HISTORY1055_AUDIT").is_some() {
            successor.audit_source_leaf1056()?;
        }
        drop(record);
        if let Some((work, _)) = &mut authority {
            kernel_semantics::checked_canonical_sort1307(&mut touched, |a, b| {
                work.charge(1)?;
                Ok::<_, kernel_query::RelQueryError>(a.cmp(b))
            })?;
        } else {
            touched.sort_unstable();
        }
        touched.dedup();
        Ok((successor, touched))
    }

    /// No published target identity exists before the migration commits.
    /// Source provenance can reenter the private result at its original rank;
    /// physical slot reuse still increments the physical generation.
    fn prepare_private_query_mixed1104(
        self: &Arc<Self>,
        target: RevisionId,
        removed: &[(StableRowHandle, Row)],
        updated: &[(StableRowHandle, Row, Row)],
        created: &[Row],
        births: &[StableRowHandle],
        frontier: usize,
        source_order: &RelationBaseWitness,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation);
        if births.windows(2).any(|h| h[0] >= h[1]) {
            return Err(invalid());
        }
        for (h, row) in removed
            .iter()
            .map(|(h, r)| (h, r))
            .chain(updated.iter().map(|(h, r, _)| (h, r)))
        {
            if !self.matches_raw_row1060(*h, row) {
                return Err(invalid());
            }
        }
        let occurrence = self
            .occurrence
            .advance_private_query_mixed1104(target, removed, updated, created, births, frontier)?
            .restore_source_birth_order1109(source_order, births)?;
        let mut locations = self.locations.clone();
        let mut physical = self.physical.clone();
        if !removed.is_empty() || !created.is_empty() {
            let ids = removed
                .iter()
                .map(|(h, _)| locations.remove(h).ok_or_else(invalid))
                .collect::<Result<Vec<_>, _>>()?;
            let mut ranked = Vec::with_capacity_in(births.len(), cfmd_allocator::NativeAllocation);
            for (index, &h) in births.iter().enumerate() {
                ranked.push((
                    occurrence
                        .logical_position_of_handle(h)
                        .ok_or_else(invalid)?,
                    h,
                    index,
                ));
            }
            let ordered_rows;
            let rows = if ranked.iter().map(|(rank, _, _)| *rank).is_sorted() {
                created
            } else {
                ranked.sort_unstable_by_key(|(rank, _, _)| *rank);
                ordered_rows = ranked
                    .iter()
                    .map(|(_, _, index)| created[*index].clone())
                    .collect::<Vec<_>>();
                &ordered_rows
            };
            let admission = physical.plan(&ids, rows)?;
            if admission.inserted().len() != births.len() {
                return Err(invalid());
            }
            for ((_, h, _), (id, _)) in ranked.iter().zip(admission.inserted()) {
                let h = *h;
                if locations.insert(h, *id).is_some() {
                    return Err(invalid());
                }
            }
            let predecessors = ranked
                .iter()
                .map(|(rank, _, _)| {
                    let rank = *rank;
                    rank.checked_sub(1)
                        .map(|p| {
                            occurrence
                                .occurrence_handle_at_position(p)
                                .and_then(|h| locations.get(&h).copied())
                                .ok_or_else(invalid)
                        })
                        .transpose()
                })
                .collect::<Result<Vec<_>, _>>()?;
            physical = physical.apply_private_query_order1104(admission, &predecessors)?;
        }
        if !updated.is_empty() {
            let replacements = updated
                .iter()
                .map(|(h, _, row)| Ok((*locations.get(h).ok_or_else(invalid)?, row.clone())))
                .collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
            physical = physical.replace_live_rows644(&replacements)?;
        }
        let successor = Arc::new(Self {
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            physical,
            occurrence,
            locations,
        });
        let count = self
            .occurrence
            .occurrence_count()
            .checked_sub(removed.len())
            .and_then(|n| n.checked_add(births.len()))
            .ok_or_else(invalid)?;
        if successor.locations.len() != count
            || successor.physical.live_count_for_snapshot() != count
            || successor.occurrence.occurrence_count() != count
            || successor.occurrence.next_occurrence_slot() != frontier
            || removed.iter().any(|(h, _)| {
                successor.locations.contains_key(h)
                    || successor.occurrence.contains_occurrence_handle1056(*h)
            })
        {
            return Err(invalid());
        }
        for (h, row) in updated
            .iter()
            .map(|(h, _, r)| (*h, r))
            .chain(births.iter().copied().zip(created))
        {
            if !successor.occurrence.contains_occurrence_handle1056(h)
                || !successor.matches_raw_row1060(h, row)
            {
                return Err(invalid());
            }
        }
        if std::env::var_os("CFMD_HISTORY1055_AUDIT").is_some() {
            successor.audit_source_leaf1056()?;
        }
        Ok(successor)
    }

    /// Exact source-bound proof for an unchanged relation carried to a new
    /// parent epoch. A semantic-content pointer alone is insufficient: the
    /// physical placement authority and stable-to-physical locator must agree.
    /// The certificate carries no alternative row/world representation.
    pub(crate) fn certifies_unchanged_epoch_lift_from(
        &self,
        source: &Self,
        target: RevisionId,
        context: &SemanticContext,
    ) -> bool {
        self.revision() == target
            && source.revision() < target
            && self.relation == source.relation
            && self.layout == source.layout
            && self.durable_layout_kind == source.durable_layout_kind
            && self.occurrence.semantic_context() == context
            && source.occurrence.semantic_context() == context
            && self
                .occurrence
                .certifies_unchanged_content_from(&source.occurrence)
            && self
                .physical
                .shares_immutable_physical_authority(&source.physical)
            && self.locations == source.locations
    }

    pub(crate) fn shares_passthrough_content1118(&self, source: &Self) -> bool {
        self.relation == source.relation
            && self.layout == source.layout
            && self.durable_layout_kind == source.durable_layout_kind
            && self
                .occurrence
                .shares_passthrough_content1118(&source.occurrence)
            && self
                .physical
                .shares_immutable_physical_authority(&source.physical)
            && self.locations.shares_root_with(&source.locations)
    }

    /// Identity of the stable handle order/frontier, independent of Γ keys.
    pub(crate) fn shares_lineage_order1098(&self, source: &Self) -> bool {
        self.occurrence.next_occurrence_slot() == source.occurrence.next_occurrence_slot()
            && self.occurrence.occurrence_count() == source.occurrence.occurrence_count()
            && (self.occurrence.shares_handle_order1098(&source.occurrence)
                || (self
                    .physical
                    .shares_immutable_physical_authority(&source.physical)
                    && self.locations.shares_root_with(&source.locations)))
    }

    /// Identity transition within the same pinned Γ epoch. Unchanged
    /// occurrence support and physical pages are persistent shared roots;
    /// only source-bound revision admission is renewed for the target pin.
    /// No physical planner, page encoder or empty-delta B1 advance is run.
    fn prepare_unchanged_revision(
        self: &Arc<Self>,
        target: RevisionId,
        target_context: &SemanticContext,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        let occurrence = self
            .occurrence
            .identity_lift_unchanged_revision(target, target_context)?;
        let successor = Arc::new(Self {
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            physical: self.physical.clone(),
            occurrence,
            locations: self.locations.clone(),
        });
        if !successor.certifies_unchanged_epoch_lift_from(self, target, target_context) {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        Ok(DirectRelationCandidate {
            source: Arc::clone(self),
            successor,
            removed_handles: Vec::new(),
            inserted_handles: Vec::new(),
            updated_handles: Vec::new(),
            update_advance648: None,
            mixed_advance653: None,
            carrier: OnceLock::new(),
        })
    }

    /// Reconfigure one physical chunk without rebuilding semantic witnesses,
    /// without changing logical revision ID, and without a second physical root.
    /// The result still requires exact-source publication via `DirectRelationCell`.
    pub fn prepare_reencoding(
        self: &Arc<Self>,
        chunk_index: usize,
        encoding: DirectChunkEncoding,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        let physical = self
            .physical
            .reencode_chunk(chunk_index, encoding.codec())
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let successor = Self {
            relation: self.relation,
            layout: self.layout,
            durable_layout_kind: self.durable_layout_kind,
            physical,
            occurrence: self.occurrence.clone(),
            locations: self.locations.clone(),
        }
        .seal_source_leaf1056()?;
        Ok(DirectRelationCandidate {
            source: Arc::clone(self),
            successor,
            removed_handles: Vec::new(),
            inserted_handles: Vec::new(),
            updated_handles: Vec::new(),
            update_advance648: None,
            mixed_advance653: None,
            carrier: OnceLock::new(),
        })
    }

    /// Compute exactly one B1 receipt when the caller has not already derived it.
    pub fn prepare(
        self: &Arc<Self>,
        target: RevisionId,
        delta: &RelationDelta,
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        let receipt = self
            .occurrence
            .advance_batched_source_native(target, delta, registry)?;
        self.prepare_from_receipt(delta, &receipt, target)
    }
}

/// A bounded, source-bound immutable physical page rewrite produced by the
/// existing single physical owner. This is a page transition witness, not a
/// durable CommittedRoot: Γ/history and WAL receipt authentication remain gates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectPhysicalPageRewrite119 {
    pub relation: SemanticId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub page_index: usize,
    pub source_digest: Option<[u8; 32]>,
    pub target_digest: [u8; 32],
    pub target_page: Vec<u8>,
}

impl DirectPhysicalPageRewrite119 {
    pub fn verify_target_bytes(&self) -> Result<(), PhysicalExecutionError> {
        use sha2::{Digest, Sha256};
        if self.source_revision > self.target_revision
            || Sha256::digest(&self.target_page).as_slice() != self.target_digest
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectPhysicalRootMetadataRewrite120 {
    pub relation: SemanticId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub source_digest: [u8; 32],
    pub target_digest: [u8; 32],
    pub target_metadata: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectPhysicalFreePageRewrite120 {
    pub relation: SemanticId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub page_index: usize,
    pub source_digest: Option<[u8; 32]>,
    pub target_digest: Option<[u8; 32]>,
    pub target_page: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectPhysicalTransitionWitness120 {
    pub metadata: Option<DirectPhysicalRootMetadataRewrite120>,
    pub free_pages: Vec<DirectPhysicalFreePageRewrite120>,
    pub pages: Vec<DirectPhysicalPageRewrite119>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectPhysicalAuthenticatedTransition121 {
    pub relation: SemanticId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub source_page_root: [u8; 32],
    pub target_page_root: [u8; 32],
    pub transition_digest: [u8; 32],
    pub physical: DirectPhysicalTransitionWitness120,
}

/// One relation's authenticated occurrence edits against a pinned root.
/// Absent/old/new is represented by exact source handles and rows; Update
/// retains a handle rather than representing a Delete followed by Create.
/// The issuer validates all edits before producing one candidate root.
#[derive(Debug, Clone, Copy)]
pub enum SourceIssuedRelationEdits647<'a> {
    CertifiedDelta {
        delta: &'a RelationDelta,
        receipt: &'a RelationBaseDeltaAdvance,
    },
    ExactDelta {
        delta: &'a RelationDelta,
        removed: &'a [StableRowHandle],
    },
    SameHandleUpdates {
        updates: &'a [(StableRowHandle, Row, Row)],
    },
    MixedExact {
        removed: &'a [(StableRowHandle, Row)],
        updated: &'a [(StableRowHandle, Row, Row)],
        created: &'a [Row],
    },
}

/// Owned exact edits for the read-only, source-bound finite Carrier issuer.
/// Handles identify occurrences; old values are checked against pinned B1.
#[derive(Debug, Clone)]
pub struct SourceIssuedFiniteRelationEdit657 {
    pub relation: SemanticId,
    pub removed: Vec<(StableRowHandle, Row)>,
    pub updated: Vec<(StableRowHandle, Row, Row)>,
    pub created: Vec<Row>,
}

/// Prepared immutable physical+B2 successor with an exact Carrier effect.
/// Not a certificate for arbitrary materializations, history or durability.
#[derive(Debug)]
pub struct DirectRelationCandidate {
    source: Arc<DirectRelationRoot>,
    successor: Arc<DirectRelationRoot>,
    removed_handles: Vec<StableRowHandle>,
    inserted_handles: Vec<StableRowHandle>,
    updated_handles: Vec<StableRowHandle>,
    update_advance648: Option<kernel_query::RelationBaseUpdateAdvance644>,
    mixed_advance653: Option<kernel_query::RelationBaseMixedAdvance652>,
    carrier: OnceLock<CarrierCommitEffect>,
}

/// Source-pinned same-handle replacement candidate; not a second publisher.
#[derive(Debug)]
pub struct DirectRelationUpdateCandidate644 {
    source: Arc<DirectRelationRoot>,
    successor: Arc<DirectRelationRoot>,
    updates: Vec<(StableRowHandle, Row, Row)>,
    issued: kernel_query::RelationBaseUpdateAdvance644,
    carrier: OnceLock<CarrierCommitEffect>,
}

impl DirectRelationUpdateCandidate644 {
    fn into_root_relation_candidate646(self) -> DirectRelationCandidate {
        DirectRelationCandidate {
            source: self.source,
            successor: self.successor,
            removed_handles: Vec::new(),
            inserted_handles: Vec::new(),
            updated_handles: self
                .updates
                .into_iter()
                .map(|(handle, _, _)| handle)
                .collect(),
            update_advance648: Some(self.issued),
            mixed_advance653: None,
            carrier: OnceLock::new(),
        }
    }

    #[must_use]
    pub fn successor(&self) -> &Arc<DirectRelationRoot> {
        &self.successor
    }

    #[must_use]
    pub fn carrier(&self) -> &CarrierCommitEffect {
        self.carrier.get_or_init(|| {
            let relation = self.source.relation;
            let owner = kernel_model::CarrierOwner::Relation(relation);
            let mutations = self
                .updates
                .iter()
                .map(|(handle, old, new)| CarrierMutation::Update {
                    source: SourceOccurrenceHandle::new(self.source.revision(), owner, *handle),
                    old: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        relation,
                        Arc::new(old.clone()),
                        self.source.revision(),
                        *handle,
                        Arc::from([]),
                    )),
                    new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        relation,
                        Arc::new(new.clone()),
                        self.successor.revision(),
                        *handle,
                        Arc::from([]),
                    )),
                })
                .collect::<Vec<_>>();
            CarrierCommitEffect::new(self.source.revision(), self.successor.revision(), mutations)
        })
    }
}

impl DirectRelationCandidate {
    pub fn authenticated_physical_transition121(
        &self,
    ) -> Result<DirectPhysicalAuthenticatedTransition121, PhysicalExecutionError> {
        use sha2::{Digest, Sha256};
        let source_page_root = self.source.physical.page_root_digest121();
        let target_page_root = self.successor.physical.page_root_digest121();
        let mut hasher = Sha256::new();
        hasher.update(b"CFMD/authenticated-physical-transition/121");
        hasher.update(self.source.relation.raw().to_le_bytes());
        hasher.update(self.source.revision().raw().to_le_bytes());
        hasher.update(self.successor.revision().raw().to_le_bytes());
        hasher.update(source_page_root);
        hasher.update(target_page_root);
        Ok(DirectPhysicalAuthenticatedTransition121 {
            relation: self.source.relation,
            source_revision: self.source.revision(),
            target_revision: self.successor.revision(),
            source_page_root,
            target_page_root,
            transition_digest: hasher.finalize().into(),
            physical: self.physical_transition_witness120()?,
        })
    }

    pub fn verify_authenticated_physical_transition121(
        &self,
        untrusted: &DirectPhysicalAuthenticatedTransition121,
    ) -> Result<(), PhysicalExecutionError> {
        self.verify_physical_transition_witness120(&untrusted.physical)?;
        if *untrusted != self.authenticated_physical_transition121()? {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        Ok(())
    }

    /// Preserve the source-native page frontier from the same physical Apply.
    /// No index, second rows or independent page writer is allocated. The
    /// caller must still bind these bytes to a complete authenticated COMMIT.
    pub fn physical_page_rewrites119(
        &self,
    ) -> Result<Vec<DirectPhysicalPageRewrite119>, PhysicalExecutionError> {
        use sha2::{Digest, Sha256};
        let mut pages = Vec::new();
        for &index in self.successor.physical.committed_chunk_frontier119() {
            let target_page = self
                .successor
                .physical
                .chunk_page_bytes119(index)?
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let source_digest = self
                .source
                .physical
                .chunk_page_bytes119(index)?
                .map(|bytes| Sha256::digest(&bytes).into());
            let result = DirectPhysicalPageRewrite119 {
                relation: self.source.relation,
                source_revision: self.source.revision(),
                target_revision: self.successor.revision(),
                page_index: index,
                source_digest,
                target_digest: Sha256::digest(&target_page).into(),
                target_page,
            };
            result.verify_target_bytes()?;
            pages.push(result);
        }
        pages.sort_by_key(|page| page.page_index);
        if pages
            .windows(2)
            .any(|pair| pair[0].page_index == pair[1].page_index)
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(pages)
    }

    /// Untrusted page receipts never become authority merely because their
    /// digests are internally consistent. Bind the complete changed frontier,
    /// its source page identity, target revision and exact target bytes to
    /// this one already-certified physical Apply.
    pub fn verify_physical_page_rewrites119(
        &self,
        untrusted: &[DirectPhysicalPageRewrite119],
    ) -> Result<(), PhysicalExecutionError> {
        let expected = self.physical_page_rewrites119()?;
        if untrusted != expected.as_slice() {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        Ok(())
    }

    pub fn physical_transition_witness120(
        &self,
    ) -> Result<DirectPhysicalTransitionWitness120, PhysicalExecutionError> {
        use sha2::{Digest, Sha256};
        let metadata = if self
            .source
            .physical
            .root_metadata_eq1083(&self.successor.physical)
        {
            None
        } else {
            let source = self.source.physical.root_metadata_bytes120()?;
            let target = self.successor.physical.root_metadata_bytes120()?;
            Some(DirectPhysicalRootMetadataRewrite120 {
                relation: self.source.relation,
                source_revision: self.source.revision(),
                target_revision: self.successor.revision(),
                source_digest: Sha256::digest(&source).into(),
                target_digest: Sha256::digest(&target).into(),
                target_metadata: target,
            })
        };
        let source_free_len = self.source.physical.free_len120();
        let target_free_len = self.successor.physical.free_len120();
        let mut free_pages = Vec::new();
        if source_free_len != target_free_len {
            let first = source_free_len.min(target_free_len) / 32;
            let end = source_free_len.max(target_free_len).div_ceil(32);
            for page_index in first..end {
                let source_page = self.source.physical.free_page_bytes120(page_index)?;
                let target_page = self.successor.physical.free_page_bytes120(page_index)?;
                free_pages.push(DirectPhysicalFreePageRewrite120 {
                    relation: self.source.relation,
                    source_revision: self.source.revision(),
                    target_revision: self.successor.revision(),
                    page_index,
                    source_digest: source_page
                        .as_ref()
                        .map(|bytes| Sha256::digest(bytes).into()),
                    target_digest: target_page
                        .as_ref()
                        .map(|bytes| Sha256::digest(bytes).into()),
                    target_page,
                });
            }
        }
        Ok(DirectPhysicalTransitionWitness120 {
            metadata,
            free_pages,
            pages: self.physical_page_rewrites119()?,
        })
    }

    pub fn verify_physical_transition_witness120(
        &self,
        untrusted: &DirectPhysicalTransitionWitness120,
    ) -> Result<(), PhysicalExecutionError> {
        if *untrusted != self.physical_transition_witness120()? {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        Ok(())
    }

    /// Only touched rows: exact physical IDs and payloads from already
    /// certified source/successor. Cost is O(|delta|), not O(relation size).
    fn physical_delta165(
        &self,
    ) -> Result<crate::physical_delta::PhysicalRelationDelta, PhysicalExecutionError> {
        let relation = self.source.relation;
        let removed = self
            .removed_handles
            .iter()
            .chain(self.updated_handles.iter())
            .map(|&handle| {
                Ok((
                    self.source.physical_id(handle).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                    )?,
                    self.source.row(handle).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                    )?,
                ))
            })
            .collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        let inserted = self
            .inserted_handles
            .iter()
            .chain(self.updated_handles.iter())
            .map(|&handle| {
                Ok((
                    self.successor.physical_id(handle).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                    )?,
                    self.successor.row(handle).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                    )?,
                ))
            })
            .collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        Ok(crate::physical_delta::PhysicalRelationDelta { removed, inserted })
    }
    #[must_use]
    pub fn successor(&self) -> &Arc<DirectRelationRoot> {
        &self.successor
    }
    #[must_use]
    pub fn carrier(&self) -> &CarrierCommitEffect {
        self.carrier.get_or_init(|| {
            let mut mutations =
                Vec::with_capacity(self.removed_handles.len() + self.inserted_handles.len());
            for &handle in &self.removed_handles {
                let row = self
                    .source
                    .row(handle)
                    .expect("certified source removal must retain its row");
                mutations.push(CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(
                        self.source.revision(),
                        kernel_model::CarrierOwner::Relation(self.source.relation),
                        handle,
                    ),
                    old: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        self.source.relation,
                        Arc::new(row),
                        self.source.revision(),
                        handle,
                        Arc::from([]),
                    )),
                });
            }
            for &handle in &self.inserted_handles {
                let row = self
                    .successor
                    .row(handle)
                    .expect("certified target insertion must retain its row");
                mutations.push(CarrierMutation::Create {
                    new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        self.source.relation,
                        Arc::new(row),
                        self.successor.revision(),
                        handle,
                        Arc::from([]),
                    )),
                });
            }
            for &handle in &self.updated_handles {
                let old = self
                    .source
                    .row(handle)
                    .expect("source-issued update retains the original occurrence");
                let new = self
                    .successor
                    .row(handle)
                    .expect("source-issued update retains the target occurrence");
                let owner = kernel_model::CarrierOwner::Relation(self.source.relation);
                mutations.push(CarrierMutation::Update {
                    source: SourceOccurrenceHandle::new(self.source.revision(), owner, handle),
                    old: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        self.source.relation,
                        Arc::new(old),
                        self.source.revision(),
                        handle,
                        Arc::from([]),
                    )),
                    new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        self.source.relation,
                        Arc::new(new),
                        self.successor.revision(),
                        handle,
                        Arc::from([]),
                    )),
                });
            }
            CarrierCommitEffect::new(self.source.revision(), self.successor.revision(), mutations)
        })
    }

    fn i64_events(
        &self,
        side: usize,
        column: usize,
    ) -> Result<Vec<(usize, StableRowHandle, i64, bool)>, PhysicalExecutionError> {
        let mut events =
            Vec::with_capacity(self.removed_handles.len() + self.inserted_handles.len());
        for &handle in &self.removed_handles {
            let value = self.source.i64_at(handle, column).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(self.source.relation),
            )?;
            events.push((side, handle, value, false));
        }
        for &handle in &self.inserted_handles {
            let value = self.successor.i64_at(handle, column).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(self.source.relation),
            )?;
            events.push((side, handle, value, true));
        }
        Ok(events)
    }
}

/// A single atomic owner for a physical/B2 lineage. Readers retain immutable
/// roots; publication is exact-source CAS, including sibling branches.
#[derive(Debug)]
pub struct DirectRelationCell {
    current: RwLock<Arc<DirectRelationRoot>>,
}

impl DirectRelationCell {
    #[must_use]
    pub fn new(root: Arc<DirectRelationRoot>) -> Self {
        Self {
            current: RwLock::new(root),
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> Arc<DirectRelationRoot> {
        Arc::clone(
            &self
                .current
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// Atomically publishes only the candidate computed from the live root.
    pub fn publish(
        &self,
        candidate: DirectRelationCandidate,
    ) -> Result<Arc<DirectRelationRoot>, PhysicalExecutionError> {
        let mut current = self
            .current
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        if !Arc::ptr_eq(&current, &candidate.source) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        *current = Arc::clone(&candidate.successor);
        Ok(candidate.successor)
    }
}

/// Complete direct physical authority for a dynamic set of relations.
///
/// This is one immutable source-bound successor, never a parallel `PhysicalStore`.
/// Changed leaves advance to the new epoch; unchanged leaves retain their
/// immutable source identity. Only a source-certified root can admit their
/// older birth stamps, and consumers must use root-relative epoch admission.
#[derive(Debug)]
pub struct DirectRelationSetRoot {
    revision: RevisionId,
    epoch_admission329: RootEpochAdmission329,
    context: Arc<SemanticContext>,
    relations: PersistentOrdMap<SemanticId, Arc<DirectRelationRoot>>,
    // Same canonical I64 index type as the native store; physical payload stays
    // exclusively in the direct relation roots, never in an InstalledRelation.
    i64_indexes: PersistentOrdMap<I64IndexBinding, Arc<MaterializedI64IndexState>>,
    quotient_factors:
        PersistentOrdMap<SemanticIndexBinding, Arc<MaterializedSemanticQuotientFactorState>>,
    semantic_statistics:
        PersistentOrdMap<SemanticIndexBinding, Arc<MaterializedSemanticStatisticsState>>,
    // Exact manual/advisor provenance for the indexes transferred to direct.
    // Source-authoritative; no second physical payload or catalog is retained.
    advisor_managed: PersistentOrdSet<UnifiedArtifactId>,
    semantic_encoding169: Option<Arc<DirectSemanticEncodedAuthority169>>,
    observable_atoms170:
        PersistentOrdMap<SemanticIndexBinding, Arc<MaterializedObservableAtomState>>,
    // Internal exact full-row occurrence accelerator: same native SAMF type.
    row_occurrence_atoms171:
        PersistentOrdMap<(SemanticId, crate::LayoutId), Arc<MaterializedObservableAtomState>>,
    // Native QCN supports depend on several direct physical leaves; no second row store.
    quotient_supports172: PersistentOrdMap<
        SemanticQuotientSupportBinding,
        Arc<MaterializedSemanticQuotientSupportState>,
    >,
}

/// Source-issued admission records how an immutable catalog obtained its epoch.
/// No separate row, Γ directory or predecessor-root chain is retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RootEpochAdmission329 {
    ExactLeafEpoch,
    SparseCertified { inherited_before: RevisionId },
}

/// Structured direct physical checkpoint for one coherent multi-relation root.
/// This remains in-memory; durability byte encoding is a separate, open gate.
#[derive(Debug, Clone)]
pub(crate) struct DirectRelationSetCheckpoint158 {
    revision: RevisionId,
    epoch_admission329: RootEpochAdmission329,
    source_witnesses647: PersistentOrdMap<SemanticId, RelationBaseWitness>,
    context: Arc<SemanticContext>,
    relations: Vec<(SemanticId, DirectRelationCheckpoint121)>,
    i64_index_bindings: Vec<I64IndexBinding>,
    quotient_factor_bindings: Vec<SemanticIndexBinding>,
    semantic_statistics_bindings: Vec<SemanticIndexBinding>,
    advisor_managed: Vec<UnifiedArtifactId>,
    semantic_encoding169: Option<Arc<DirectSemanticEncodedAuthority169>>,
    observable_bindings170: Vec<SemanticIndexBinding>,
    row_occurrence_bindings171: Vec<SemanticIndexBinding>,
    quotient_support_bindings172: Vec<SemanticQuotientSupportBinding>,
}

/// Proof issued while the sparse source-linked catalog is lifted into the
/// compatibility publication image. No second Γ/physical root is retained.
///
/// Every untouched relation has already been checked against the exact source
/// Arc, immutable Γ content, physical authority and stable→physical locators;
/// a caller must not repeat that O(S) certification at P09 handoff.
#[derive(Debug, Clone, Copy)]
struct UnchangedEpochProof323 {
    source_epoch: RevisionId,
    target_epoch: RevisionId,
    total_relations: usize,
    unchanged_relations: usize,
}

/// Non-retained admission issued by the physical P09 producer. The weak
/// successor identity and shared COW layout root bind P16 to the exact
/// in-process source contract. This is not a durable layout certificate.
#[derive(Debug, Clone)]
pub(crate) struct RootIssuedP16Admission338 {
    source_epoch: RevisionId,
    target_epoch: RevisionId,
    successor: std::sync::Weak<DirectRelationSetRoot>,
    expected_layouts: PersistentOrdMap<SemanticId, LayoutBinding>,
    source_semantic: kernel_semantics::SchemaBinding,
    target_semantic: Option<kernel_semantics::SchemaBinding>,
}

impl PartialEq for RootIssuedP16Admission338 {
    fn eq(&self, other: &Self) -> bool {
        self.source_epoch == other.source_epoch
            && self.target_epoch == other.target_epoch
            && self.successor.ptr_eq(&other.successor)
            && self
                .expected_layouts
                .shares_root_with(&other.expected_layouts)
            && self.source_semantic.same_authority(&other.source_semantic)
            && match (&self.target_semantic, &other.target_semantic) {
                (Some(a), Some(b)) => a.same_authority(b),
                (None, None) => true,
                _ => false,
            }
    }
}

impl Eq for RootIssuedP16Admission338 {}

impl RootIssuedP16Admission338 {
    pub(crate) fn bind_semantic_target345(
        mut self,
        target: &kernel_semantics::SchemaBinding,
    ) -> Result<Self, PhysicalExecutionError> {
        if self.target_semantic.is_some() || self.source_semantic.context() != target.context() {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        self.target_semantic = Some(target.clone());
        Ok(self)
    }

    pub(crate) fn admit(
        &self,
        successor: &Arc<DirectRelationSetRoot>,
        source_epoch: RevisionId,
        target_epoch: RevisionId,
        expected_layouts: &PersistentOrdMap<SemanticId, LayoutBinding>,
        semantic: &kernel_semantics::SchemaBinding,
    ) -> Result<(), PhysicalExecutionError> {
        let issued = self
            .successor
            .upgrade()
            .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
        if !Arc::ptr_eq(&issued, successor)
            || self.source_epoch != source_epoch
            || self.target_epoch != target_epoch
            || successor.revision != target_epoch
            || !self.expected_layouts.shares_root_with(expected_layouts)
            || self
                .target_semantic
                .as_ref()
                .is_none_or(|issued| !issued.same_authority(semantic))
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        Ok(())
    }
}

/// Prepared successor of one *whole* multi-relation direct root.
#[derive(Debug)]
pub struct DirectRelationSetCandidate {
    source: Arc<DirectRelationSetRoot>,
    successor: Arc<DirectRelationSetRoot>,
    // A transient proof for touched relations, minted by the unique physical
    // Apply. It owns no independent locator map or physical payload world.
    changed_relations: std::collections::BTreeMap<SemanticId, DirectRelationCandidate>,
    unchanged_epoch_proof323: UnchangedEpochProof323,
}

impl DirectRelationSetCandidate {
    /// The one source-issued Carrier effect for an already prepared whole-root
    /// P09 candidate. No value-delta reissuance or parallel row owner exists.
    pub(crate) fn source_carrier_effect652(
        &self,
    ) -> Result<CarrierCommitEffect, PhysicalExecutionError> {
        if self.changed_relations.iter().any(|(&relation, candidate)| {
            !self
                .source
                .relation(relation)
                .is_some_and(|leaf| Arc::ptr_eq(leaf, &candidate.source))
                || !self
                    .source
                    .admits_leaf_epoch329(candidate.source.revision())
                || candidate.successor.revision() != self.successor.revision
        }) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let mutations: Vec<CarrierMutation> = self
            .changed_relations
            .values()
            .flat_map(|candidate| {
                candidate
                    .carrier()
                    .mutations()
                    .iter()
                    .map(|mutation| match mutation {
                        CarrierMutation::Create { .. } => mutation.clone(),
                        CarrierMutation::Delete { source, old } => CarrierMutation::Delete {
                            source: SourceOccurrenceHandle::new(
                                self.source.revision,
                                source.owner,
                                source.occurrence,
                            ),
                            old: Arc::clone(old),
                        },
                        CarrierMutation::Update { source, old, new } => CarrierMutation::Update {
                            source: SourceOccurrenceHandle::new(
                                self.source.revision,
                                source.owner,
                                source.occurrence,
                            ),
                            old: Arc::clone(old),
                            new: Arc::clone(new),
                        },
                    })
            })
            .collect();
        Ok(CarrierCommitEffect::new(
            self.source.revision,
            self.successor.revision,
            mutations,
        ))
    }

    /// Project the source-issued P09 same-handle successor to maintained
    /// signed deltas. Both old/new row bytes and physical IDs are checked
    /// against the same immutable roots before constructing B1 evidence.
    /// This is a preparation receipt, never a second publication path.
    pub(crate) fn source_issued_storage_updates648(
        &self,
        registry: &SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<
        std::collections::BTreeMap<SemanticId, kernel_query::StorageResolvedRelationDelta>,
        PhysicalExecutionError,
    > {
        if self.source.revision >= self.successor.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut resolved = std::collections::BTreeMap::new();
        for (&relation, candidate) in &self.changed_relations {
            if !candidate.removed_handles.is_empty()
                || !candidate.inserted_handles.is_empty()
                || candidate.updated_handles.is_empty()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let exact_source = self.source.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let exact_target = self.successor.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            if !Arc::ptr_eq(&candidate.source, exact_source)
                || !Arc::ptr_eq(&candidate.successor, exact_target)
            {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
            let updates = candidate
                .updated_handles
                .iter()
                .map(|&handle| {
                    if candidate.source.physical_id(handle)
                        != candidate.successor.physical_id(handle)
                    {
                        return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                            relation,
                        ));
                    }
                    Ok((
                        handle,
                        candidate.source.row(handle).ok_or(
                            PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                        )?,
                        candidate.successor.row(handle).ok_or(
                            PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                        )?,
                    ))
                })
                .collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
            let issued = candidate.update_advance648.as_ref().ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
            )?;
            let admitted = candidate.source.occurrence();
            if !issued.certifies_transition(admitted, self.successor.revision, &updates)
                || !issued
                    .successor()
                    .certifies_source_authority647(candidate.successor.occurrence())
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            resolved.insert(
                relation,
                kernel_query::StorageResolvedRelationDelta::from_source_update_advance648(
                    relation,
                    admitted,
                    self.successor.revision,
                    issued,
                    self.source.semantic_context(),
                    registry,
                    binding,
                )?,
            );
        }
        Ok(resolved)
    }

    /// Read only the already-issued B1/Physical mixed candidate and its signed
    /// maintained delta; never select identities from value multiplicities.
    pub(crate) fn source_issued_storage_mixed653(
        &self,
        registry: &SemanticRegistry,
        binding: Option<&kernel_semantics::SchemaBinding>,
    ) -> Result<
        std::collections::BTreeMap<SemanticId, kernel_query::StorageResolvedRelationDelta>,
        PhysicalExecutionError,
    > {
        let mut resolved = std::collections::BTreeMap::new();
        if self.source.revision >= self.successor.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for (&relation, candidate) in &self.changed_relations {
            let issued = candidate
                .mixed_advance653
                .as_ref()
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let source = self.source.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let source_b1 = self
                .source
                .pin_relation_epoch307(relation)?
                .admitted_b1_source330()?;
            let successor = self.successor.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            if !Arc::ptr_eq(source, &candidate.source)
                || !Arc::ptr_eq(successor, &candidate.successor)
                || !self.source.admits_leaf_epoch329(source.revision())
                || successor.revision() != self.successor.revision
                || !issued.certifies_transition(
                    &source_b1,
                    successor.revision(),
                    issued.removed(),
                    issued.updated(),
                    issued.created(),
                )
                || !issued
                    .successor()
                    .certifies_source_authority647(successor.occurrence())
                || candidate.removed_handles
                    != issued
                        .removed()
                        .iter()
                        .map(|(handle, _)| *handle)
                        .collect::<Vec<_>>()
                || candidate.updated_handles
                    != issued
                        .updated()
                        .iter()
                        .map(|(handle, _, _)| *handle)
                        .collect::<Vec<_>>()
                || candidate.inserted_handles != issued.created_handles()
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            for (handle, old) in issued.removed() {
                if source.row(*handle).as_deref() != Some(old.as_slice())
                    || successor.row(*handle).is_some()
                {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        relation,
                    ));
                }
            }
            for (handle, old, new) in issued.updated() {
                if source.row(*handle).as_deref() != Some(old.as_slice())
                    || successor.row(*handle).as_deref() != Some(new.as_slice())
                    || source.physical_id(*handle) != successor.physical_id(*handle)
                {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        relation,
                    ));
                }
            }
            for (&handle, new) in issued.created_handles().iter().zip(issued.created()) {
                if source.row(handle).is_some()
                    || successor.row(handle).as_deref() != Some(new.as_slice())
                {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        relation,
                    ));
                }
            }
            resolved.insert(
                relation,
                kernel_query::StorageResolvedRelationDelta::from_source_mixed_advance653(
                    relation,
                    &source_b1,
                    self.successor.revision,
                    issued,
                    self.source.semantic_context(),
                    registry,
                    binding,
                )?,
            );
        }
        Ok(resolved)
    }

    /// Exact-source admission for the already-certified identity frontier.
    /// Neither the source pointer nor the target revision can be substituted.
    /// Semantic/casual/materialization certification remains downstream.
    pub(crate) fn certify_unchanged_epoch323(
        &self,
        expected_source: &Arc<DirectRelationSetRoot>,
        expected_target: RevisionId,
    ) -> Result<(), PhysicalExecutionError> {
        let proof = self.unchanged_epoch_proof323;
        if !Arc::ptr_eq(&self.source, expected_source)
            || proof.source_epoch != expected_source.revision
            || proof.target_epoch != expected_target
            || proof.target_epoch != self.successor.revision
            || proof.total_relations != self.source.relation_count()
            || proof.total_relations != self.successor.relation_count()
            || proof
                .unchanged_relations
                .checked_add(self.changed_relations.len())
                != Some(proof.total_relations)
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        Ok(())
    }

    /// Issue only after exact source admission. The immutable candidate root
    /// carries inherited Γ/physical leaves, so P16 needs no second O(S) scan.
    pub(crate) fn issue_p16_admission338(
        &self,
        source: &Arc<DirectRelationSetRoot>,
        target: RevisionId,
        expected_layouts: &PersistentOrdMap<SemanticId, LayoutBinding>,
        source_semantic: &kernel_semantics::SchemaBinding,
    ) -> Result<RootIssuedP16Admission338, PhysicalExecutionError> {
        self.certify_unchanged_epoch323(source, target)?;
        if self.source.semantic_context() != self.successor.semantic_context()
            || source_semantic.context() != self.source.semantic_context()
        {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        Ok(RootIssuedP16Admission338 {
            source_epoch: source.revision(),
            target_epoch: target,
            successor: Arc::downgrade(&self.successor),
            expected_layouts: expected_layouts.clone(),
            source_semantic: source_semantic.clone(),
            target_semantic: None,
        })
    }

    #[must_use]
    pub fn successor(&self) -> &Arc<DirectRelationSetRoot> {
        &self.successor
    }

    /// Extract changed bytes from the same source-bound Apply that constructed
    /// the successor locators. No independent locator transition is replayed.
    pub(crate) fn physical_changes181(
        &self,
        changes: &[(SemanticId, &RelationDelta, &RelationBaseDeltaAdvance)],
    ) -> Result<
        std::collections::BTreeMap<SemanticId, crate::physical_delta::PhysicalRelationDelta>,
        PhysicalExecutionError,
    > {
        if self.source.semantic_context() != self.successor.semantic_context()
            || self.source.revision >= self.successor.revision
            || self.source.relation_count() != self.successor.relation_count()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut physical_changes = std::collections::BTreeMap::new();
        for &(relation, delta, receipt) in changes {
            let source = self.source.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let successor = self.successor.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let admitted_source = self
                .source
                .pin_relation_epoch307(relation)?
                .admitted_b1_source330()?;
            if source.layout() != successor.layout()
                || !receipt.certifies_transition(&admitted_source, self.successor.revision, delta)
                || !successor
                    .occurrence()
                    .certifies_same_base(receipt.successor())
                || physical_changes.contains_key(&relation)
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            let change = match self.changed_relations.get(&relation) {
                Some(producer) => {
                    if !Arc::ptr_eq(&producer.source, source)
                        || !Arc::ptr_eq(&producer.successor, successor)
                        || producer.removed_handles != receipt.removed_handles()
                        || producer.inserted_handles != receipt.inserted_handles()
                    {
                        return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                            relation,
                        ));
                    }
                    producer.physical_delta165()?
                }
                None if receipt.removed_handles().is_empty()
                    && receipt.inserted_handles().is_empty() =>
                {
                    crate::physical_delta::PhysicalRelationDelta {
                        removed: Vec::new(),
                        inserted: Vec::new(),
                    }
                }
                None => {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        relation,
                    ));
                }
            };
            physical_changes.insert(relation, change);
        }
        Ok(physical_changes)
    }

    /// P09 producer certificate: the exact physical generation edits belong
    /// to this source and this target. The immutable successor locator map was
    /// constructed *once*, inside DirectRelationRoot::prepare_from_receipt.
    /// Checking the producer's changed frontier is sufficient here; replaying
    /// that frontier into another PersistentOrdMap would create a second owner.
    pub(crate) fn certify_source_bound_locations302(
        &self,
        expected_source: &Arc<DirectRelationSetRoot>,
        relation: SemanticId,
        receipt: &RelationBaseDeltaAdvance,
        effect: &crate::physical_delta::PhysicalRelationDelta,
    ) -> Result<(), PhysicalExecutionError> {
        if !Arc::ptr_eq(&self.source, expected_source) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let source = self.source.relation(relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        let target = self.successor.relation(relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
        )?;
        if !target.occurrence().certifies_same_base(receipt.successor())
            || receipt.removed_handles().len() != effect.removed.len()
            || receipt.inserted_handles().len() != effect.inserted.len()
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        match self.changed_relations.get(&relation) {
            Some(producer) => {
                if !Arc::ptr_eq(&producer.source, source)
                    || !Arc::ptr_eq(&producer.successor, target)
                    || producer.removed_handles != receipt.removed_handles()
                    || producer.inserted_handles != receipt.inserted_handles()
                {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        relation,
                    ));
                }
            }
            None if receipt.removed_handles().is_empty()
                && receipt.inserted_handles().is_empty() => {}
            None => {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
        }
        if receipt
            .removed_handles()
            .iter()
            .zip(&effect.removed)
            .any(|(&handle, (id, _))| source.physical_id(handle) != Some(*id))
            || receipt
                .inserted_handles()
                .iter()
                .zip(&effect.inserted)
                .any(|(&handle, (id, _))| target.physical_id(handle) != Some(*id))
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        Ok(())
    }

    /// Source-certified maintained-query effects from the SAME direct successor.
    pub(crate) fn storage_resolved_changes163(
        &self,
        changes: &[(SemanticId, &RelationDelta, &RelationBaseDeltaAdvance)],
        registry: &SemanticRegistry,
    ) -> Result<
        std::collections::BTreeMap<SemanticId, kernel_query::StorageResolvedRelationDelta>,
        PhysicalExecutionError,
    > {
        let physical = self.physical_changes181(changes)?;
        let mut resolved = std::collections::BTreeMap::new();
        for &(relation, delta, receipt) in changes {
            let source = self.source.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let effect = physical.get(&relation).ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
            )?;
            let removed_ids = effect.removed.iter().map(|(id, _)| *id).collect::<Vec<_>>();
            let admitted_source = self
                .source
                .pin_relation_epoch307(relation)?
                .admitted_b1_source330()?;
            let view = effect.resolved_with_source163(
                relation,
                delta,
                &admitted_source,
                receipt,
                &removed_ids,
                self.source.semantic_context(),
                registry,
                admitted_source.schema_binding(),
            )?;
            resolved.insert(relation, view);
        }
        Ok(resolved)
    }
}

impl PartialEq for DirectRelationSetRoot {
    fn eq(&self, other: &Self) -> bool {
        if std::ptr::eq(self, other) {
            return true;
        }
        if self.revision != other.revision
            || self.context != other.context
            || self.i64_indexes != other.i64_indexes
            || self.quotient_factors != other.quotient_factors
            || self.semantic_statistics != other.semantic_statistics
            || self.advisor_managed != other.advisor_managed
            || self.observable_atoms170 != other.observable_atoms170
            || self.row_occurrence_atoms171 != other.row_occurrence_atoms171
            || self.quotient_supports172 != other.quotient_supports172
            || self.relations.len() != other.relations.len()
        {
            return false;
        }
        match (&self.semantic_encoding169, &other.semantic_encoding169) {
            (Some(left), Some(right)) if !Arc::ptr_eq(left, right) => return false,
            (None, None) | (Some(_), Some(_)) => {}
            _ => return false,
        }
        self.relations.iter().all(|(relation, left)| {
            let Some(right) = other.relations.get(relation) else {
                return false;
            };
            left.relation == right.relation
                && left.layout == right.layout
                && left.durable_layout_kind == right.durable_layout_kind
                && left.occurrence == right.occurrence
                && left.locations == right.locations
                && left.physical.encode_checkpoint_frames1032().ok()
                    == right.physical.encode_checkpoint_frames1032().ok()
        })
    }
}

// Runtime locator parity compares only occurrence identity and generational
// mappings. The immutable physical bytes are compared by DirectRelationSetRoot.
impl PartialEq for DirectRelationRoot {
    fn eq(&self, other: &Self) -> bool {
        self.relation == other.relation
            && self.layout == other.layout
            && self.durable_layout_kind == other.durable_layout_kind
            && self.occurrence == other.occurrence
            && self.locations == other.locations
    }
}
impl Eq for DirectRelationRoot {}

impl Eq for DirectRelationSetRoot {}

impl DirectRelationSetRoot {
    pub(crate) fn try_compare_relation_owners1546<B>(
        &self,
        other: &Self,
        mut visit: impl FnMut(SemanticId) -> std::ops::ControlFlow<B>,
    ) -> std::ops::ControlFlow<B> {
        self.relations.try_compare_storage_changes1546(
            &other.relations,
            Arc::ptr_eq,
            |relation, _, _| visit(*relation),
        )
    }

    pub(crate) fn empty_runtime_catalog182(
        revision: RevisionId,
        context: &SemanticContext,
    ) -> Arc<Self> {
        Arc::new(Self {
            epoch_admission329: RootEpochAdmission329::ExactLeafEpoch,
            revision,
            context: Arc::new(context.clone()),
            relations: PersistentOrdMap::default(),
            i64_indexes: PersistentOrdMap::default(),
            quotient_factors: PersistentOrdMap::default(),
            semantic_statistics: PersistentOrdMap::default(),
            advisor_managed: PersistentOrdSet::default(),
            semantic_encoding169: None,
            observable_atoms170: PersistentOrdMap::default(),
            row_occurrence_atoms171: PersistentOrdMap::default(),
            quotient_supports172: PersistentOrdMap::default(),
        })
    }
}

#[derive(Clone)]
pub(crate) struct VerifiedRecoveryRoot327 {
    root: Arc<DirectRelationSetRoot>,
}

impl VerifiedRecoveryRoot327 {
    pub(crate) fn root(&self) -> &Arc<DirectRelationSetRoot> {
        &self.root
    }

    pub(crate) fn into_root(self) -> Arc<DirectRelationSetRoot> {
        self.root
    }

    /// Artifact-only enrichment of an independently verified Physical/B1 root.
    /// The exact relation leaf Arcs remain the source of occurrence identity.
    pub(crate) fn rebind_artifact_only580(
        self,
        enriched: Arc<DirectRelationSetRoot>,
    ) -> Result<Self, PhysicalExecutionError> {
        if self.root.revision != enriched.revision
            || self.root.context != enriched.context
            || self.root.relations.len() != enriched.relations.len()
            || self.root.relations.iter().any(|(relation, source)| {
                !enriched
                    .relations
                    .get(relation)
                    .is_some_and(|candidate| Arc::ptr_eq(source, candidate))
            })
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(Self { root: enriched })
    }

    #[cfg(test)]
    pub(crate) fn certify_existing_for_test(
        revision: &kernel_revision::Revision,
        root: Arc<DirectRelationSetRoot>,
        registry: &SemanticRegistry,
    ) -> Result<Self, PhysicalExecutionError> {
        root.certify_revision(revision, registry)?;
        Ok(Self { root })
    }
}

/// A physical checkpoint catalog built without semantic row materialization.
/// It is deliberately NOT a VerifiedRecoveryRoot327: the lineage proposal
/// is only a parsed checkpoint claim until the authenticated checkpoint stream
/// is checked against this exact physical candidate.
#[derive(Clone)]
pub(crate) struct ProvisionalRecoveryRoot378 {
    root: Arc<DirectRelationSetRoot>,
    epoch: RevisionId,
    context: SemanticContext,
}

/// Only issued by checkpoint-epoch admission after two checksum-framed
/// observations agree exactly and the second observation has been checked
/// against the independently recovered physical/B1 root.
pub(crate) struct AdmittedCheckpointLineage389 {
    root: Arc<DirectRelationSetRoot>,
    births: std::collections::BTreeMap<SemanticId, Vec<RevisionId>>,
    coordinates: std::collections::BTreeMap<
        (SemanticId, kernel_types::StableRowHandle),
        std::sync::Arc<[kernel_model::CarrierSemanticCoordinate]>,
    >,
}

impl AdmittedCheckpointLineage389 {
    /// Rebind an admitted checkpoint lineage to an artifact-only immutable root.
    /// Every B1 relation leaf must be the same Arc as the independently admitted
    /// source; neither Carrier births nor stable occurrence identities may move.
    pub(crate) fn rebind_artifact_only578(
        self,
        original: &Arc<DirectRelationSetRoot>,
        enriched: &Arc<DirectRelationSetRoot>,
    ) -> Result<Self, PhysicalExecutionError> {
        if !Arc::ptr_eq(&self.root, original)
            || original.revision != enriched.revision
            || original.context != enriched.context
            || original.relations.len() != enriched.relations.len()
            || original.relations.iter().any(|(relation, source)| {
                !enriched
                    .relations
                    .get(relation)
                    .is_some_and(|candidate| Arc::ptr_eq(source, candidate))
            })
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(Self {
            root: Arc::clone(enriched),
            births: self.births,
            coordinates: self.coordinates,
        })
    }
    pub(crate) fn admitted_births_for_root407(
        &self,
        expected: &Arc<DirectRelationSetRoot>,
    ) -> Result<&std::collections::BTreeMap<SemanticId, Vec<RevisionId>>, PhysicalExecutionError>
    {
        if !Arc::ptr_eq(&self.root, expected) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(&self.births)
    }

    #[cfg(test)]
    pub(crate) fn into_births_for_root(
        self,
        expected: &Arc<DirectRelationSetRoot>,
    ) -> Result<std::collections::BTreeMap<SemanticId, Vec<RevisionId>>, PhysicalExecutionError>
    {
        self.into_lineage_for_root458(expected)
            .map(|(births, _)| births)
    }

    pub(crate) fn into_lineage_for_root458(
        self,
        expected: &Arc<DirectRelationSetRoot>,
    ) -> Result<
        (
            std::collections::BTreeMap<SemanticId, Vec<RevisionId>>,
            std::collections::BTreeMap<
                (SemanticId, kernel_types::StableRowHandle),
                std::sync::Arc<[kernel_model::CarrierSemanticCoordinate]>,
            >,
        ),
        PhysicalExecutionError,
    > {
        if !Arc::ptr_eq(&self.root, expected) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok((self.births, self.coordinates))
    }
}

impl ProvisionalRecoveryRoot378 {
    pub(crate) fn candidate(&self) -> &Arc<DirectRelationSetRoot> {
        &self.root
    }

    /// The final issuer was scanned against the independently authenticated
    /// checkpoint bytes, including its exact lineage. Only that same concrete
    /// immutable issuer, with the original B1 leaves, may promote this root.
    pub(crate) fn admit_certified_final_source1084(
        self,
        source: &Arc<crate::runtime_impl::IssuedHeadLineage458>,
        certified: &kernel_durability::CertifiedSingleFileNativeAdmission1072,
    ) -> Result<VerifiedRecoveryRoot327, PhysicalExecutionError> {
        let erased: Arc<dyn kernel_durability::SourceIssuedCheckpointLineage457> = source.clone();
        let final_root = source.physical_source1084();
        if !certified.certifies_exact_source1084(&erased)
            || certified.semantic().id() != self.epoch
            || certified.semantic().semantic_context() != &self.context
            || final_root.revision != self.epoch
            || final_root.context.as_ref() != &self.context
            || self.root.relations.len() != final_root.relations.len()
            || self.root.relations.iter().any(|(relation, old)| {
                !final_root
                    .relations
                    .get(relation)
                    .is_some_and(|new| Arc::ptr_eq(old, new))
            })
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(VerifiedRecoveryRoot327 {
            root: Arc::clone(final_root),
        })
    }

    /// Called only with the image returned by the independently framed native
    /// checkpoint verifier. Equal physical rows alone do not grant admission.
    pub(crate) fn admit_native_scan(
        self,
        scanned: kernel_durability::SourceNativeCheckpointImage,
        proposed: std::collections::BTreeMap<
            SemanticId,
            Vec<kernel_durability::SourceNativeOccurrence>,
        >,
    ) -> Result<VerifiedRecoveryRoot327, PhysicalExecutionError> {
        if scanned.revision != self.epoch
            || scanned.semantic_context != self.context
            || scanned.provenance != proposed
            || self.root.revision() != self.epoch
            || self.root.semantic_context() != &self.context
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(VerifiedRecoveryRoot327 { root: self.root })
    }

    /// Physical-only admission is tied to the independently checked checkpoint
    /// stream and pinned source epoch/context; no birth function is retained.
    pub(crate) fn admit_native_scan_admission390(
        self,
        scanned: kernel_durability::SourceNativeAdmissionImage390,
    ) -> Result<VerifiedRecoveryRoot327, PhysicalExecutionError> {
        let (revision, context) = scanned.into_binding();
        if revision != self.epoch
            || context != self.context
            || self.root.revision() != self.epoch
            || self.root.semantic_context() != &self.context
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(VerifiedRecoveryRoot327 { root: self.root })
    }

    /// Consumes a byte-stream-verified birth certificate, never an arbitrary
    /// map. The independent scanner already checked every Carrier coordinate,
    /// source-bound handle, and physical row without retaining its own catalog.
    pub(crate) fn admit_native_scan_births390(
        self,
        scanned: kernel_durability::SourceNativeBirthImage390,
    ) -> Result<
        (
            VerifiedRecoveryRoot327,
            AdmittedCheckpointLineage389,
            kernel_model::ModelNonRelationState,
        ),
        PhysicalExecutionError,
    > {
        let (revision, context, state, births, coordinates) = scanned.into_parts();
        if revision != self.epoch
            || context != self.context
            || self.root.revision() != self.epoch
            || self.root.semantic_context() != &self.context
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let lineage = AdmittedCheckpointLineage389 {
            root: Arc::clone(&self.root),
            births,
            coordinates,
        };
        Ok((VerifiedRecoveryRoot327 { root: self.root }, lineage, state))
    }

    /// Both observations are independently checksum-framed. The second was
    /// checked value-by-value and handle-by-handle against this exact B1.
    /// Compare the complete provenance, including Gamma coordinates, then
    /// issue a typed rank-to-birth certificate; consumers must not re-scan B1.
    pub(crate) fn admit_native_scan_with_provenance382(
        self,
        scanned: kernel_durability::SourceNativeCheckpointImage,
        proposed: std::collections::BTreeMap<
            SemanticId,
            Vec<kernel_durability::SourceNativeOccurrence>,
        >,
    ) -> Result<(VerifiedRecoveryRoot327, AdmittedCheckpointLineage389), PhysicalExecutionError>
    {
        if scanned.revision != self.epoch
            || scanned.semantic_context != self.context
            || self.root.revision() != self.epoch
            || self.root.semantic_context() != &self.context
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        // Fuse exact admission and birth projection: no second map equality
        // scan and no re-walk of physical B1 after source-native verification.
        let mut births = std::collections::BTreeMap::new();
        let mut coordinates = std::collections::BTreeMap::new();
        let mut expected = proposed.into_iter();
        for (relation, occurrences) in scanned.provenance {
            let Some((baseline_relation, baseline)) = expected.next() else {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            };
            if relation != baseline_relation || occurrences.len() != baseline.len() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let mut ranks = Vec::with_capacity(occurrences.len());
            for (occurrence, reference) in occurrences.into_iter().zip(baseline) {
                if occurrence != reference || occurrence.source_revision > self.epoch {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
                ranks.push(occurrence.source_revision);
                if !occurrence.coordinates.is_empty() {
                    coordinates.insert((relation, occurrence.handle), occurrence.coordinates);
                }
            }
            births.insert(relation, ranks);
        }
        if expected.next().is_some() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let lineage = AdmittedCheckpointLineage389 {
            root: Arc::clone(&self.root),
            births,
            coordinates,
        };
        Ok((VerifiedRecoveryRoot327 { root: self.root }, lineage))
    }
}

/// Ephemeral correspondence between old and newly issued row-local occurrences.
/// Numeric handles are preserved, but semantic identity is epoch-scoped.
/// The rank relation is source-issued from both physically verified B1 roots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceRowLocalBridge717 {
    pub(crate) source_revision: RevisionId,
    pub(crate) target_revision: RevisionId,
    pub(crate) source_relation: SemanticId,
    pub(crate) target_relation: SemanticId,
    pub(crate) rank_pairs: Vec<(StableRowHandle, StableRowHandle)>,
}

#[cfg(test)]
thread_local! {
    static CONT374_PHYSICAL_IMAGE_RECOVERIES: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

impl DirectRelationSetRoot {
    #[cfg(test)]
    pub(crate) fn cont374_physical_image_recoveries() -> usize {
        CONT374_PHYSICAL_IMAGE_RECOVERIES.with(std::cell::Cell::get)
    }

    pub(crate) fn recover_verified_anchor327(
        revision: &kernel_revision::Revision,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        images: &[kernel_durability::DurablePhysicalRelationImage],
        registry: &SemanticRegistry,
    ) -> Result<VerifiedRecoveryRoot327, PhysicalExecutionError> {
        let root = Self::recover_durable_images190(revision, recipes, images, registry)?;
        Ok(VerifiedRecoveryRoot327 { root })
    }

    /// Produce a transient source-native schema migration image on one pinned
    /// Physical/B1 root, then issue the target from the same trusted live owners.
    /// Durable replay independently re-admits the persisted image. No full Revision or second retained owner.
    /// This is not a commit capability: the caller must still certify the
    /// non-relation successor, historical Γ and atomic durability cutover.
    pub(crate) fn issue_verified_migration_images617(
        source: &Arc<Self>,
        target_revision: RevisionId,
        transport: &kernel_transport::SchemaMigrationTransport,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        registry: &SemanticRegistry,
    ) -> Result<
        (
            Vec<kernel_durability::DurablePhysicalRelationImage>,
            Arc<Self>,
        ),
        PhysicalExecutionError,
    > {
        let (images, checked, _) = Self::issue_verified_migration_images1086(
            source,
            target_revision,
            &Arc::new(transport.clone()),
            Some(recipes),
            registry,
            None,
            None,
            false,
            None,
            None,
        )?;
        Ok((Arc::unwrap_or_clone(images), checked))
    }

    /// Reuse independently admitted target leaves only under a sealed proof
    /// of identical transport and shared source content. Durable replay still
    /// independently validates every persisted image.
    /// Explicit occurrence graph admission is conservative: do not expand a
    /// huge factored intermediate merely to retain a retry candidate.
    fn initial_ordered_query1105(
        source: &Self,
        transport: &kernel_transport::SchemaMigrationTransport,
        relation: SemanticId,
        registry: &SemanticRegistry,
        required: bool,
        work: &mut OccurrenceWork1105,
        forest: &mut OrderedOccurrenceForest1232<'_>,
    ) -> Result<Option<OrderedOccurrenceGraph1105>, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if !transport
            .target()
            .schema
            .relation(relation)
            .ok_or_else(invalid)?
            .columns
            .iter()
            .all(source_derived_type1112)
        {
            return Ok(None);
        }
        let expr = transport
            .query_expression1105(relation)
            .ok_or_else(invalid)?;
        let program = Arc::new(kernel_query::RelDifferentialProgram::compile(
            expr,
            transport.source(),
            registry,
        )?);
        let mut counts = BTreeMap::new();
        for dep in transport
            .query_dependencies1462(relation)
            .ok_or_else(invalid)?
            .iter()
            .copied()
        {
            if !transport
                .source()
                .schema
                .relation(dep)
                .ok_or_else(invalid)?
                .columns
                .iter()
                .all(source_derived_type1112)
            {
                return Ok(None);
            }
            counts.insert(
                dep,
                source
                    .relation(dep)
                    .ok_or_else(invalid)?
                    .occurrence()
                    .occurrence_count(),
            );
        }
        const INITIAL_LIMIT: usize = 1_048_576;
        if program.physical_program().execution_graph().node_count() == 0 {
            return Ok(None);
        }
        let Some(prepared) = kernel_query::PreparedOrderedOccurrence1571::from_verified(program)?
        else {
            return Ok(None);
        };
        let projected_tree = prepared.projected_tree();
        if required || projected_tree {
            if counts.values().fold(0usize, |a, b| a.saturating_add(*b)) > INITIAL_LIMIT {
                if projected_tree {
                    return Err(
                        kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105.into(),
                    );
                }
                return Ok(None);
            }
        } else if prepared.initial_work_bound(&counts)? > INITIAL_LIMIT {
            return Ok(None);
        }
        // A single ledger spans all target Query owners. Check the source
        // capture before allocating its input vectors; build charges them.
        if counts
            .iter()
            .filter(|(dep, _)| !forest.contains_initial_rows(**dep))
            .fold(0usize, |sum, (_, n)| sum.saturating_add(*n))
            > work.remaining()
        {
            return Err(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105.into());
        }
        for (&dep, &count) in &counts {
            if forest.contains_initial_rows(dep) {
                continue;
            }
            let relation = source.relation(dep).ok_or_else(invalid)?;
            // The columnar reader may materialize one shallow Value row in
            // reusable scratch; row-major uses none. The visitor drops it
            // before returning, while captured/graph row owners have their
            // own separate credits. Value payload backing is shared.
            let width = transport
                .source()
                .schema
                .relation(dep)
                .ok_or_else(invalid)?
                .columns
                .len();
            let reader = plan_layout1253::<kernel_model::Value>(width)?;
            work.reserve_plan_layout1253(reader)?;
            let capture = forest.capture_initial_rows1241(dep, count, work, |visit| {
                relation.visit_historical_occurrences1055::<false>(visit)
            });
            work.release_plan_layout1253(reader);
            capture?;
        }
        Ok(Some(forest.build_admitted1571(prepared, work)?))
    }

    pub(crate) fn issue_verified_migration_images1086(
        source: &Arc<Self>,
        target_revision: RevisionId,
        transport: &Arc<kernel_transport::SchemaMigrationTransport>,
        external_recipes: Option<&[kernel_durability::DurablePhysicalArtifactSpec]>,
        registry: &SemanticRegistry,
        previous: Option<&CertifiedMigrationReuse1086>,
        suffix: Option<&[Arc<kernel_durability::DurableRevisionEffectRecord>]>,
        require_ordered_graph: bool,
        query_replay: Option<&OrderedQueryLeaseReplay1107>,
        bootstrap_pool1332: Option<&Arc<kernel_query::CoveredPreviewBudget1252>>,
    ) -> Result<
        (
            Arc<Vec<kernel_durability::DurablePhysicalRelationImage>>,
            Arc<Self>,
            CertifiedMigrationReuse1086,
        ),
        PhysicalExecutionError,
    > {
        let _phase = cfmd_allocator::AllocationPhase::start(if previous.is_some() {
            "migration1087_retry_target"
        } else {
            "migration1087_initial_target"
        });
        if source.semantic_context() != transport.source() || target_revision <= source.revision() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let verified_suffix = match previous.zip(suffix) {
            Some((prior, records)) => Some(VerifiedMigrationSuffix1460::new(
                prior.source.revision(),
                source.revision(),
                records,
                query_replay,
            )?),
            None if query_replay.is_some() => {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            None => None,
        };
        // A retry over the exact same certified source and verified program
        // has no affected dependency. Rebind the catalog head if necessary;
        // every original relation/proof and exact byte owner stays pinned.
        if external_recipes.is_none()
            && query_replay.is_none()
            && suffix.is_some_and(<[_]>::is_empty)
        {
            if let Some(prior) = previous.filter(|p| {
                Arc::ptr_eq(&p.source, source)
                    && Arc::ptr_eq(&p.transport, transport)
                    && registry.shares_validation_epoch(&p.registry_epoch1628)
                    && (!require_ordered_graph || p.ordered_required1628)
            }) {
                if prior.target.revision() > target_revision {
                    return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
                }
                let checked = if prior.target.revision() == target_revision {
                    Arc::clone(&prior.target)
                } else {
                    Self::assemble_verified_catalog1520(
                        target_revision,
                        Arc::clone(&prior.target.context),
                        prior.target.relations.clone(),
                        RootEpochAdmission329::SparseCertified {
                            inherited_before: prior.target.revision(),
                        },
                    )
                };
                let images = Arc::clone(&prior.images1621);
                let reuse = CertifiedMigrationReuse1086 {
                    source: Arc::clone(source),
                    target: Arc::clone(&checked),
                    images1621: Arc::clone(&images),
                    registry_epoch1628: prior.registry_epoch1628.clone(),
                    ordered_required1628: prior.ordered_required1628,
                    transport: Arc::clone(transport),
                    query_graphs1105: prior.query_graphs1105.clone(),
                    query_touched1105: ReplayMap1257::default(),
                };
                return Ok((images, checked, reuse));
            }
        }
        use kernel_durability::DurableRelationLayoutKind;
        use kernel_transport::MigrationRelationSliceRef1462 as MigrationRelationSlice;
        let target = transport.target();
        let relation_count = target.schema.relations().len();
        let external_layouts = external_recipes
            .map(|recipes| {
                Self::durable_relation_layout_expectations_by1375(
                    |id| target.schema.relation(*id).is_some(),
                    recipes,
                )
            })
            .transpose()?;
        // Production expectations come from the original immutable physical
        // source, independently of the successor being constructed/checked.
        let expected_layout = |id: &SemanticId| match &external_layouts {
            Some(layouts) => layouts.get(id).copied(),
            None => source.relation(*id).map(|leaf| {
                Self::durable_layout_binding1444(leaf.layout.id, leaf.durable_layout_kind)
            }),
        };
        let previous = previous.filter(|prior| {
            prior.transport.as_ref() == transport.as_ref()
                && prior.source.semantic_context() == source.semantic_context()
        });
        let prior_binding = previous
            .and_then(|prior| prior.target.relation_roots().values().next())
            .map(|leaf| leaf.occurrence().schema_binding());
        let binding =
            kernel_semantics::SchemaBinding::certify_source_or_new(prior_binding, target, registry)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        // The original target relation map is already a source-issued
        // admitted epoch of this exact verified program. Only the changed
        // leaves acquire a new slot in that persistent catalog.
        let mut roots = previous
            .is_none()
            .then(|| Vec::with_capacity(relation_count));
        let mut catalog1520 = previous.map(|prior| prior.target.relations.clone());
        let mut images = previous.map(|prior| Arc::clone(&prior.images1621));
        if images
            .as_ref()
            .is_some_and(|roster| roster.len() != relation_count)
        {
            return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
        }
        let mut initial_images = images.is_none().then(|| Vec::with_capacity(relation_count));
        let mut changed_images = 0usize;
        let mut query_graphs1105 = previous.map_or_else(ReplayMap1257::default, |prior| {
            prior.query_graphs1105.clone()
        });
        let mut query_touched1105 = ReplayMap1257::default();
        let bootstrap_pool1332 = bootstrap_pool1332.cloned().unwrap_or_else(|| {
            Arc::new(kernel_query::CoveredPreviewBudget1252::new(
                kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114,
            ))
        });
        let mut initial_work = migration_query_work1241(1_048_576)
            .with_native_cold_scan1265()
            .with_shared_preview_budget1252(Arc::clone(&bootstrap_pool1332));
        let mut residual_work = migration_query_work1241(65_536)
            .with_shared_preview_budget1252(Arc::clone(&bootstrap_pool1332))
            .with_raw_text_limit1262(kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114);
        let mut unique_initial_owners1510 = 0usize;
        let mut forest =
            OrderedOccurrenceForest1232::bootstrap(source.semantic_context(), registry);
        for (owner, definition) in target.schema.relations().enumerate() {
            let relation = definition.id;
            let slice = transport
                .relation_slice_ref1462(relation)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let (layout, kind) = expected_layout(&relation).unwrap_or((
                LayoutBinding::RECOVERY_ROW_STORE,
                DurableRelationLayoutKind::RowStore,
            ));
            // A dependency certificate applies to every verified relational AST,
            // not merely the unary subset that has occurrence-local catch-up.
            let unchanged = previous
                .and_then(|prior| {
                    if !slice.dependencies().all(|original| {
                        prior
                            .source
                            .relation(original)
                            .zip(source.relation(original))
                            .is_some_and(|(old, new)| {
                                Arc::ptr_eq(old, new)
                                    || new.certifies_unchanged_epoch_lift_from(
                                        old,
                                        new.revision(),
                                        source.semantic_context(),
                                    )
                            })
                    }) {
                        return None;
                    }
                    Some(
                        prior
                            .target
                            .pin_relation_epoch307(relation)
                            .map(|pinned| pinned.source()),
                    )
                })
                .transpose()?;
            let inherited1520 = unchanged.is_some();
            let leaf = if let Some(leaf) = unchanged {
                Arc::clone(leaf)
            } else {
                let rel_type = kernel_query::RelExpr::Scan(relation).typecheck(target, registry)?;
                match slice {
                    MigrationRelationSlice::Passthrough { relation: original } => {
                        let pinned = source.pin_relation_epoch307(original)?;
                        let old = pinned.source();
                        let witness = old.occurrence().reissue_passthrough_migration1097(
                            target_revision,
                            relation,
                            &rel_type,
                            &binding,
                            registry,
                        )?;
                        if let Some(occurrence) = witness {
                            Arc::new(DirectRelationRoot {
                                relation,
                                layout,
                                durable_layout_kind: kind,
                                physical: old.physical.clone(),
                                occurrence,
                                locations: old.locations.clone(),
                            })
                        } else {
                            let mut handles =
                                old.occurrence().iter_occurrence_handles_in_logical_order();
                            let ordered = old.physical.ordered()?;
                            let occurrence =
                                RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
                                    target_revision,
                                    relation,
                                    ordered.iter().map(|(_, row)| row),
                                    |_| handles.next(),
                                    rel_type,
                                    target,
                                    registry,
                                    Some(&binding),
                                )?;
                            let occurrence =
                                if old.occurrence().has_explicit_occurrence_order1106() {
                                    occurrence.admit_recovered_order1106(
                                        &old.occurrence().occurrence_handles_in_logical_order(),
                                    )?
                                } else {
                                    occurrence
                                }
                                .restore_checkpoint_frontier1048(
                                    old.occurrence().next_occurrence_slot(),
                                )?;
                            DirectRelationRoot {
                                relation,
                                layout,
                                durable_layout_kind: kind,
                                physical: old.physical.clone(),
                                occurrence,
                                locations: old.locations.clone(),
                            }
                            .seal_source_leaf1056()?
                        }
                    }
                    MigrationRelationSlice::RowLocal {
                        source_relation, ..
                    } => {
                        if let Some(prior) = previous {
                            let records = verified_suffix
                                .as_ref()
                                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                            prior.catch_up_occurrences1104(
                                source,
                                source_relation,
                                relation,
                                transport,
                                records,
                                registry,
                            )?
                        } else {
                            let pinned = source.pin_relation_epoch307(source_relation)?;
                            let old = pinned.source();
                            let plan = transport
                                .verified_row_local_slice1380(relation)
                                .map_err(PhysicalExecutionError::MigrationTransport)?;
                            if plan.source_relation() != source_relation {
                                return Err(PhysicalExecutionError::InvalidRevisionTransition);
                            }
                            let mut rows = Vec::with_capacity(old.occurrence().occurrence_count());
                            let mut failure = None;
                            let visit=old.visit_historical_occurrences1055::<false>(|_,row|{
                                match plan.transform(row){
                                    Ok(row)=>{rows.push(row);Ok(())}
                                    Err(error)=>{failure=Some(error);Err(kernel_query::RelQueryError::InconsistentIncrementalDelta)}
                                }
                            });
                            if let Some(error) = failure {
                                return Err(PhysicalExecutionError::MigrationTransport(error));
                            }
                            visit?;
                            let mut handles =
                                old.occurrence().iter_occurrence_handles_in_logical_order();
                            let occurrence =
                                RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
                                    target_revision,
                                    relation,
                                    rows.iter(),
                                    |_| handles.next(),
                                    rel_type.clone(),
                                    target,
                                    registry,
                                    Some(&binding),
                                )?
                                .inherit_source_order1109(old.occurrence())?
                                .restore_checkpoint_frontier1048(
                                    old.occurrence().next_occurrence_slot(),
                                )?;
                            Self::install_migration_leaf1097(
                                relation,
                                layout,
                                kind,
                                rel_type.columns.len(),
                                rows,
                                occurrence,
                            )?
                        }
                    }
                    MigrationRelationSlice::Query { .. } => {
                        if let Some(plan) = transport.bag_occurrence_query1104(relation) {
                            let original = plan.source_relation();
                            if let Some(prior) = previous {
                                let records = verified_suffix
                                    .as_ref()
                                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                                prior.catch_up_occurrences1104(
                                    source, original, relation, transport, records, registry,
                                )?
                            } else {
                                let pinned = source.pin_relation_epoch307(original)?;
                                let old = pinned.source();
                                // Pinned source row count is the input extent, never an
                                // output claim. Admit one roster and each accepted shallow
                                // row before B1 or physical, then share it through both.
                                let upper = old.occurrence().occurrence_count();
                                let width = rel_type.columns.len();
                                let budget = || {
                                    kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105
                                };
                                let roster = plan_layout1253::<(StableRowHandle, Row)>(upper)?;
                                let row_bytes = plan_layout1253::<kernel_model::Value>(width)?;
                                let source_scratch = plan_layout1253::<kernel_model::Value>(
                                    old.occurrence().result_type().columns.len(),
                                )?;
                                initial_work.reserve_plan_layout1253(
                                    roster.checked_add(source_scratch).ok_or_else(budget)?,
                                )?;
                                let mut rows = Vec::new_in(cfmd_allocator::NativeAllocation);
                                rows.try_reserve_exact(upper).map_err(|_| budget())?;
                                let visit=old.visit_historical_occurrences1055::<false>(|handle,row|{
                                    initial_work.charge(1)?;
                                    if let Some(columns)=plan.accepted_projection_cold1653(row,transport.source(),registry,&mut initial_work)?{
                                        if columns.len()!=width||rows.len()==upper{return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta);}
                                        initial_work.reserve_plan_layout1253(row_bytes)?;
                                        let mut projected=Vec::new();projected.try_reserve_exact(width).map_err(|_|budget())?;
                                        for &column in columns{projected.push(row.get(column).ok_or(kernel_query::RelQueryError::ColumnOutOfBounds)?.clone());}
                                        rows.push((handle,projected));
                                    }
                                    Ok(())
                                });
                                initial_work.release_plan_layout1253(source_scratch);
                                visit?;
                                let occurrence =
                                    RelationBaseWitness::build_from_verified_cold_row_visit1353::<
                                        PhysicalExecutionError,
                                    >(
                                        target_revision,
                                        relation,
                                        rel_type.clone(),
                                        target,
                                        registry,
                                        &binding,
                                        &mut initial_work,
                                        |consume| {
                                            for (handle, row) in &rows {
                                                consume(*handle, row)?;
                                            }
                                            Ok(())
                                        },
                                    )?
                                    .inherit_source_order1109(old.occurrence())?
                                    .restore_checkpoint_frontier1048(
                                        old.occurrence().next_occurrence_slot(),
                                    )?;
                                let shape_bytes = plan_layout1253::<PhysicalShape63>(width)?;
                                initial_work.reserve_plan_layout1253(shape_bytes)?;
                                let shape = vec![PhysicalShape63::Any; width];
                                let physical =
                                    ChunkAuthority62::install_borrowed_accounted_directory1506(
                                        &shape,
                                        rows.iter().map(|(_, row)| row),
                                        ChunkCodec::TypedColumnsV3,
                                        &mut initial_work,
                                    )?;
                                let count = rows.len();
                                drop(shape);
                                drop(rows);
                                let retired = row_bytes
                                    .checked_mul(count)
                                    .and_then(|b| b.checked_add(roster))
                                    .and_then(|b| b.checked_add(shape_bytes))
                                    .ok_or_else(budget)?;
                                initial_work.release_plan_layout1253(retired);
                                Self::finish_migration_leaf1457(
                                    relation,
                                    layout,
                                    kind,
                                    count,
                                    physical,
                                    occurrence,
                                    Some(&mut initial_work),
                                )?
                            }
                        } else if let Some(prior) = previous {
                            let records = verified_suffix
                                .as_ref()
                                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                            let (leaf, graph, touched) = prior.catch_up_ordered_query1105(
                                source,
                                relation,
                                records,
                                registry,
                                &mut residual_work,
                            )?;
                            if !query_graphs1105
                                .get(&relation)
                                .is_some_and(|prior| prior.shares_state1231(&graph))
                            {
                                query_graphs1105.set_allocator1257(
                                    residual_work.replay_backing_allocator1257()?,
                                );
                                residual_work.insert_replay_map1257(
                                    &mut query_graphs1105,
                                    relation,
                                    graph,
                                )?;
                            }
                            residual_work.edit_explicit_index1666(
                                &mut query_touched1105,
                                relation,
                                Some(touched),
                                |a, b, w| {
                                    w.charge(1)?;
                                    Ok(a.cmp(b))
                                },
                            )?;
                            leaf
                        } else {
                            let owner = transport
                                .query_initial_owner1510(relation)
                                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                            let graph = if let Some(graph) = query_graphs1105.get(&owner) {
                                Some(graph.clone())
                            } else {
                                let graph = Self::initial_ordered_query1105(
                                    source,
                                    transport,
                                    relation,
                                    registry,
                                    require_ordered_graph,
                                    &mut initial_work,
                                    &mut forest,
                                )?;
                                if graph.is_some() {
                                    unique_initial_owners1510 += 1;
                                }
                                graph
                            };
                            if let Some(graph) = graph {
                                initial_work.charge(graph.len())?;
                                for entry in graph.occurrences() {
                                    initial_work.measure_payload_row(&entry.row);
                                }
                                let rows = || graph.occurrences().map(|entry| entry.row.as_ref());
                                // The same independently metered B1 builder used
                                // for cold native admission receives the live
                                // graph-owned rows. Its placement ownership
                                // remains charged across all other target roots.
                                let occurrence =
                                    RelationBaseWitness::build_from_verified_cold_row_visit1353::<
                                        kernel_query::RelQueryError,
                                    >(
                                        target_revision,
                                        relation,
                                        rel_type.clone(),
                                        target,
                                        registry,
                                        &binding,
                                        &mut initial_work,
                                        |consume| {
                                            for (slot, row) in rows().enumerate() {
                                                consume(
                                                    StableRowHandle {
                                                        slot,
                                                        generation: 0,
                                                    },
                                                    row,
                                                )?;
                                            }
                                            Ok(())
                                        },
                                    )?
                                    .bind_private_graph_order_admitted1664(
                                        || {
                                            graph
                                                .placed_occurrences1106()
                                                .map(|(h, e)| (h, e.order.clone()))
                                        },
                                        &mut initial_work,
                                    )?;
                                let shape_bytes =
                                    plan_layout1253::<PhysicalShape63>(rel_type.columns.len())?;
                                initial_work.reserve_plan_layout1253(shape_bytes)?;
                                let shape = vec![PhysicalShape63::Any; rel_type.columns.len()];
                                let physical =
                                    ChunkAuthority62::install_borrowed_accounted_directory1506(
                                        &shape,
                                        rows(),
                                        ChunkCodec::TypedColumnsV3,
                                        &mut initial_work,
                                    )?;
                                drop(shape);
                                initial_work.release_plan_layout1253(shape_bytes);
                                let leaf = Self::finish_migration_leaf1457(
                                    relation,
                                    layout,
                                    kind,
                                    graph.len(),
                                    physical,
                                    occurrence,
                                    Some(&mut initial_work),
                                )?;
                                query_graphs1105.set_allocator1257(
                                    initial_work.replay_backing_allocator1257()?,
                                );
                                initial_work.insert_replay_map1257(
                                    &mut query_graphs1105,
                                    relation,
                                    graph,
                                )?;
                                leaf
                            } else {
                                if require_ordered_graph {
                                    return Err(PhysicalExecutionError::Query(
                                        kernel_query::RelQueryError::UnsupportedOccurrenceOrder1105,
                                    ));
                                }
                                let reader = crate::runtime_impl::PinnedDirectRelationRead::bind(
                                    source.as_ref(),
                                    source.revision(),
                                )
                                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
                                // Explicit initial evaluation has no trusted output census.
                                // Do not infer this extent from the untrusted/result side.
                                // Pin the evaluator's source-shaped requests in the same
                                // fund as ordered placement until its result is consumed.
                                let evaluator = std::cell::RefCell::new(
                                    migration_query_work1241(usize::MAX)
                                        .with_native_cold_scan1265()
                                        .with_shared_preview_budget1252(Arc::clone(
                                            &bootstrap_pool1332,
                                        )),
                                );
                                let rows = transport
                                    .evaluate_query_slice_from_source(
                                        relation, &reader, registry, &evaluator,
                                    )
                                    .map_err(PhysicalExecutionError::MigrationTransport)?
                                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                                let rows = rows.rows();
                                let occurrence =
                                    RelationBaseWitness::build_from_verified_cold_row_visit1353::<
                                        kernel_query::RelQueryError,
                                    >(
                                        target_revision,
                                        relation,
                                        rel_type.clone(),
                                        target,
                                        registry,
                                        &binding,
                                        &mut initial_work,
                                        |consume| {
                                            for (slot, row) in rows.iter().enumerate() {
                                                consume(
                                                    StableRowHandle {
                                                        slot,
                                                        generation: 0,
                                                    },
                                                    row,
                                                )?;
                                            }
                                            Ok(())
                                        },
                                    )?;
                                let shape_bytes =
                                    plan_layout1253::<PhysicalShape63>(rel_type.columns.len())?;
                                initial_work.reserve_plan_layout1253(shape_bytes)?;
                                let shape = vec![PhysicalShape63::Any; rel_type.columns.len()];
                                let physical =
                                    ChunkAuthority62::install_borrowed_accounted_directory1506(
                                        &shape,
                                        rows.iter(),
                                        ChunkCodec::TypedColumnsV3,
                                        &mut initial_work,
                                    )?;
                                drop(shape);
                                initial_work.release_plan_layout1253(shape_bytes);
                                if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
                                    eprintln!(
                                        "CONT1574_INITIAL_NATIVE_EVAL rows={} scan_requested_peak={} shared_reserved={}",
                                        rows.len(),
                                        evaluator.borrow().native_cold_scan_peak1265(),
                                        bootstrap_pool1332.reserved()
                                    );
                                }
                                Self::finish_migration_leaf1457(
                                    relation,
                                    layout,
                                    kind,
                                    rows.len(),
                                    physical,
                                    occurrence,
                                    Some(&mut initial_work),
                                )?
                            }
                        }
                    }
                }
            };
            if (!inherited1520 && leaf.revision() != target_revision)
                || leaf.revision() > target_revision
                || leaf.relation != relation
                || leaf.occurrence().relation() != relation
                || leaf.occurrence().semantic_context() != target
                || leaf.layout != layout
                || leaf.durable_layout_kind != kind
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            if let Some(images) = images.as_mut() {
                if images[owner].relation != relation {
                    return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
                }
                if !inherited1520 {
                    let bytes = leaf.physical.encode_checkpoint_frames1032()?;
                    let next_occurrence_slot =
                        u64::try_from(leaf.occurrence().next_occurrence_slot())
                            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
                    let old = &images[owner];
                    if old.next_occurrence_slot != next_occurrence_slot
                        || !old.bytes.shares_exact_native_owner1565(&bytes)
                    {
                        Arc::make_mut(images)[owner] =
                            kernel_durability::DurablePhysicalRelationImage {
                                relation,
                                bytes,
                                next_occurrence_slot,
                            };
                        changed_images += 1;
                    }
                }
            } else {
                initial_images
                    .as_mut()
                    .expect("initial native roster")
                    .push(kernel_durability::DurablePhysicalRelationImage {
                        relation,
                        bytes: leaf.physical.encode_checkpoint_frames1032()?,
                        next_occurrence_slot: u64::try_from(
                            leaf.occurrence().next_occurrence_slot(),
                        )
                        .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                    });
            }
            if let Some(catalog) = catalog1520.as_mut() {
                if !inherited1520 && catalog.insert(relation, leaf).is_none() {
                    return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
                }
            } else {
                roots.as_mut().expect("initial catalogue").push(leaf);
            }
        }
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
            eprintln!(
                "CONT1231_QUERY_FOREST roots={} unique_initial={} initial_work={} residual_work={} shared_nodes={} initial_payload={} residual_payload={} initial_rank_scratch_peak={} initial_rank_scratch_requested={} residual_rank_scratch_peak={} residual_rank_scratch_requested={} initial_covered_scratch_peak={} residual_covered_scratch_peak={} initial_normalization_peak={} residual_normalization_peak={} initial_key_backing_reserved={} residual_key_backing_reserved={} initial_message_peak={} residual_message_peak={}",
                query_graphs1105.len(),
                unique_initial_owners1510,
                initial_work.used(),
                residual_work.used(),
                forest.reused_nodes(),
                initial_work.payload_used(),
                residual_work.payload_used(),
                initial_work.rank_scratch_peak_bytes1235(),
                initial_work.rank_scratch_requested_bytes1235(),
                residual_work.rank_scratch_peak_bytes1235(),
                residual_work.rank_scratch_requested_bytes1235(),
                initial_work.covered_scratch_peak1241(),
                residual_work.covered_scratch_peak1241(),
                initial_work.normalization_peak1242(),
                residual_work.normalization_peak1242(),
                initial_work.key_backing_reserved1243(),
                residual_work.key_backing_reserved1243(),
                initial_work.message_peak1244(),
                residual_work.message_peak1244()
            );
        }
        let images =
            images.unwrap_or_else(|| Arc::new(initial_images.expect("initial owned roster")));
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
            eprintln!(
                "CONT1621_NATIVE_ROSTER inherited={} changed={} exact_reuse={}",
                previous.map_or(0, |_| images.len().saturating_sub(changed_images)),
                previous.map_or(images.len(), |_| changed_images),
                previous.is_some_and(|p| Arc::ptr_eq(&p.images1621, &images))
            );
        }
        let checked = if let Some(catalog) = catalog1520 {
            let prior = &previous.expect("sparse target source").target;
            if catalog.len() != relation_count
                || prior.semantic_context() != target
                || prior.revision() > target_revision
            {
                return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
            }
            let epoch = if prior.revision() == target_revision {
                prior.epoch_admission329
            } else {
                RootEpochAdmission329::SparseCertified {
                    inherited_before: prior.revision(),
                }
            };
            Self::assemble_verified_catalog1520(
                target_revision,
                Arc::clone(&prior.context),
                catalog,
                epoch,
            )
        } else {
            let roots = roots.expect("initial owned roots");
            let root = if roots.is_empty() {
                Self::empty_runtime_catalog182(target_revision, target)
            } else {
                Self::assemble(roots)?
            };
            root.certify_durable_layouts1375(
                target,
                target.schema.relations().map(|def| def.id),
                relation_count,
                expected_layout,
            )?;
            root
        };
        let reuse = CertifiedMigrationReuse1086 {
            source: Arc::clone(source),
            target: Arc::clone(&checked),
            images1621: Arc::clone(&images),
            registry_epoch1628: registry.validation_epoch(),
            ordered_required1628: require_ordered_graph,
            transport: Arc::clone(transport),
            query_graphs1105,
            query_touched1105,
        };
        Ok((images, checked, reuse))
    }

    fn install_migration_leaf1097(
        relation: SemanticId,
        layout: LayoutBinding,
        kind: kernel_durability::DurableRelationLayoutKind,
        columns: usize,
        rows: Vec<Row>,
        occurrence: RelationBaseWitness,
    ) -> Result<Arc<DirectRelationRoot>, PhysicalExecutionError> {
        let count = rows.len();
        if occurrence.occurrence_count() != count {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        let physical = ChunkAuthority62::install_rows(
            &vec![PhysicalShape63::Any; columns],
            rows,
            ChunkCodec::TypedColumnsV3,
        )?;
        Self::finish_migration_leaf1457(relation, layout, kind, count, physical, occurrence, None)
    }

    fn finish_migration_leaf1457(
        relation: SemanticId,
        layout: LayoutBinding,
        kind: kernel_durability::DurableRelationLayoutKind,
        count: usize,
        physical: ChunkAuthority62,
        occurrence: RelationBaseWitness,
        mut work: Option<&mut OccurrenceWork1105>,
    ) -> Result<Arc<DirectRelationRoot>, PhysicalExecutionError> {
        if occurrence.occurrence_count() != count || physical.live_count_for_snapshot() != count {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        let bindings = occurrence
            .iter_occurrence_handles_in_logical_order()
            .enumerate()
            .map(|(slot, handle)| {
                (
                    handle,
                    PhysicalRowId {
                        slot,
                        generation: 0,
                    },
                )
            });
        let budget = || kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let allocator = work
            .as_deref_mut()
            .map(OccurrenceWork1105::replay_backing_allocator1257)
            .transpose()?
            .unwrap_or_default();
        let reserve =
            NativePhysicalLocations1655::compact_requested_layout1655(count).ok_or_else(budget)?;
        let mut locations = if occurrence.has_explicit_occurrence_order1106() {
            let roster = plan_layout1253::<(StableRowHandle, PhysicalRowId)>(count)?;
            if let Some(work) = work.as_deref_mut() {
                work.reserve_plan_layout1253(roster.checked_add(reserve).ok_or_else(budget)?)?;
            }
            let mut ordered = Vec::new_in(cfmd_allocator::NativeAllocation);
            ordered.try_reserve_exact(count).map_err(|_| budget())?;
            ordered.extend(bindings);
            if let Some(work) = work.as_deref_mut() {
                kernel_semantics::checked_canonical_sort1307(&mut ordered, |a, b| {
                    work.charge(1)?;
                    Ok::<_, kernel_query::RelQueryError>(a.0.cmp(&b.0))
                })?;
            } else {
                ordered.sort_unstable_by_key(|(handle, _)| *handle);
            }
            let result = NativePhysicalLocations1655::from_sorted_compact_stream1655(
                ordered.into_iter(),
                count,
                allocator,
            );
            if let Some(work) = work.as_deref_mut() {
                work.release_plan_layout1253(roster);
            }
            result
        } else {
            if let Some(work) = work.as_deref_mut() {
                work.reserve_plan_layout1253(reserve)?;
            }
            NativePhysicalLocations1655::from_sorted_compact_stream1655(bindings, count, allocator)
        }
        .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
            relation,
        ))?;
        locations.set_allocator1257(Default::default());
        DirectRelationRoot {
            relation,
            layout,
            durable_layout_kind: kind,
            physical,
            occurrence,
            locations,
        }
        .seal_source_leaf1056()
    }

    /// Certify ordinal occurrence correspondence at the actual row-local
    /// migration publication boundary. Only a verified pointwise program and
    /// two pinned physical/B1 roots may issue this ephemeral certificate.
    /// It does not recover old raw values from a later non-injective target,
    /// nor equate the source and target semantic birth identities.
    pub(crate) fn certify_row_local_bridge717(
        source: &Self,
        target: &Self,
        transport: &kernel_transport::SchemaMigrationTransport,
        target_relation: SemanticId,
    ) -> Result<SourceRowLocalBridge717, PhysicalExecutionError> {
        if source.revision() >= target.revision()
            || source.semantic_context() != transport.source()
            || target.semantic_context() != transport.target()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let source_relation = match transport.relation_slice(target_relation) {
            Some(kernel_transport::MigrationRelationSlice::RowLocal {
                source_relation,
                target_relation: issued_target,
            }) if issued_target == target_relation => source_relation,
            _ => return Err(PhysicalExecutionError::InvalidRevisionTransition),
        };
        source.pin_relation_epoch307(source_relation)?;
        target.pin_relation_epoch307(target_relation)?;
        let previous = source
            .relation(source_relation)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let next = target
            .relation(target_relation)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let old_order = previous.occurrence().occurrence_handles_in_logical_order();
        let new_order = next.occurrence().occurrence_handles_in_logical_order();
        if old_order.len() != new_order.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut rank_pairs = Vec::with_capacity(old_order.len());
        if previous.occurrence().next_occurrence_slot() != next.occurrence().next_occurrence_slot()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for (old, new) in old_order.into_iter().zip(new_order) {
            if new != old || new.generation != 0 {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let before = previous
                .row(old)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let after = next
                .row(new)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let expected = transport
                .transform_row_local_slice(target_relation, &before)
                .map_err(PhysicalExecutionError::MigrationTransport)?;
            if after != expected {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            rank_pairs.push((old, new));
        }
        Ok(SourceRowLocalBridge717 {
            source_revision: source.revision(),
            target_revision: target.revision(),
            source_relation,
            target_relation,
            rank_pairs,
        })
    }

    /// Translate native inverse obligations by the complete physical source-to-target
    /// occurrence bijection of one verified row-local migration. The ordinal map
    /// is issued from both original B1 roots; equal numerical handles do not
    /// imply equal semantic birth identities across schema epochs. Bag twins remain separate target occurrences.
    ///
    /// Set collision admission uses target Γ canonical keys across the WHOLE
    /// relation, not host-language row equality. No WAL mutation occurs here;
    /// the normal native issuer must still check the live head and perform COMMIT.
    pub(crate) fn transport_row_local_inverse_edits869(
        source: &Self,
        target: &Self,
        transport: &kernel_transport::SchemaMigrationTransport,
        target_relation: SemanticId,
        requirements: &[kernel_semantics::CarrierInverseRequirement640],
        registry: &SemanticRegistry,
    ) -> Result<SourceIssuedFiniteRelationEdit657, PhysicalExecutionError> {
        use kernel_semantics::CarrierInverseRequirement640 as Requirement;
        let reject = || PhysicalExecutionError::InvalidRevisionTransition;
        if requirements.is_empty() {
            return Err(reject());
        }
        let map = Self::certify_row_local_bridge717(source, target, transport, target_relation)?;
        if transport.relation_slice(target_relation)
            != Some(kernel_transport::MigrationRelationSlice::RowLocal {
                source_relation: map.source_relation,
                target_relation,
            })
        {
            return Err(reject());
        }
        let before = source.relation(map.source_relation).ok_or_else(reject)?;
        let after = target.relation(target_relation).ok_or_else(reject)?;
        let target_definition = transport
            .target()
            .schema
            .relation(target_relation)
            .ok_or_else(reject)?;
        let equivalences = match &target_definition.semantics {
            kernel_schema::RelationSemantics::Set {
                column_equivalences,
            }
            | kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            } => column_equivalences,
        };
        let is_set = matches!(
            target_definition.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        );
        let mut old_to_new = std::collections::BTreeMap::new();
        let mut all_new = std::collections::BTreeSet::new();
        for (old, new) in &map.rank_pairs {
            if old_to_new.insert(*old, *new).is_some() || !all_new.insert(*new) {
                return Err(reject());
            }
            let source_row = before.row(*old).ok_or_else(reject)?;
            let target_row = after.row(*new).ok_or_else(reject)?;
            if !before
                .occurrence()
                .certifies_physical_row_for_handle(*old, &source_row)
                .map_err(PhysicalExecutionError::Query)?
                || !after
                    .occurrence()
                    .certifies_physical_row_for_handle(*new, &target_row)
                    .map_err(PhysicalExecutionError::Query)?
            {
                return Err(reject());
            }
        }
        if old_to_new.len() != before.occurrence().occurrence_count()
            || all_new.len() != after.occurrence().occurrence_count()
        {
            return Err(reject());
        }
        let mut edits = SourceIssuedFiniteRelationEdit657 {
            relation: target_relation,
            removed: Vec::new(),
            updated: Vec::new(),
            created: Vec::new(),
        };
        let mut consumed = std::collections::BTreeSet::new();
        let mut proposals = Vec::new();
        for requirement in requirements {
            let (owner, previous, current) = match requirement {
                Requirement::Retire { current } => (current.owner(), None, Some(current)),
                Requirement::Reinstate { previous } => (previous.owner(), Some(previous), None),
                Requirement::Replace { current, previous } => {
                    if current.owner() != previous.owner()
                        || current.occurrence() != previous.occurrence()
                    {
                        return Err(reject());
                    }
                    (current.owner(), Some(previous), Some(current))
                }
            };
            if owner != kernel_model::CarrierOwner::Relation(map.source_relation) {
                return Err(reject());
            }
            let before_row = previous
                .map(|item| item.relation_row().ok_or_else(reject))
                .transpose()?;
            let current_row = current
                .map(|item| item.relation_row().ok_or_else(reject))
                .transpose()?;
            match (requirement, before_row, current_row) {
                (Requirement::Retire { current }, _, Some(row)) => {
                    let old_handle = current.occurrence();
                    let new_handle = *old_to_new.get(&old_handle).ok_or_else(reject)?;
                    if before.row(old_handle).as_deref() != Some(row.as_slice())
                        || !consumed.insert(new_handle)
                    {
                        return Err(reject());
                    }
                    let target_row = after.row(new_handle).ok_or_else(reject)?;
                    edits.removed.push((new_handle, target_row));
                }
                (Requirement::Reinstate { previous }, Some(row), _) => {
                    if old_to_new.contains_key(&previous.occurrence())
                        || previous.occurrence().slot >= before.occurrence().next_occurrence_slot()
                    {
                        return Err(reject());
                    }
                    let new_row = transport
                        .transform_row_local_slice(target_relation, row)
                        .map_err(PhysicalExecutionError::MigrationTransport)?;
                    proposals.push(new_row.clone());
                    edits.created.push(new_row);
                }
                (Requirement::Replace { current, .. }, Some(old), Some(new)) => {
                    let old_handle = current.occurrence();
                    let new_handle = *old_to_new.get(&old_handle).ok_or_else(reject)?;
                    if before.row(old_handle).as_deref() != Some(new.as_slice())
                        || !consumed.insert(new_handle)
                    {
                        return Err(reject());
                    }
                    let (old_target, new_target) = transport
                        .transport_row_local_inverse_pair868(target_relation, old, new)
                        .map_err(PhysicalExecutionError::MigrationTransport)?;
                    if after.row(new_handle).as_deref() != Some(new_target.as_slice()) {
                        return Err(reject());
                    }
                    proposals.push(old_target.clone());
                    edits.updated.push((new_handle, new_target, old_target));
                }
                _ => return Err(reject()),
            }
        }
        if is_set {
            let mut surviving = std::collections::BTreeSet::new();
            for handle in all_new.difference(&consumed) {
                let row = after.row(*handle).ok_or_else(reject)?;
                let key = kernel_query::canonical_row_key(
                    &row,
                    equivalences,
                    transport.target(),
                    registry,
                )
                .map_err(PhysicalExecutionError::Query)?;
                if !surviving.insert(key) {
                    return Err(reject());
                }
            }
            for row in proposals {
                let key = kernel_query::canonical_row_key(
                    &row,
                    equivalences,
                    transport.target(),
                    registry,
                )
                .map_err(PhysicalExecutionError::Query)?;
                if !surviving.insert(key) {
                    return Err(reject());
                }
            }
        }
        Ok(edits)
    }

    /// Independent cold issuer. Verify the exact source/target pair using
    /// the B1 order directly; do not construct a second rank-vector witness.
    pub(crate) fn issue_row_local_preimages718(
        source: &Self,
        target: &Self,
        transport: &kernel_transport::SchemaMigrationTransport,
    ) -> Result<Vec<kernel_durability::DurableRowLocalPreimage718>, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if source.revision() >= target.revision()
            || source.semantic_context() != transport.source()
            || target.semantic_context() != transport.target()
        {
            return Err(invalid());
        }
        let mut proofs = Vec::new();
        for definition in transport.target().schema.relations() {
            let kernel_transport::MigrationRelationSlice::RowLocal {
                source_relation,
                target_relation,
            } = transport
                .relation_slice(definition.id)
                .ok_or_else(invalid)?
            else {
                continue;
            };
            source.pin_relation_epoch307(source_relation)?;
            target.pin_relation_epoch307(target_relation)?;
            let old = source.relation(source_relation).ok_or_else(invalid)?;
            let new = target.relation(target_relation).ok_or_else(invalid)?;
            if old.occurrence().occurrence_count() != new.occurrence().occurrence_count()
                || old.occurrence().next_occurrence_slot()
                    != new.occurrence().next_occurrence_slot()
            {
                return Err(invalid());
            }
            if !old
                .occurrence()
                .iter_occurrence_handles_in_logical_order()
                .eq(new.occurrence().iter_occurrence_handles_in_logical_order())
            {
                return Err(invalid());
            }
            let plan = transport
                .verified_row_local_slice1380(target_relation)
                .map_err(PhysicalExecutionError::MigrationTransport)?;
            if plan.source_relation() != source_relation {
                return Err(invalid());
            }
            let old_occurrences = kernel_durability::RowLocalPreimages1095::try_from_ordered(
                old.occurrence()
                    .iter_occurrence_handles_by_identity1109()
                    .map(|h| {
                        if h.generation != 0 {
                            return Err("invalid RowLocal occurrence correspondence");
                        }
                        let row = old.row(h).ok_or("missing source row")?;
                        let expected = plan
                            .transform(&row)
                            .map_err(|_| "invalid RowLocal transport")?;
                        if !new.matches_raw_row1060(h, &expected) {
                            return Err("invalid RowLocal target row");
                        }
                        Ok((h, row))
                    }),
            )
            .map_err(|_| invalid())?;
            proofs.push(kernel_durability::DurableRowLocalPreimage718 {
                source_revision: source.revision(),
                target_revision: target.revision(),
                source_relation,
                target_relation,
                source_next_occurrence_slot719: Some(
                    u64::try_from(old.occurrence().next_occurrence_slot())
                        .map_err(|_| invalid())?,
                ),
                old_occurrences,
            });
        }
        proofs.sort_by_key(|proof| proof.target_relation);
        Ok(proofs)
    }

    /// Independently reissue a retained WAL preimage using the recovered
    /// source Physical/B1 and published target, including non-injective raws.
    pub(crate) fn certify_row_local_preimages718(
        source: &Self,
        target: &Self,
        transport: &kernel_transport::SchemaMigrationTransport,
        candidate: &[kernel_durability::DurableRowLocalPreimage718],
    ) -> Result<(), PhysicalExecutionError> {
        let exact = Self::issue_row_local_preimages718(source, target, transport)?;
        if exact.len() != candidate.len()
            || exact.iter().zip(candidate).any(|(issued, supplied)| {
                let mut legacy = issued.clone();
                legacy.source_next_occurrence_slot719 = supplied.source_next_occurrence_slot719;
                legacy != *supplied
                    || supplied
                        .source_next_occurrence_slot719
                        .is_some_and(|frontier| {
                            issued.source_next_occurrence_slot719 != Some(frontier)
                        })
            })
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(())
    }

    /// Recover each target relation from an independently framed WAL image and
    /// verify it against the pinned source via the compiled migration calculus.
    /// Passthrough, row-local, and query slices share one admission contract;
    /// no source FiniteModel or second retained row authority is constructed.
    pub(crate) fn recover_source_native_migration393(
        source: &Arc<Self>,
        target_revision: RevisionId,
        target: &SemanticContext,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        images: &[kernel_durability::DurablePhysicalRelationImage],
        registry: &SemanticRegistry,
        transport: &kernel_transport::SchemaMigrationTransport,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        use kernel_durability::DurableRelationLayoutKind;
        use kernel_query::RelExpr;
        if target_revision <= source.revision()
            || source.semantic_context() != transport.source()
            || target != transport.target()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let count = target.schema.relations().len();
        if count != images.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let budget = || kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let catalog_bytes =
            std::alloc::Layout::array::<&kernel_durability::DurablePhysicalRelationImage>(count)
                .map_err(|_| budget())?
                .size()
                .checked_add(
                    std::alloc::Layout::array::<Arc<DirectRelationRoot>>(count)
                        .map_err(|_| budget())?
                        .size(),
                )
                .ok_or_else(budget)?;
        let mut work = OccurrenceWork1105::new(usize::MAX).with_native_cold_scan1265();
        work.reserve_native_cold_catalog1375(catalog_bytes)?;
        // One checked borrowed index, not separate trees from schema and
        // WAL. Verify all IDs independently before decoding even one body.
        let mut indexed = Vec::new();
        indexed.try_reserve_exact(count).map_err(|_| budget())?;
        indexed.extend(images);
        work.sort_native_cold_fixed_index1421(&mut indexed, |image| image.relation)?;
        if !indexed
            .iter()
            .map(|image| image.relation)
            .eq(target.schema.relations().map(|definition| definition.id))
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let (layouts, recipe_bytes) = Self::cold_layout_recipes1421(target, recipes, &mut work)?;
        let expected_layout = |relation: &SemanticId| {
            layouts
                .binary_search_by_key(relation, |(id, _)| *id)
                .ok()
                .map(|pos| layouts[pos].1)
        };
        let binding =
            kernel_semantics::SchemaBinding::certify_source_or_new(None, target, registry)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let mut roots = Vec::new();
        roots.try_reserve_exact(count).map_err(|_| budget())?;
        // Never introduce a cold rejection for a durably accepted hot
        // candidate from an unrelated fixed-size scratch pool.
        let cold_work = std::cell::RefCell::new(work);
        // For Query, the independent cold result is the sole shallow target
        // row array. Verify it against the native physical FIFO directly;
        // never materialize a second array from the physical image.
        enum VerifiedRows1262 {
            Physical {
                locations: Vec<(StableRowHandle, PhysicalRowId)>,
            },
            Query {
                value: kernel_query::RelationValue,
                locations: Vec<(StableRowHandle, PhysicalRowId)>,
            },
        }
        impl VerifiedRows1262 {
            fn len(&self) -> usize {
                match self {
                    Self::Physical { locations } | Self::Query { locations, .. } => locations.len(),
                }
            }
        }
        for (&image, definition) in indexed.iter().zip(target.schema.relations()) {
            let relation = definition.id;
            let slice = transport
                .relation_slice(relation)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let (layout, kind) = expected_layout(&relation).unwrap_or((
                LayoutBinding::RECOVERY_ROW_STORE,
                DurableRelationLayoutKind::RowStore,
            ));
            let passthrough = if matches!(&slice,kernel_transport::MigrationRelationSlice::Passthrough{relation:original} if *original==relation)
            {
                Some(source.relation(relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                )?)
            } else {
                None
            };
            let previous_resident = cold_work.borrow().native_cold_placement_resident1349();
            let (physical, same_image) =
                ChunkAuthority62::recover_native_image_with_passthrough1405(
                    &image.bytes,
                    &mut cold_work.borrow_mut(),
                    passthrough
                        .filter(|old| old.layout == layout && old.durable_layout_kind == kind)
                        .map(|old| &old.physical),
                )?;
            let physical_resident = cold_work
                .borrow()
                .native_cold_placement_resident1349()
                .checked_sub(previous_resident)
                .ok_or_else(budget)?;
            if physical.has_external_order1055() {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
            let expected_frontier = match &slice {
                kernel_transport::MigrationRelationSlice::Passthrough { relation: original }
                | kernel_transport::MigrationRelationSlice::RowLocal {
                    source_relation: original,
                    ..
                } => source
                    .relation(*original)
                    .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(
                        *original,
                    ))?
                    .occurrence()
                    .next_occurrence_slot(),
                kernel_transport::MigrationRelationSlice::Query { .. } => {
                    match transport.bag_occurrence_query1104(relation) {
                        Some(plan) => source
                            .relation(plan.source_relation())
                            .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(
                                plan.source_relation(),
                            ))?
                            .occurrence()
                            .next_occurrence_slot(),
                        None => usize::try_from(image.next_occurrence_slot)
                            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                    }
                }
            };
            if u64::try_from(expected_frontier).ok() != Some(image.next_occurrence_slot) {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            // A same-relation passthrough must retain the source-issued B1 order.
            // Use the independently decoded physical image commitment, not row equality,
            // to reissue the immutable root and preserve historical consumer anchors.
            if let Some(old) = passthrough {
                if same_image {
                    let rel_type = RelExpr::Scan(relation).typecheck(target, registry)?;
                    if let Some(occurrence) = old.occurrence.reissue_passthrough_migration1097(
                        target_revision,
                        relation,
                        &rel_type,
                        &binding,
                        registry,
                    )? {
                        physical.visit_physical_fifo_borrowed(|_, _| Ok(()))?;
                        let owner =
                            DirectRelationRoot::cold_arc_layout1398::<DirectRelationRoot>()?;
                        cold_work
                            .borrow_mut()
                            .reserve_native_cold_layout1348(owner)?;
                        roots.push(Arc::new(DirectRelationRoot {
                            relation,
                            layout,
                            durable_layout_kind: kind,
                            physical: old.physical.clone(),
                            occurrence,
                            locations: old.locations.clone(),
                        }));
                        cold_work
                            .borrow_mut()
                            .retain_native_cold_placement1349(owner, owner)?;
                        drop(physical);
                        cold_work
                            .borrow_mut()
                            .release_native_cold_placement1377(physical_resident);
                        continue;
                    }
                }
            }
            let (verified, handles) = match &slice {
                kernel_transport::MigrationRelationSlice::Query { .. } => {
                    // Previous Query result and all nested scan arrays were
                    // consumed before its native root was pushed.
                    let count = physical.live_count_for_snapshot();
                    cold_work.borrow_mut().begin_native_cold_query1277(count);
                    let reader = crate::runtime_impl::PinnedDirectRelationRead::bind(
                        source.as_ref(),
                        source.revision(),
                    )
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
                    let value = transport
                        .evaluate_query_slice_from_source(relation, &reader, registry, &cold_work)
                        .map_err(PhysicalExecutionError::MigrationTransport)?
                        .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                    if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
                        let work = cold_work.borrow();
                        eprintln!(
                            "CONT1244_COLD_QUERY relation={relation:?} message_peak={} covered_peak={} visits={}",
                            work.message_peak1244(),
                            work.covered_scratch_peak1241(),
                            work.used()
                        );
                    }
                    let mismatch =
                        || PhysicalExecutionError::LogicalPhysicalStateMismatch(relation);
                    if count != value.rows().len() {
                        return Err(mismatch());
                    }
                    let mut raw_pair_visits = 0usize;
                    let mut raw_text_bytes = 0usize;
                    let mut pointwise_pairs = 0usize;
                    let mut pointwise_text = 0usize;
                    // Independent expected cells bound both raw verification
                    // passes, before either comparator can read Text.
                    fn charge_cold_cell1270(
                        cell: &kernel_model::Value,
                        visits: &mut usize,
                        text: &mut usize,
                        compare: impl FnOnce(
                            &mut dyn FnMut(
                                kernel_model::RawValueCompare1262,
                            )
                                -> Result<(), kernel_query::RelQueryError>,
                        )
                            -> Result<bool, kernel_query::RelQueryError>,
                    ) -> Result<bool, kernel_query::RelQueryError> {
                        use kernel_model::RawValueCompare1262::{Pair, TextBytes};
                        let fail = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
                        let shape = kernel_semantics::semantic_value_work_estimate(cell);
                        let mut pairs = shape.value_nodes;
                        let mut bytes = shape.payload_bytes.checked_mul(2).ok_or_else(fail)?;
                        compare(&mut |event| {
                            match event {
                                Pair => {
                                    pairs = pairs.checked_sub(1).ok_or_else(fail)?;
                                    *visits = visits.checked_add(1).ok_or_else(fail)?;
                                }
                                TextBytes(n) => {
                                    bytes = bytes.checked_sub(n).ok_or_else(fail)?;
                                    *text = text.checked_add(n).ok_or_else(fail)?;
                                }
                            }
                            Ok(())
                        })
                    }
                    let pointwise = transport.bag_occurrence_query1104(relation);
                    let handle_bytes = std::alloc::Layout::array::<StableRowHandle>(count)
                        .map_err(|_| kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?
                        .size();
                    let location_bytes =
                        std::alloc::Layout::array::<(StableRowHandle, PhysicalRowId)>(count)
                            .map_err(|_| {
                                kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105
                            })?
                            .size();
                    cold_work
                        .borrow_mut()
                        .reserve_native_cold_layout1348(handle_bytes)?;
                    let handles = if let Some(plan) = &pointwise {
                        let old = source.relation(plan.source_relation()).ok_or(
                            PhysicalExecutionError::MissingRuntimeRelationBinding(
                                plan.source_relation(),
                            ),
                        )?;
                        let mut handles = Vec::new();
                        handles.try_reserve_exact(count).map_err(|_| {
                            kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105
                        })?;
                        let mut expected = value.rows().iter();
                        old.visit_historical_occurrences1055::<true>(|h, row| {
                            if let Some(columns) = plan.accepted_projection_cold1653(
                                row,
                                transport.source(),
                                registry,
                                &mut cold_work.borrow_mut(),
                            )? {
                                let fail =
                                    || kernel_query::RelQueryError::InconsistentIncrementalDelta;
                                let wanted = expected.next().ok_or_else(fail)?;
                                if columns.len() != wanted.len() {
                                    return Err(fail());
                                }
                                for (&column, cell) in columns.iter().zip(wanted) {
                                    let actual = row.get(column).ok_or_else(fail)?;
                                    if !charge_cold_cell1270(
                                        cell,
                                        &mut pointwise_pairs,
                                        &mut pointwise_text,
                                        |charge| {
                                            actual
                                                .try_raw_equal1262(cell, &mut |event| charge(event))
                                        },
                                    )? {
                                        return Err(fail());
                                    }
                                }
                                handles.push(h);
                            }
                            Ok(())
                        })?;
                        if expected.next().is_some() || handles.len() != count {
                            return Err(mismatch());
                        }
                        handles
                    } else {
                        let (scratch, proof_handles) = image
                            .bytes
                            .private_query_placement_layout1348(expected_frontier, count)
                            .map_err(|_| mismatch())?;
                        if proof_handles != handle_bytes {
                            return Err(mismatch());
                        }
                        cold_work
                            .borrow_mut()
                            .reserve_native_cold_layout1348(scratch)?;
                        let handles = image
                            .bytes
                            .private_query_placement1106(expected_frontier)
                            .map_err(|_| mismatch())?;
                        cold_work
                            .borrow_mut()
                            .release_native_cold_layout1348(scratch);
                        if handles.len() != count {
                            return Err(mismatch());
                        }
                        handles
                    };
                    cold_work
                        .borrow_mut()
                        .reserve_native_cold_layout1348(location_bytes)?;
                    let mut locations = Vec::new();
                    locations.try_reserve_exact(count).map_err(|_| {
                        kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105
                    })?;
                    physical.visit_physical_fifo_borrowed(|id, raw| {
                        let rank = locations.len();
                        let expected = value.rows().get(rank).ok_or_else(mismatch)?;
                        let handle = *handles.get(rank).ok_or_else(mismatch)?;
                        if raw.columns() != expected.len()
                            || pointwise.is_none()
                                && (handle.slot != id.slot || handle.generation != id.generation)
                        {
                            return Err(mismatch());
                        }
                        for (column, cell) in expected.iter().enumerate() {
                            // Independent result is the bound: equal shapes
                            // cannot compare more pairs/text bytes than these
                            // expected cells. Misaligned images fail closed.
                            let shape = kernel_semantics::semantic_value_work_estimate(cell);
                            let mut pairs = shape.value_nodes;
                            let mut bytes =
                                shape.payload_bytes.checked_mul(2).ok_or_else(mismatch)?;
                            let equal = raw.cell(column)?.try_matches_value1262(
                                cell,
                                &mut |event| -> Result<(), PhysicalExecutionError> {
                                    use kernel_model::RawValueCompare1262::{Pair, TextBytes};
                                    match event {
                                        Pair => {
                                            pairs = pairs.checked_sub(1).ok_or_else(mismatch)?;
                                            raw_pair_visits = raw_pair_visits
                                                .checked_add(1)
                                                .ok_or_else(mismatch)?;
                                        }
                                        TextBytes(n) => {
                                            bytes = bytes.checked_sub(n).ok_or_else(mismatch)?;
                                            raw_text_bytes = raw_text_bytes
                                                .checked_add(n)
                                                .ok_or_else(mismatch)?;
                                        }
                                    }
                                    Ok(())
                                },
                            )?;
                            if !equal {
                                return Err(mismatch());
                            }
                        }
                        locations.push((handle, id));
                        Ok(())
                    })?;
                    if locations.len() != count {
                        return Err(mismatch());
                    }
                    if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
                        eprintln!(
                            "CONT1262_COLD_FIFO relation={relation:?} rows={count} raw_pair_visits={raw_pair_visits} text_bytes_requested={raw_text_bytes} pointwise_pair_visits={pointwise_pairs} pointwise_text_requested={pointwise_text} scan_requested_peak={}",
                            cold_work.borrow().native_cold_scan_peak1265()
                        );
                    }
                    (VerifiedRows1262::Query { value, locations }, handles)
                }
                kernel_transport::MigrationRelationSlice::Passthrough {
                    relation: source_relation,
                }
                | kernel_transport::MigrationRelationSlice::RowLocal {
                    source_relation, ..
                } => {
                    let old = source.relation(*source_relation).ok_or(
                        PhysicalExecutionError::MissingRuntimeRelationBinding(*source_relation),
                    )?;
                    let count = physical.live_count_for_snapshot();
                    let mismatch =
                        || PhysicalExecutionError::LogicalPhysicalStateMismatch(relation);
                    if old.physical.live_count_for_snapshot() != count
                        || old.occurrence.occurrence_count() != count
                    {
                        return Err(mismatch());
                    }
                    let row_local = if matches!(
                        &slice,
                        kernel_transport::MigrationRelationSlice::RowLocal { .. }
                    ) {
                        let plan = transport
                            .verified_row_local_slice1380(relation)
                            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
                        if plan.source_relation() != *source_relation {
                            return Err(mismatch());
                        }
                        Some(plan)
                    } else {
                        None
                    };
                    let source_width = old.occurrence.result_type().columns.len();
                    let source_bytes =
                        std::alloc::Layout::array::<kernel_model::Value>(source_width)
                            .map_err(|_| budget())?
                            .size();
                    let handle_bytes = std::alloc::Layout::array::<StableRowHandle>(count)
                        .map_err(|_| budget())?
                        .size();
                    let location_bytes =
                        std::alloc::Layout::array::<(StableRowHandle, PhysicalRowId)>(count)
                            .map_err(|_| budget())?
                            .size();
                    {
                        let mut work = cold_work.borrow_mut();
                        work.begin_native_cold_query1277(count);
                        work.reserve_native_cold_layout1348(source_bytes)?;
                        work.reserve_native_cold_layout1348(handle_bytes)?;
                        work.reserve_native_cold_layout1348(location_bytes)?;
                    }
                    let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
                    scratch
                        .try_reserve_exact(source_width)
                        .map_err(|_| budget())?;
                    let mut handles = Vec::new();
                    handles.try_reserve_exact(count).map_err(|_| budget())?;
                    let mut locations = Vec::new();
                    locations.try_reserve_exact(count).map_err(|_| budget())?;
                    let mut expected_handles =
                        old.occurrence.iter_occurrence_handles_in_logical_order();
                    physical.visit_physical_fifo_borrowed(|target_id, actual| {
                        let handle = expected_handles.next().ok_or_else(mismatch)?;
                        if handles.len() == count {
                            return Err(mismatch());
                        }
                        let source_id = old.locations.get(&handle).copied().ok_or_else(mismatch)?;
                        old.physical
                            .visit_row_at1053(source_id, &mut scratch, |previous| {
                                let transformed;
                                let expected = if let Some(plan) = &row_local {
                                    transformed = plan.transform(previous).map_err(|_| {
                                        PhysicalExecutionError::InvalidRevisionTransition
                                    })?;
                                    transformed.as_slice()
                                } else {
                                    previous
                                };
                                if actual.columns() != expected.len() {
                                    return Err(mismatch());
                                }
                                for (column, wanted) in expected.iter().enumerate() {
                                    let shape =
                                        kernel_semantics::semantic_value_work_estimate(wanted);
                                    let mut visits = shape.value_nodes;
                                    let mut text =
                                        shape.payload_bytes.checked_mul(2).ok_or_else(mismatch)?;
                                    if !actual.cell(column)?.try_matches_value1262(
                                        wanted,
                                        &mut |event| {
                                            use kernel_model::RawValueCompare1262::{
                                                Pair, TextBytes,
                                            };
                                            match event {
                                                Pair => {
                                                    visits = visits
                                                        .checked_sub(1)
                                                        .ok_or_else(mismatch)?
                                                }
                                                TextBytes(n) => {
                                                    text =
                                                        text.checked_sub(n).ok_or_else(mismatch)?
                                                }
                                            }
                                            Ok::<_, PhysicalExecutionError>(())
                                        },
                                    )? {
                                        return Err(mismatch());
                                    }
                                }
                                Ok(())
                            })?;
                        handles.push(handle);
                        locations.push((handle, target_id));
                        Ok(())
                    })?;
                    if expected_handles.next().is_some() || handles.len() != count {
                        return Err(mismatch());
                    }
                    drop(scratch);
                    cold_work
                        .borrow_mut()
                        .release_native_cold_layout1348(source_bytes);
                    (VerifiedRows1262::Physical { locations }, handles)
                }
            };
            let rel_type = RelExpr::Scan(relation).typecheck(target, registry)?;
            let count = verified.len();
            let witness = match &verified {
                VerifiedRows1262::Query { value, .. } => {
                    RelationBaseWitness::build_from_verified_cold_row_visit1353::<
                        PhysicalExecutionError,
                    >(
                        target_revision,
                        relation,
                        rel_type,
                        target,
                        registry,
                        &binding,
                        &mut cold_work.borrow_mut(),
                        |consume| {
                            for (rank, &handle) in handles.iter().enumerate() {
                                consume(handle, &value.rows()[rank])?;
                            }
                            Ok(())
                        },
                    )?
                }
                VerifiedRows1262::Physical { locations } => {
                    let width = rel_type.columns.len();
                    let scratch_bytes = std::alloc::Layout::array::<kernel_model::Value>(width)
                        .map_err(|_| budget())?
                        .size();
                    cold_work
                        .borrow_mut()
                        .reserve_native_cold_layout1348(scratch_bytes)?;
                    let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
                    scratch.try_reserve_exact(width).map_err(|_| budget())?;
                    let witness = RelationBaseWitness::build_from_verified_cold_row_visit1353::<
                        PhysicalExecutionError,
                    >(
                        target_revision,
                        relation,
                        rel_type,
                        target,
                        registry,
                        &binding,
                        &mut cold_work.borrow_mut(),
                        |consume| {
                            for &(handle, id) in locations {
                                physical.visit_row_at1053(id, &mut scratch, |row| {
                                    consume(handle, row)
                                })?;
                            }
                            Ok(())
                        },
                    )?;
                    drop(scratch);
                    cold_work
                        .borrow_mut()
                        .release_native_cold_layout1348(scratch_bytes);
                    witness
                }
            };
            let witness = witness
                .admit_recovered_cold_order1351(&handles, &mut cold_work.borrow_mut())?
                .restore_checkpoint_frontier1048(expected_frontier)?;
            if witness.occurrence_count() != count {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            drop(handles);
            let handle_bytes = std::alloc::Layout::array::<StableRowHandle>(count)
                .map_err(|_| budget())?
                .size();
            cold_work
                .borrow_mut()
                .release_native_cold_layout1348(handle_bytes);
            let mut bindings = match verified {
                VerifiedRows1262::Physical { locations }
                | VerifiedRows1262::Query { locations, .. } => locations,
            };
            if !witness
                .iter_occurrence_handles_in_logical_order()
                .eq(bindings.iter().map(|(h, _)| *h))
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            cold_work
                .borrow_mut()
                .sort_native_cold_fixed_index1421(&mut bindings, |(h, _)| *h)?;
            let layout_bytes =
                std::alloc::Layout::array::<(StableRowHandle, PhysicalRowId)>(bindings.capacity())
                    .map_err(|_| budget())?
                    .size();
            let retained =
                NativePhysicalLocations1655::compact_requested_layout1655(bindings.len())
                    .ok_or_else(budget)?;
            cold_work
                .borrow_mut()
                .reserve_native_cold_layout1348(retained)?;
            let reserved = retained.checked_add(layout_bytes).ok_or_else(budget)?;
            let len = bindings.len();
            let locations = NativePhysicalLocations1655::from_sorted_compact_stream1655(
                bindings.into_iter(),
                len,
                Default::default(),
            )
            .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ))?;
            if locations.estimated_heap_bytes() != retained {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            cold_work
                .borrow_mut()
                .retain_native_cold_placement1349(reserved, retained)?;
            roots.push(
                DirectRelationRoot {
                    relation,
                    layout,
                    durable_layout_kind: kind,
                    physical,
                    occurrence: witness,
                    locations,
                }
                .seal_native_cold_leaf1398(&mut cold_work.borrow_mut())?,
            );
        }
        let root = Self::assemble_cold_catalog1398(
            roots,
            target_revision,
            target,
            &binding,
            &mut cold_work.borrow_mut(),
        )?;
        root.certify_durable_layouts1375(
            target,
            target.schema.relations().map(|d| d.id),
            count,
            expected_layout,
        )?;
        drop(indexed);
        drop(layouts);
        let mut work = cold_work.borrow_mut();
        work.release_native_cold_catalog1375(
            catalog_bytes.checked_add(recipe_bytes).ok_or_else(budget)?,
        );
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
            eprintln!(
                "CONT1421_COLD_FIXED_INDEX probes={} catalog_bytes={} recipe_bytes={recipe_bytes}",
                work.native_cold_fixed_index_probes1421(),
                catalog_bytes
            );
        }
        Ok(root)
    }

    fn cold_layout_recipes1421(
        target: &SemanticContext,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        work: &mut OccurrenceWork1105,
    ) -> Result<
        (
            Vec<(
                SemanticId,
                (LayoutBinding, kernel_durability::DurableRelationLayoutKind),
            )>,
            usize,
        ),
        PhysicalExecutionError,
    > {
        use kernel_durability::{DurablePhysicalArtifactSpec, DurableRelationLayoutKind};
        type Entry = (SemanticId, (LayoutBinding, DurableRelationLayoutKind));
        let budget = || kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let valid = || {
            recipes.iter().filter_map(|recipe| {
                let DurablePhysicalArtifactSpec::RelationLayout {
                    relation,
                    layout_id,
                    kind,
                } = recipe
                else {
                    return None;
                };
                target.schema.relation(*relation)?;
                Some((
                    *relation,
                    (
                        LayoutBinding {
                            id: crate::LayoutId(*layout_id),
                            family: match kind {
                                DurableRelationLayoutKind::RowStore => {
                                    crate::LayoutFamily::RowStore
                                }
                                _ => crate::LayoutFamily::Columnar,
                            },
                        },
                        *kind,
                    ),
                ))
            })
        };
        let count = valid().count();
        let bytes = std::alloc::Layout::array::<Entry>(count)
            .map_err(|_| budget())?
            .size();
        work.reserve_native_cold_catalog1375(bytes)?;
        let mut entries = Vec::new();
        let result = (|| {
            entries.try_reserve_exact(count).map_err(|_| budget())?;
            entries.extend(valid());
            work.sort_native_cold_fixed_index1421(&mut entries, |(id, _)| *id)?;
            if entries.windows(2).any(|p| p[0].0 == p[1].0) {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            Ok(())
        })();
        if let Err(error) = result {
            drop(entries);
            work.release_native_cold_catalog1375(bytes);
            return Err(error);
        }
        Ok((entries, bytes))
    }

    fn assemble_cold_catalog1398(
        roots: Vec<Arc<DirectRelationRoot>>,
        revision: RevisionId,
        context: &SemanticContext,
        binding: &kernel_semantics::SchemaBinding,
        work: &mut OccurrenceWork1105,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let bad = || PhysicalExecutionError::InvalidRevisionTransition;
        let budget = || kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let n = roots.len();
        if binding.context() != context
            || n != context.schema.relations().len()
            || roots
                .iter()
                .zip(context.schema.relations())
                .any(|(root, def)| {
                    root.relation != def.id
                        || root.occurrence.relation() != def.id
                        || root.revision() != revision
                        || root.occurrence.semantic_context() != context
                })
        {
            return Err(bad());
        }
        let pages =
            PersistentOrdMap::<SemanticId, Arc<DirectRelationRoot>>::sorted_owned_layout1349(n, n)
                .ok_or_else(budget)?
                .1;
        let owner = DirectRelationRoot::cold_arc_layout1398::<Self>()?;
        let bytes = pages.checked_add(owner).ok_or_else(budget)?;
        work.reserve_native_cold_layout1348(bytes)?;
        let relations = PersistentOrdMap::from_sorted_unique_stream1079(
            roots.into_iter().map(|root| (root.relation, root)),
            n,
        )
        .ok_or_else(bad)?;
        if relations.estimated_heap_bytes() != pages {
            return Err(bad());
        }
        let root = Arc::new(Self {
            epoch_admission329: RootEpochAdmission329::ExactLeafEpoch,
            revision,
            context: binding.pinned_context(),
            relations,
            i64_indexes: PersistentOrdMap::default(),
            quotient_factors: PersistentOrdMap::default(),
            semantic_statistics: PersistentOrdMap::default(),
            advisor_managed: PersistentOrdSet::default(),
            semantic_encoding169: None,
            observable_atoms170: PersistentOrdMap::default(),
            row_occurrence_atoms171: PersistentOrdMap::default(),
            quotient_supports172: PersistentOrdMap::default(),
        });
        work.retain_native_cold_placement1349(bytes, bytes)?;
        Ok(root)
    }

    /// Certify P17's final physical layout against persisted relation recipes,
    /// independently issued by the durable semantic/artifact authority. The
    /// expected layout is never read from the physical root being checked.
    /// This is a publication admission, not a new retained layout owner.
    pub(crate) fn certify_durable_layout_recipes344(
        &self,
        context: &SemanticContext,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
    ) -> Result<(), PhysicalExecutionError> {
        if self.semantic_context() != context {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        if self.relation_count() != context.schema.relations().len() {
            return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
        }
        let wire = |id: &SemanticId| context.schema.relation(*id).is_some();
        let layout = Self::durable_relation_layout_expectations_by1375(wire, recipes)?;
        self.certify_durable_layouts1375(
            context,
            context.schema.relations().map(|d| d.id),
            context.schema.relations().len(),
            |id| layout.get(id).copied(),
        )
    }

    fn certify_durable_layouts1375(
        &self,
        context: &SemanticContext,
        relations: impl Iterator<Item = SemanticId>,
        count: usize,
        expected: impl Fn(
            &SemanticId,
        )
            -> Option<(LayoutBinding, kernel_durability::DurableRelationLayoutKind)>,
    ) -> Result<(), PhysicalExecutionError> {
        if self.semantic_context() != context {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        if self.relation_count() != count {
            return Err(PhysicalExecutionError::PhysicalRelationRegistryMismatch);
        }
        for relation in relations {
            let pinned = self.pin_relation_epoch307(relation)?;
            let (layout, kind) = expected(&relation).unwrap_or((
                LayoutBinding::RECOVERY_ROW_STORE,
                kernel_durability::DurableRelationLayoutKind::RowStore,
            ));
            if pinned.source().layout() != layout
                || pinned.source().durable_layout_kind176() != kind
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
        }
        Ok(())
    }

    /// Decode durable layout expectations without consulting any physical leaf.
    /// A relation with no explicit recipe uses the versioned default row store.
    fn durable_relation_layout_expectations344(
        schema_relations: &std::collections::BTreeSet<SemanticId>,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
    ) -> Result<
        std::collections::BTreeMap<
            SemanticId,
            (LayoutBinding, kernel_durability::DurableRelationLayoutKind),
        >,
        PhysicalExecutionError,
    > {
        Self::durable_relation_layout_expectations_by1375(
            |id| schema_relations.contains(id),
            recipes,
        )
    }

    fn durable_relation_layout_expectations_by1375(
        has_relation: impl Fn(&SemanticId) -> bool,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
    ) -> Result<
        std::collections::BTreeMap<
            SemanticId,
            (LayoutBinding, kernel_durability::DurableRelationLayoutKind),
        >,
        PhysicalExecutionError,
    > {
        use kernel_durability::DurablePhysicalArtifactSpec;
        let mut expected = std::collections::BTreeMap::new();
        for recipe in recipes {
            let DurablePhysicalArtifactSpec::RelationLayout {
                relation,
                layout_id,
                kind,
            } = recipe
            else {
                continue;
            };
            if !has_relation(relation) {
                continue;
            }
            let expectation = Self::durable_layout_binding1444(crate::LayoutId(*layout_id), *kind);
            if expected.insert(*relation, expectation).is_some() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        Ok(expected)
    }

    fn durable_layout_binding1444(
        id: crate::LayoutId,
        kind: kernel_durability::DurableRelationLayoutKind,
    ) -> (LayoutBinding, kernel_durability::DurableRelationLayoutKind) {
        let family = match kind {
            kernel_durability::DurableRelationLayoutKind::RowStore => crate::LayoutFamily::RowStore,
            _ => crate::LayoutFamily::Columnar,
        };
        (LayoutBinding { id, family }, kind)
    }

    /// Rebuild the unique physical owner from mandatory committed bytes.
    /// A missing, duplicate or foreign relation image rejects the whole catalog.
    pub(crate) fn recover_durable_images190(
        revision: &kernel_revision::Revision,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        images: &[kernel_durability::DurablePhysicalRelationImage],
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        use kernel_durability::DurableRelationLayoutKind;
        use std::collections::{BTreeMap, BTreeSet};

        let schema_relations = revision
            .semantic_context()
            .schema
            .relations()
            .map(|definition| definition.id)
            .collect::<BTreeSet<_>>();
        if images.len() != schema_relations.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if schema_relations.is_empty() {
            return Ok(Self::empty_runtime_catalog182(
                revision.id(),
                revision.semantic_context(),
            ));
        }

        let mut indexed_images = BTreeMap::new();
        for image in images {
            if indexed_images.insert(image.relation, image).is_some() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        let expected_layouts =
            Self::durable_relation_layout_expectations344(&schema_relations, recipes)?;
        let mut roots = Vec::with_capacity(schema_relations.len());
        for definition in revision.semantic_context().schema.relations() {
            let id = definition.id;
            let image = indexed_images
                .get(&id)
                .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(id))?;
            let (layout, kind) = expected_layouts.get(&id).copied().unwrap_or((
                LayoutBinding::RECOVERY_ROW_STORE,
                DurableRelationLayoutKind::RowStore,
            ));
            let witness =
                crate::RuntimeRevisionBundle::relation_base_witness_for(revision, id, registry)?
                    .restore_checkpoint_frontier1048(
                        usize::try_from(image.next_occurrence_slot)
                            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
                    )?;
            roots.push(DirectRelationRoot::recover_durable_image190(
                &witness,
                layout,
                kind,
                &image.bytes,
                revision.semantic_context(),
                registry,
            )?);
        }
        let direct = Self::assemble(roots)?;
        direct.certify_durable_layout_recipes344(revision.semantic_context(), recipes)?;
        direct.certify_revision(revision, registry)?;
        #[cfg(test)]
        CONT374_PHYSICAL_IMAGE_RECOVERIES.with(|counter| counter.set(counter.get() + 1));
        Ok(direct)
    }

    /// First half of native checkpoint admission. The independently persisted
    /// physical relation bytes are recovered exactly once; the provisional
    /// handles come from checkpoint metadata, not from a full Revision. B1 is
    /// constructed directly from those physical rows and proposed handles.
    ///
    /// This does NOT issue a trusted root. A caller must subsequently check the
    /// authenticated logical checkpoint stream against the provisional physical
    /// source and call `admit_native_scan`, otherwise it cannot be published.
    pub(crate) fn recover_provisional_checkpoint378(
        proposal: &kernel_durability::CheckpointBootstrapProposal,
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        images: &[kernel_durability::DurablePhysicalRelationImage],
        registry: &SemanticRegistry,
    ) -> Result<ProvisionalRecoveryRoot378, PhysicalExecutionError> {
        use kernel_durability::DurableRelationLayoutKind;
        use kernel_query::RelExpr;
        use std::collections::{BTreeMap, BTreeSet};
        let context = proposal.semantic_context();
        let revision = proposal.revision();
        let ids = context
            .schema
            .relations()
            .map(|def| def.id)
            .collect::<BTreeSet<_>>();
        if proposal.relation_count() > ids.len() || images.len() != ids.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut indexed = BTreeMap::new();
        for image in images {
            if !ids.contains(&image.relation) || indexed.insert(image.relation, image).is_some() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        let layouts = Self::durable_relation_layout_expectations344(&ids, recipes)?;
        let binding =
            kernel_semantics::SchemaBinding::certify_source_or_new(None, context, registry)
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
        let mut roots = Vec::with_capacity(ids.len());
        for definition in context.schema.relations() {
            let relation = definition.id;
            let image = indexed.get(&relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let (layout, kind) = layouts.get(&relation).copied().unwrap_or((
                LayoutBinding::RECOVERY_ROW_STORE,
                DurableRelationLayoutKind::RowStore,
            ));
            let physical = ChunkAuthority62::recover_native_image1032(&image.bytes)?;
            let count = physical.live_count_for_snapshot();
            if proposal.cardinality(relation).unwrap_or(0) != count {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            let rel_type = RelExpr::Scan(relation).typecheck(context, registry)?;
            let mut locations_stage =
                Vec::with_capacity_in(count, cfmd_allocator::NativeAllocation);
            let mut scratch =
                Vec::with_capacity_in(rel_type.columns.len(), cfmd_allocator::NativeAllocation);
            let witness = RelationBaseWitness::build_from_row_visit1071::<PhysicalExecutionError>(
                revision,
                relation,
                rel_type,
                context,
                registry,
                Some(&binding),
                |consume| {
                    physical.visit_physical_fifo_borrowed(|physical_id, row| {
                        let handle = proposal.handle_at(relation, locations_stage.len()).ok_or(
                            PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                        )?;
                        row.visit_values(&mut scratch, |values| consume(handle, values))?;
                        locations_stage.push((handle, physical_id));
                        Ok(())
                    })
                },
            )?
            .admit_recovered_order1106(
                &locations_stage
                    .iter()
                    .map(|(handle, _)| *handle)
                    .collect::<Vec<_>>(),
            )?
            .restore_checkpoint_frontier1048(
                usize::try_from(image.next_occurrence_slot)
                    .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
            )?;
            if locations_stage.len() != count || witness.occurrence_count() != count {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    relation,
                ));
            }
            locations_stage.sort_unstable_by_key(|(handle, _)| *handle);
            let count = locations_stage.len();
            let locations = NativePhysicalLocations1655::from_sorted_compact_stream1655(
                locations_stage.into_iter(),
                count,
                Default::default(),
            )
            .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ))?;
            roots.push(
                DirectRelationRoot {
                    relation,
                    layout,
                    durable_layout_kind: kind,
                    physical,
                    occurrence: witness,
                    locations,
                }
                .seal_source_leaf1056()?,
            );
        }
        let root = if roots.is_empty() {
            Self::empty_runtime_catalog182(revision, context)
        } else {
            Self::assemble(roots)?
        };
        root.certify_durable_layout_recipes344(context, recipes)?;
        Ok(ProvisionalRecoveryRoot378 {
            root,
            epoch: revision,
            context: context.clone(),
        })
    }

    /// Install a direct physical catalog from the authoritative logical Revision.
    ///
    /// The source carries the complete SemanticContext and SchemaBinding.
    /// Carrier-owned rows retain their original occurrence handles; an
    /// unbound/materialized source uses the canonical positional handles.
    /// The resulting aggregate owns *only* ChunkAuthority62 roots, not a
    /// PhysicalStore or any InstalledRelation. Intended for exclusive runtime
    /// bootstrap/cold recovery, not for creating a long-lived shadow cache.
    pub fn install_from_revision(
        revision: &kernel_revision::Revision,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        use kernel_query::RelExpr;
        let mut roots = Vec::new();
        for definition in revision.semantic_context().schema.relations() {
            let id = definition.id;
            let kind = RelExpr::Scan(id).typecheck(revision.semantic_context(), registry)?;
            let shared = revision.state().model.relations.get_shared(&id);
            let row_count = shared.map_or(0, kernel_model::SharedRelationRows::len);
            let mut occurrence = RelationBaseWitness::build_from_borrowed_rows_with_schema_binding(
                revision.id(),
                id,
                shared
                    .into_iter()
                    .flat_map(kernel_model::SharedRelationRows::iter),
                |position| match shared {
                    Some(rows) if rows.is_carrier_owned() => rows
                        .carrier_at(position)
                        .map(|carrier| carrier.occurrence()),
                    _ => Some(StableRowHandle {
                        slot: position,
                        generation: 0,
                    }),
                },
                kind,
                revision.semantic_context(),
                registry,
                Some(revision.schema_binding()),
            )?;
            if let Some(rows) = shared.filter(|rows| rows.is_carrier_owned()) {
                let handles = (0..rows.len())
                    .map(|i| {
                        rows.carrier_at(i)
                            .map(|c| c.occurrence())
                            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                occurrence = occurrence.admit_recovered_order1106(&handles)?;
            }
            occurrence.bind_schema_binding(revision.schema_binding().clone())?;
            if occurrence.occurrence_count() != row_count {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let physical = ChunkAuthority62::install_rows(
                &vec![PhysicalShape63::Any; occurrence.result_type().columns.len()],
                shared
                    .into_iter()
                    .flat_map(kernel_model::SharedRelationRows::iter)
                    .cloned(),
                ChunkCodec::TypedColumnsV3,
            )?;
            let mut locations = NativePhysicalLocations1655::default();
            for (slot, handle) in occurrence
                .iter_occurrence_handles_in_logical_order()
                .enumerate()
            {
                if locations
                    .insert(
                        handle,
                        PhysicalRowId {
                            slot,
                            generation: 0,
                        },
                    )
                    .is_some()
                {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
            }
            roots.push(
                DirectRelationRoot {
                    relation: id,
                    layout: LayoutBinding::RECOVERY_ROW_STORE,
                    durable_layout_kind: kernel_durability::DurableRelationLayoutKind::RowStore,
                    physical,
                    occurrence,
                    locations,
                }
                .seal_source_leaf1056()?,
            );
        }
        let root = if roots.is_empty() {
            Self::empty_runtime_catalog182(revision.id(), revision.semantic_context())
        } else {
            Self::assemble(roots)?
        };
        if root.revision() != revision.id()
            || root.semantic_context() != revision.semantic_context()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(root)
    }

    /// Check full revision/B1 correspondence before binding a direct aggregate
    /// to a new runtime root. The exact SchemaBinding is part of the check.
    /// A bad last relation cannot partially publish an earlier one.
    pub fn certify_revision(
        &self,
        revision: &kernel_revision::Revision,
        registry: &SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        certify_root_relative_revision318(
            self.revision,
            self.semantic_context(),
            self.relation_count(),
            revision,
            registry,
            |id| RootRelativeRelationRead313::from_current(self, id),
        )
    }

    /// Assemble existing direct roots without materializing or cloning rows.
    /// All B1 witnesses must certify exactly one full semantic context.
    pub fn assemble(
        roots: impl IntoIterator<Item = Arc<DirectRelationRoot>>,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let mut input = roots.into_iter();
        let first = input
            .next()
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let revision = first.revision();
        let context = first.occurrence.schema_binding().pinned_context();
        let mut relations = PersistentOrdMap::default();
        let all = std::iter::once(first).chain(input);
        for root in all {
            if root.revision() != revision
                || root.relation != root.occurrence.relation()
                || root.occurrence.semantic_context() != context.as_ref()
                || relations.insert(root.relation, root).is_some()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        Ok(Self::assemble_verified_catalog1520(
            revision,
            context,
            relations,
            RootEpochAdmission329::ExactLeafEpoch,
        ))
    }

    fn assemble_verified_catalog1520(
        revision: RevisionId,
        context: Arc<SemanticContext>,
        relations: PersistentOrdMap<SemanticId, Arc<DirectRelationRoot>>,
        epoch_admission329: RootEpochAdmission329,
    ) -> Arc<Self> {
        Arc::new(Self {
            epoch_admission329,
            revision,
            context,
            relations,
            i64_indexes: PersistentOrdMap::default(),
            quotient_factors: PersistentOrdMap::default(),
            semantic_statistics: PersistentOrdMap::default(),
            advisor_managed: PersistentOrdSet::default(),
            semantic_encoding169: None,
            observable_atoms170: PersistentOrdMap::default(),
            row_occurrence_atoms171: PersistentOrdMap::default(),
            quotient_supports172: PersistentOrdMap::default(),
        })
    }

    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.revision
    }

    #[must_use]
    pub fn semantic_context(&self) -> &SemanticContext {
        &self.context
    }

    /// Borrow the unique direct catalog. There is no runtime-side pointer index.
    pub(crate) fn relation_roots(&self) -> &PersistentOrdMap<SemanticId, Arc<DirectRelationRoot>> {
        &self.relations
    }

    #[cfg(test)]
    pub(crate) fn with_forged_locator_for_test216(
        &self,
        relation: SemanticId,
        handle: StableRowHandle,
        id: PhysicalRowId,
    ) -> Arc<Self> {
        let mut relations = self.relations.clone();
        let root = self.relation(relation).expect("test relation");
        relations.insert(relation, root.with_forged_locator_for_test215(handle, id));
        Arc::new(Self {
            epoch_admission329: RootEpochAdmission329::ExactLeafEpoch,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations,
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        })
    }

    pub fn relation(&self, id: SemanticId) -> Option<&Arc<DirectRelationRoot>> {
        self.relations.get(&id)
    }

    /// Γ admission at the single relation-set epoch: readers of this view
    /// cannot supply a foreign leaf or independently choose a revision pin.
    fn admits_leaf_epoch329(&self, leaf_epoch: RevisionId) -> bool {
        match self.epoch_admission329 {
            RootEpochAdmission329::ExactLeafEpoch => leaf_epoch == self.revision,
            RootEpochAdmission329::SparseCertified { inherited_before } => {
                inherited_before < self.revision && leaf_epoch <= self.revision
            }
        }
    }

    pub(crate) fn pin_relation_epoch307(
        &self,
        id: SemanticId,
    ) -> Result<RootPinnedRelationEpoch<'_>, PhysicalExecutionError> {
        RootPinnedRelationEpoch::admit(self, id)
    }

    #[cfg(test)]
    pub(crate) fn forged_unadmitted_epoch_for_test307(&self, revision: RevisionId) -> Arc<Self> {
        Arc::new(Self {
            epoch_admission329: RootEpochAdmission329::ExactLeafEpoch,
            revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        })
    }

    /// The sparse root issuer retained this exact schema and predecessor
    /// cut. Every shared leaf formerly admitted under that predecessor
    /// remains admissible by the new root-relative epoch predicate.
    pub(crate) fn admits_inherited_catalog1551(&self, prior: &Self) -> bool {
        Arc::ptr_eq(&self.context, &prior.context)
            && self.relations.len() == prior.relations.len()
            && matches!(self.epoch_admission329,RootEpochAdmission329::SparseCertified{inherited_before}
                if inherited_before==prior.revision && prior.revision<self.revision)
    }

    pub(crate) fn relation_layouts190(&self) -> PersistentOrdMap<SemanticId, LayoutBinding> {
        self.relations
            .iter()
            .map(|(&id, root)| (id, root.layout()))
            .collect()
    }

    #[must_use]
    pub fn relation_count(&self) -> usize {
        self.relations.len()
    }

    /// Physical FIFO observed through the sole direct authority. Reject a
    /// layout mismatch instead of silently reading a different relation view.
    pub fn logical_rows_with_handles(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<(PhysicalRowId, Row)>, PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, relation)?.rows(layout)
    }

    /// Exact generational physical IDs, in the source-certified FIFO order.
    pub fn logical_row_handles(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        self.logical_rows_with_handles(relation, layout)
            .map(|rows| rows.into_iter().map(|(id, _)| id).collect())
    }

    #[must_use]
    pub(crate) fn direct_i64_index_bindings165(&self) -> Vec<I64IndexBinding> {
        self.i64_indexes.keys().copied().collect()
    }

    #[cfg(test)]
    pub(crate) fn i64_index(&self, binding: I64IndexBinding) -> Option<&MaterializedI64IndexState> {
        self.i64_indexes.get(&binding).map(Arc::as_ref)
    }

    #[cfg(test)]
    pub(crate) fn observable_atom_state(
        &self,
        binding: &SemanticIndexBinding,
    ) -> Option<&MaterializedObservableAtomState> {
        self.observable_state170(binding)
    }

    #[cfg(test)]
    pub(crate) fn has_semantic_statistics_for_test(&self, binding: &SemanticIndexBinding) -> bool {
        self.semantic_statistics.contains_key(binding)
    }

    #[cfg(test)]
    pub(crate) fn observable_atom_states_for_test(
        &self,
    ) -> &PersistentOrdMap<SemanticIndexBinding, Arc<MaterializedObservableAtomState>> {
        &self.observable_atoms170
    }

    #[cfg(test)]
    pub(crate) fn row_occurrence_atoms_for_test(
        &self,
    ) -> &PersistentOrdMap<(SemanticId, crate::LayoutId), Arc<MaterializedObservableAtomState>>
    {
        &self.row_occurrence_atoms171
    }

    #[cfg(test)]
    pub(crate) fn semantic_quotient_factors_for_test(
        &self,
    ) -> &PersistentOrdMap<SemanticIndexBinding, Arc<MaterializedSemanticQuotientFactorState>> {
        &self.quotient_factors
    }

    #[cfg(test)]
    pub(crate) fn advisor_managed_artifacts_for_test(
        &self,
    ) -> &PersistentOrdSet<UnifiedArtifactId> {
        self.advisor_provenance168()
    }

    /// Deterministic retained-byte estimate for the sole direct catalog.
    /// Physical bytes are measured from its exact checkpoint encoding; optional
    /// immutable artifacts use the same estimators as the former native owner.
    pub(crate) fn estimated_physical_artifact_bytes184(
        &self,
    ) -> Result<usize, PhysicalExecutionError> {
        use crate::storage_impl::{
            i64_index_estimated_retained_bytes, observable_atom_estimated_retained_bytes,
            quotient_factor_estimated_retained_bytes, semantic_statistics_estimated_retained_bytes,
        };
        let rnd84_t0 = std::time::Instant::now();
        let mut encoded_bytes = 0usize;
        let mut encoded_relations = 0usize;
        let mut bytes = std::mem::size_of::<Self>();
        for root in self.relations.values() {
            let n = root.checkpoint_physical_len177()?;
            encoded_bytes = encoded_bytes.saturating_add(n);
            encoded_relations += 1;
            bytes = bytes.saturating_add(n);
        }
        for state in self.i64_indexes.values() {
            bytes = bytes.saturating_add(i64_index_estimated_retained_bytes(state));
        }
        for state in self.quotient_factors.values() {
            bytes = bytes.saturating_add(quotient_factor_estimated_retained_bytes(state));
        }
        for state in self.semantic_statistics.values() {
            bytes = bytes.saturating_add(semantic_statistics_estimated_retained_bytes(state));
        }
        for state in self
            .observable_atoms170
            .values()
            .chain(self.row_occurrence_atoms171.values())
        {
            bytes = bytes.saturating_add(observable_atom_estimated_retained_bytes(state));
        }
        if std::env::var_os("CFMD_RND84_STAGE").is_some() {
            eprintln!(
                "RND84_ESTIMATE|elapsed_ms={:.3}|encoded_bytes={}|relations={}|estimated_bytes={}",
                rnd84_t0.elapsed().as_secs_f64() * 1000.0,
                encoded_bytes,
                encoded_relations,
                bytes
            );
        }
        Ok(bytes)
    }

    /// Retained-byte estimate for exactly the advisor-owned artifacts in this
    /// single source-native root. Persisted advisor recipes are rebound only
    /// after verified core admission, so manual pins never enter this total.
    pub(crate) fn advisor_estimated_retained_bytes584(
        &self,
    ) -> Result<usize, PhysicalExecutionError> {
        use crate::storage_impl::{
            i64_index_estimated_retained_bytes, observable_atom_estimated_retained_bytes,
            quotient_factor_estimated_retained_bytes, semantic_statistics_estimated_retained_bytes,
        };
        let mut bytes = 0_usize;
        for item in &self.advisor_managed {
            let estimate = match item {
                UnifiedArtifactId::I64Index(binding) => i64_index_estimated_retained_bytes(
                    self.i64_indexes
                        .get(binding)
                        .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?,
                ),
                UnifiedArtifactId::SemanticFiber { binding, profile } => match profile {
                    SemanticFiberProfile::Cardinality => {
                        semantic_statistics_estimated_retained_bytes(
                            self.semantic_statistics
                                .get(binding)
                                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?,
                        )
                    }
                    SemanticFiberProfile::Quotient => quotient_factor_estimated_retained_bytes(
                        self.quotient_factors
                            .get(binding)
                            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?,
                    ),
                    SemanticFiberProfile::Observable => observable_atom_estimated_retained_bytes(
                        self.observable_atoms170
                            .get(binding)
                            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?,
                    ),
                },
                UnifiedArtifactId::SemanticQuotientSupport(_) => {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
            };
            bytes = bytes.saturating_add(estimate);
        }
        Ok(bytes)
    }

    /// Immutable, source-identity-preserving removal of *only* optional
    /// advisor-owned derivatives. Manual pins and B1 relation leaf Arcs survive.
    pub(crate) fn without_advisor_derivative585(
        self: &Arc<Self>,
        artifact: &UnifiedArtifactId,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if !self.advisor_managed.contains(artifact) {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let mut indexes = self.i64_indexes.clone();
        let mut quotients = self.quotient_factors.clone();
        let mut statistics = self.semantic_statistics.clone();
        let mut observables = self.observable_atoms170.clone();
        match artifact {
            UnifiedArtifactId::I64Index(binding) => {
                if indexes.remove(binding).is_none() {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
            }
            UnifiedArtifactId::SemanticFiber { binding, profile } => {
                let removed = match profile {
                    SemanticFiberProfile::Quotient => quotients.remove(binding).is_some(),
                    SemanticFiberProfile::Cardinality => statistics.remove(binding).is_some(),
                    SemanticFiberProfile::Observable => observables.remove(binding).is_some(),
                };
                if !removed {
                    return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
                }
            }
            UnifiedArtifactId::SemanticQuotientSupport(_) => {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
        }
        let mut managed = self.advisor_managed.clone();
        managed.remove(artifact);
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: indexes,
            quotient_factors: quotients,
            semantic_statistics: statistics,
            advisor_managed: managed,
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: observables,
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    /// One physical image producer used by active checkpoint/full-transition
    /// WAL issuance. The same encoder also accepts an admitted sparse root.
    pub(crate) fn durable_physical_images324(
        &self,
    ) -> Result<Vec<kernel_durability::DurablePhysicalRelationImage>, PhysicalExecutionError> {
        root_relative_physical_images324(
            self.revision,
            self.semantic_context(),
            self.relation_count(),
            |id| RootRelativeRelationRead313::from_current(self, id),
        )
    }

    /// Exact eligibility predicate of the layout-only durable recipe export,
    /// without materializing or sorting a fresh artifact roster.
    pub(crate) fn has_only_relation_layout_artifacts1444(&self) -> bool {
        self.i64_indexes.is_empty()
            && self.quotient_factors.is_empty()
            && self.semantic_statistics.is_empty()
            && self.observable_atoms170.is_empty()
    }

    /// Exact durability recipes from the sole direct physical authority.
    /// Layout kinds are imported native metadata; physical rows remain in the
    /// direct ChunkAuthority, not an InstalledRelation shadow.
    #[must_use]
    pub fn durable_physical_artifact_specs176(
        &self,
    ) -> Vec<kernel_durability::DurablePhysicalArtifactSpec> {
        use kernel_durability::{DurablePhysicalArtifactSpec as Spec, DurableSemanticKeyPart};
        let parts = |binding: &SemanticIndexBinding| {
            binding
                .key_parts
                .iter()
                .map(|part| DurableSemanticKeyPart {
                    column: part.column,
                    equivalence: part.equivalence,
                })
                .collect::<Vec<_>>()
        };
        let mut specs = Vec::new();
        for (&relation, root) in &self.relations {
            specs.push(Spec::RelationLayout {
                relation,
                layout_id: root.layout.id.0,
                kind: root.durable_layout_kind,
            });
        }
        for binding in self.i64_indexes.keys() {
            specs.push(Spec::I64Index {
                relation: binding.relation,
                key_column: binding.key_column,
                equivalence: binding.equivalence,
                advisor_managed: self
                    .advisor_managed
                    .contains(&UnifiedArtifactId::I64Index(*binding)),
            });
        }
        for binding in self.quotient_factors.keys() {
            specs.push(Spec::SemanticQuotientFactor {
                relation: binding.relation,
                key_parts: parts(binding),
                advisor_managed: self
                    .advisor_managed
                    .contains(&UnifiedArtifactId::semantic_quotient(binding.clone())),
            });
        }
        for binding in self.semantic_statistics.keys() {
            specs.push(Spec::SemanticStatistics {
                relation: binding.relation,
                key_parts: parts(binding),
                advisor_managed: self
                    .advisor_managed
                    .contains(&UnifiedArtifactId::semantic_cardinality(binding.clone())),
            });
        }
        for binding in self.observable_atoms170.keys() {
            specs.push(Spec::ObservableAtom {
                relation: binding.relation,
                key_parts: parts(binding),
                advisor_managed: self
                    .advisor_managed
                    .contains(&UnifiedArtifactId::semantic_observable(binding.clone())),
            });
        }
        specs.sort();
        specs.dedup();
        specs
    }

    /// Source-issued I64 and SAMF core bytes in physical FIFO order. Uses
    /// direct physical IDs and retains no duplicate PhysicalStore.
    pub fn durable_artifact_cores176(
        &self,
    ) -> Result<Vec<kernel_durability::DurableArtifactCore>, PhysicalExecutionError> {
        let mut cores = Vec::new();
        for binding in self.i64_indexes.keys() {
            let admitted = self.read_relation_epoch320(binding.relation, binding.layout)?;
            let keys_by_ordinal = admitted
                .ordered()?
                .into_iter()
                .map(|(_, row)| match row.get(binding.key_column) {
                    Some(kernel_model::Value::I64(value)) => Ok(*value),
                    _ => Err(PhysicalExecutionError::PhysicalTypeMismatch),
                })
                .collect::<Result<Vec<_>, _>>()?;
            cores.push(kernel_durability::DurableArtifactCore::I64Index {
                source_revision: self.revision,
                relation: binding.relation,
                key_column: binding.key_column,
                equivalence: binding.equivalence,
                keys_by_ordinal,
            });
        }
        for (_, state) in &self.quotient_factors {
            cores.push(state.durable_core_from_source583(self.revision, self)?);
        }
        for (binding, state) in &self.semantic_statistics {
            let admitted = self.read_relation_epoch320(binding.relation, binding.layout)?;
            cores.push(state.durable_core_direct582(self.revision, &admitted)?);
        }
        for (binding, state) in &self.observable_atoms170 {
            let admitted = self.read_relation_epoch320(binding.relation, binding.layout)?;
            cores.push(state.durable_core(self.revision, &admitted)?);
        }
        cores.sort();
        cores.dedup();
        Ok(cores)
    }

    /// Whole-root immutable admission/eviction of advisor-owned I64 artifacts.
    /// Manually installed indexes are never removed or relabeled.
    pub(crate) fn apply_i64_advice184(
        self: &Arc<Self>,
        selected: &std::collections::BTreeSet<I64IndexBinding>,
        prepared: &std::collections::BTreeMap<I64IndexBinding, MaterializedI64IndexState>,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let mut indexes = self.i64_indexes.clone();
        let mut managed = self.advisor_managed.clone();
        for artifact in &self.advisor_managed {
            if let UnifiedArtifactId::I64Index(binding) = artifact {
                if !selected.contains(binding) {
                    indexes.remove(binding);
                    managed.remove(artifact);
                }
            }
        }
        for binding in selected {
            if indexes.contains_key(binding) {
                continue;
            }
            let state = prepared
                .get(binding)
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            indexes.insert(*binding, Arc::new(state.clone()));
            managed.insert(UnifiedArtifactId::I64Index(*binding));
        }
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: indexes,
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: managed,
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    /// Apply one immutable observable-advisor decision to the single direct owner.
    /// Manual SAMF and unrelated families are never evicted by automatic advice.
    /// Publish advisor decisions through one direct encoded-class catalog.
    /// Each newly selected SAMF extends the predecessor's EqClassId authority;
    /// a per-binding temporary catalog would corrupt multi-index identity.
    pub(crate) fn apply_observable_advice185(
        self: &Arc<Self>,
        selected: &std::collections::BTreeSet<SemanticIndexBinding>,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let mut atoms = self.observable_atoms170.clone();
        let mut managed = self.advisor_managed.clone();
        for artifact in &self.advisor_managed {
            if let UnifiedArtifactId::SemanticFiber {
                binding,
                profile: SemanticFiberProfile::Observable,
            } = artifact
            {
                if !selected.contains(binding) {
                    atoms.remove(binding);
                    managed.remove(artifact);
                }
            }
        }
        let mut successor = Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: atoms,
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        });
        for binding in selected {
            if successor.observable_state170(binding).is_none() {
                successor = successor.with_observable170(binding.clone(), registry)?;
                managed.insert(UnifiedArtifactId::semantic_observable(binding.clone()));
            }
        }
        successor.with_advisor_provenance168(managed)
    }

    pub(crate) fn i64_index_state184(
        &self,
        binding: I64IndexBinding,
    ) -> Option<&MaterializedI64IndexState> {
        self.i64_indexes.get(&binding).map(Arc::as_ref)
    }

    /// Install one actual native-compatible I64 index into this *same* immutable
    /// direct catalog; old snapshots and physical rows are not copied.
    pub fn with_i64_index(
        self: &Arc<Self>,
        binding: I64IndexBinding,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.i64_indexes.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let root = self.read_relation_epoch320(binding.relation, binding.layout)?;
        let index = MaterializedI64IndexState::build_root_relative321(
            binding,
            &root,
            self.semantic_context(),
            registry,
        )?;
        let mut indexes = self.i64_indexes.clone();
        indexes.insert(binding, Arc::new(index));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: indexes,
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    /// Independent ordinal proof for a durable core that policy will not retain.
    /// No buckets, class fabric, quotient retention or statistics map are built.
    /// B1 row order is the authority; the persisted byte encoding is only a
    /// claim, checked against canonical keys recomputed from that authority.
    pub(crate) fn verify_unmaterialized_core586(
        &self,
        recipe: &kernel_durability::DurablePhysicalArtifactSpec,
        core: &kernel_durability::DurableArtifactCore,
        registry: &SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        use crate::semantic_quotient_store::SemanticQuotientStoreView;
        use kernel_durability::{DurableArtifactCore as Core, DurablePhysicalArtifactSpec as Spec};
        match (recipe, core) {
            (
                Spec::I64Index {
                    relation,
                    key_column,
                    equivalence,
                    ..
                },
                Core::I64Index {
                    keys_by_ordinal, ..
                },
            ) => {
                let leaf = self.relation(*relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
                )?;
                let reader = self.read_relation_epoch320(*relation, leaf.layout())?;
                let definition = self
                    .semantic_context()
                    .schema
                    .relation(*relation)
                    .ok_or(kernel_query::RelQueryError::UnknownRelation(*relation))?;
                if definition.columns != reader.result_type().columns
                    || definition.semantics != reader.result_type().semantics
                {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
                let Some(eq) = registry
                    .resolve_primitive_equivalence(self.semantic_context(), *equivalence)?
                else {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                };
                if !matches!(
                    eq.bind_right(&kernel_model::Value::I64(0)),
                    Ok(kernel_semantics::BoundPrimitivePredicate::I64(_))
                ) {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
                let mut ordinal = 0;
                let mut rejected = false;
                reader
                    .visit_logical_rows(&mut |row| {
                        match (keys_by_ordinal.get(ordinal), row.get(*key_column)) {
                            (Some(expected), Some(kernel_model::Value::I64(actual)))
                                if expected == actual => {}
                            _ => {
                                rejected = true;
                                return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
                            }
                        }
                        ordinal += 1;
                        Ok(())
                    })
                    .map_err(|_| PhysicalExecutionError::PhysicalTypeMismatch)?;
                if rejected || ordinal != keys_by_ordinal.len() {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
            }
            (
                Spec::SemanticQuotientFactor {
                    relation,
                    key_parts,
                    ..
                },
                Core::SemanticQuotientFactor {
                    encoded_keys_by_ordinal,
                    ..
                },
            )
            | (
                Spec::SemanticStatistics {
                    relation,
                    key_parts,
                    ..
                },
                Core::SemanticStatistics {
                    encoded_keys_by_ordinal,
                    ..
                },
            )
            | (
                Spec::ObservableAtom {
                    relation,
                    key_parts,
                    ..
                },
                Core::ObservableAtom {
                    encoded_keys_by_ordinal,
                    ..
                },
            ) => {
                let leaf = self.relation(*relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
                )?;
                let binding = crate::recovery::recovered_semantic_index_binding(
                    *relation,
                    leaf.layout(),
                    key_parts,
                )?;
                let context = self.semantic_context();
                if matches!(recipe, Spec::SemanticStatistics { .. }) {
                    crate::semantic_key::resolve_primitive_semantic_index_binding(
                        &binding, context, registry,
                    )?;
                } else {
                    crate::semantic_key::resolve_semantic_key_binding(&binding, context, registry)?;
                    crate::semantic_key::semantic_key_structural_definitions_for_equivalences(
                        binding.key_parts.iter().map(|part| part.equivalence),
                        context,
                        registry,
                    )?;
                }
                let compiled = binding
                    .key_parts
                    .iter()
                    .map(|part| {
                        registry
                            .compile_equivalence(context, part.equivalence)
                            .map_err(PhysicalExecutionError::from)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let columns = binding
                    .key_parts
                    .iter()
                    .map(|part| part.column)
                    .collect::<Vec<_>>();
                let mut ordinal = 0;
                let source = self.read_relation_epoch320(*relation, binding.layout)?;
                source.visit_semantic_quotient_columns(
                    *relation,
                    binding.layout,
                    &columns,
                    &mut |_, values| {
                        if values.len() != compiled.len() {
                            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                        }
                        let keys = compiled
                            .iter()
                            .zip(values)
                            .map(|(eq, value)| {
                                eq.canonical_key(value)
                                    .map_err(PhysicalExecutionError::from)
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        let expected = encoded_keys_by_ordinal
                            .get(ordinal)
                            .ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
                        if kernel_semantics::encode_canonical_eq_key_tuple(&keys) != *expected {
                            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                        }
                        ordinal += 1;
                        Ok(())
                    },
                )?;
                if ordinal != encoded_keys_by_ordinal.len() {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
            }
            _ => return Err(PhysicalExecutionError::PhysicalTypeMismatch),
        }
        Ok(())
    }

    /// Admit persisted I64 ordinals against source-issued B1 row IDs and values.
    /// The physical relation leaves and their epochs are never replaced.
    pub(crate) fn with_durable_i64_index581(
        self: &Arc<Self>,
        binding: I64IndexBinding,
        keys_by_ordinal: &[i64],
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.i64_indexes.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let root = self.read_relation_epoch320(binding.relation, binding.layout)?;
        let index = MaterializedI64IndexState::build_from_durable_core581(
            binding,
            &root,
            self.semantic_context(),
            registry,
            keys_by_ordinal,
        )?;
        let mut indexes = self.i64_indexes.clone();
        indexes.insert(binding, Arc::new(index));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: indexes,
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    /// Install the *same* native semantic quotient-factor authority directly
    /// over borrowed source-native columns. No InstalledRelation is introduced.
    pub fn with_quotient_factor(
        self: &Arc<Self>,
        binding: SemanticIndexBinding,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.quotient_factors.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .admit_layout(binding.layout)?;
        let factor = MaterializedSemanticQuotientFactorState::build(
            binding.clone(),
            self.as_ref(),
            self.semantic_context(),
            registry,
        )?;
        let mut factors = self.quotient_factors.clone();
        factors.insert(binding, Arc::new(factor));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: factors,
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    /// Install the *existing native* cardinality-only semantic authority in
    /// this same direct physical root, without building an InstalledRelation.
    pub fn with_semantic_statistics167(
        self: &Arc<Self>,
        binding: SemanticIndexBinding,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.semantic_statistics.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .admit_layout(binding.layout)?;
        let state = MaterializedSemanticStatisticsState::build_direct167(
            binding.clone(),
            self,
            self.semantic_context(),
            registry,
        )?;
        let mut statistics = self.semantic_statistics.clone();
        statistics.insert(binding, Arc::new(state));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: statistics,
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    pub(crate) fn with_durable_semantic_quotient583(
        self: &Arc<Self>,
        binding: SemanticIndexBinding,
        encoded_keys_by_ordinal: &[Vec<u8>],
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.quotient_factors.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .admit_layout(binding.layout)?;
        let state = MaterializedSemanticQuotientFactorState::build_from_durable_core583(
            binding.clone(),
            self.as_ref(),
            self.semantic_context(),
            registry,
            encoded_keys_by_ordinal,
        )?;
        let mut factors = self.quotient_factors.clone();
        factors.insert(binding, Arc::new(state));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: factors,
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    pub(crate) fn with_durable_semantic_statistics582(
        self: &Arc<Self>,
        binding: SemanticIndexBinding,
        encoded_keys_by_ordinal: &[Vec<u8>],
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.semantic_statistics.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let source = self.read_relation_epoch320(binding.relation, binding.layout)?;
        let state = MaterializedSemanticStatisticsState::build_from_durable_core582(
            binding.clone(),
            &source,
            self.semantic_context(),
            registry,
            encoded_keys_by_ordinal,
        )?;
        let mut statistics = self.semantic_statistics.clone();
        statistics.insert(binding, Arc::new(state));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: statistics,
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    /// Import the native revision-scoped class/column identity into this one
    /// immutable direct root, after validating every physical ID and key.
    pub(crate) fn with_semantic_encoding169(
        self: &Arc<Self>,
        authority: Option<DirectSemanticEncodedAuthority169>,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.semantic_encoding169.is_some() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: authority.map(Arc::new),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    /// One directly owned SAMF using the existing native fabric type and the
    /// same atomic semantic class catalog already imported by CONT169.
    pub(crate) fn with_observable170(
        self: &Arc<Self>,
        binding: SemanticIndexBinding,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.observable_atoms170.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let relation = self.read_relation_epoch320(binding.relation, binding.layout)?;
        let encoding = DirectSemanticEncodedAuthority169::extend_direct185(
            self.semantic_encoding169.as_deref(),
            self,
            &binding,
            registry,
        )?;
        let state = encoding.observable_state170(
            binding.clone(),
            &relation,
            self.semantic_context(),
            registry,
        )?;
        let mut atoms = self.observable_atoms170.clone();
        atoms.insert(binding, Arc::new(state));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: Some(Arc::new(encoding)),
            observable_atoms170: atoms,
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    /// Install one validated durable SAMF image into this immutable direct root.
    /// Canonical keys are decoded from the committed core, not recomputed to
    /// construct the class columns; physical-row validation remains mandatory.
    pub(crate) fn with_durable_observable193(
        self: &Arc<Self>,
        binding: SemanticIndexBinding,
        encoded_keys_by_ordinal: &[Vec<u8>],
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.observable_atoms170.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let relation = self.read_relation_epoch320(binding.relation, binding.layout)?;
        let encoding = DirectSemanticEncodedAuthority169::from_durable_core193(
            self.semantic_encoding169.as_deref(),
            self,
            &binding,
            encoded_keys_by_ordinal,
            registry,
        )?;
        let state = encoding.observable_state170(
            binding.clone(),
            &relation,
            self.semantic_context(),
            registry,
        )?;
        match state.durable_core(self.revision, &relation)? {
            kernel_durability::DurableArtifactCore::ObservableAtom {
                encoded_keys_by_ordinal: actual,
                ..
            } if actual == encoded_keys_by_ordinal => {}
            _ => return Err(PhysicalExecutionError::PhysicalTypeMismatch),
        }
        let mut atoms = self.observable_atoms170.clone();
        atoms.insert(binding, Arc::new(state));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: Some(Arc::new(encoding)),
            observable_atoms170: atoms,
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    pub(crate) fn observable_state170(
        &self,
        binding: &SemanticIndexBinding,
    ) -> Option<&MaterializedObservableAtomState> {
        self.observable_atoms170.get(binding).map(Arc::as_ref)
    }

    /// Update only mutated SAMF members; untouched fibers share Arc roots.
    fn advance_observable170(
        &self,
        changes: &std::collections::BTreeMap<
            SemanticId,
            crate::physical_delta::PhysicalRelationDelta,
        >,
        encoding: Option<&DirectSemanticEncodedAuthority169>,
        registry: &SemanticRegistry,
    ) -> Result<
        PersistentOrdMap<SemanticIndexBinding, Arc<MaterializedObservableAtomState>>,
        PhysicalExecutionError,
    > {
        let mut result = self.observable_atoms170.clone();
        for (binding, current) in &self.observable_atoms170 {
            let encoding = encoding.ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let next = current.advance_direct170(
                changes.get(&binding.relation),
                encoding,
                self.semantic_context(),
                registry,
            )?;
            result.insert(binding.clone(), Arc::new(next));
        }
        Ok(result)
    }

    /// Source-native full-row occurrence SAMF. The key (relation, layout)
    /// is unique and the binding must refer to an existing direct root.
    pub(crate) fn with_row_occurrence171(
        self: &Arc<Self>,
        binding: SemanticIndexBinding,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        let key = (binding.relation, binding.layout.id);
        if self.row_occurrence_atoms171.contains_key(&key) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let relation = self.read_relation_epoch320(binding.relation, binding.layout)?;
        let encoded = DirectSemanticEncodedAuthority169::extend_direct185(
            self.semantic_encoding169.as_deref(),
            self,
            &binding,
            registry,
        )?;
        let state =
            encoded.observable_state170(binding, &relation, self.semantic_context(), registry)?;
        let mut rows = self.row_occurrence_atoms171.clone();
        rows.insert(key, Arc::new(state));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: Some(Arc::new(encoded)),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: rows,
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    pub(crate) fn row_occurrence_state171(
        &self,
        relation: SemanticId,
        layout: crate::LayoutId,
    ) -> Option<&MaterializedObservableAtomState> {
        self.row_occurrence_atoms171
            .get(&(relation, layout))
            .map(Arc::as_ref)
    }

    fn advance_row_occurrence171(
        &self,
        changes: &std::collections::BTreeMap<
            SemanticId,
            crate::physical_delta::PhysicalRelationDelta,
        >,
        encoding: Option<&DirectSemanticEncodedAuthority169>,
        registry: &SemanticRegistry,
    ) -> Result<
        PersistentOrdMap<(SemanticId, crate::LayoutId), Arc<MaterializedObservableAtomState>>,
        PhysicalExecutionError,
    > {
        let mut updated = self.row_occurrence_atoms171.clone();
        for (key, current) in &self.row_occurrence_atoms171 {
            let encoded = encoding.ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            let next = current.advance_direct170(
                changes.get(&key.0),
                encoded,
                self.semantic_context(),
                registry,
            )?;
            updated.insert(*key, Arc::new(next));
        }
        Ok(updated)
    }

    pub(crate) fn encoded_class169(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        column: usize,
        equivalence: SemanticId,
        row: PhysicalRowId,
    ) -> Option<kernel_types::EqClassId> {
        self.semantic_encoding169.as_ref()?.class_for_row(
            relation,
            layout,
            column,
            equivalence,
            row,
        )
    }

    pub(crate) fn encoded_column_count169(&self) -> usize {
        self.semantic_encoding169
            .as_ref()
            .map_or(0, |state| state.columns_len())
    }

    /// Preserve exact manual/advisor management provenance in the only direct
    /// catalog. An unknown/missing artifact cannot be silently reclassified as
    /// a manual index during exclusive owner replacement or checkpoint recovery.
    pub(crate) fn with_advisor_provenance168(
        self: &Arc<Self>,
        managed: PersistentOrdSet<UnifiedArtifactId>,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        for item in &managed {
            let installed = match item {
                UnifiedArtifactId::I64Index(binding) => self.i64_indexes.contains_key(binding),
                UnifiedArtifactId::SemanticFiber { binding, profile } => match profile {
                    SemanticFiberProfile::Cardinality => {
                        self.semantic_statistics.contains_key(binding)
                    }
                    SemanticFiberProfile::Quotient => self.quotient_factors.contains_key(binding),
                    SemanticFiberProfile::Observable => {
                        self.observable_atoms170.contains_key(binding)
                    }
                },
                UnifiedArtifactId::SemanticQuotientSupport(_) => false,
            };
            if !installed {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
        }
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: managed,
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: self.quotient_supports172.clone(),
        }))
    }

    #[must_use]
    pub(crate) fn advisor_provenance168(&self) -> &PersistentOrdSet<UnifiedArtifactId> {
        &self.advisor_managed
    }

    /// Source-bound cardinality snapshot (no quotient-factor requirement).
    pub fn semantic_statistics167(
        &self,
        binding: &SemanticIndexBinding,
        registry: &SemanticRegistry,
    ) -> Result<SemanticKeyStatistics, PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .admit_layout(binding.layout)?;
        let state = self
            .semantic_statistics
            .get(binding)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        if !state.compatible_with(self.semantic_context(), registry)? {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        Ok(state.snapshot())
    }

    pub(crate) fn statistics_masses167(
        &self,
        binding: &SemanticIndexBinding,
        registry: &SemanticRegistry,
    ) -> Result<Vec<(Vec<kernel_semantics::CanonicalEqKey>, usize)>, PhysicalExecutionError> {
        self.semantic_statistics167(binding, registry)?;
        Ok(self
            .semantic_statistics
            .get(binding)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?
            .canonical_masses167())
    }

    #[must_use]
    pub(crate) fn has_quotient_factor166(&self, binding: &SemanticIndexBinding) -> bool {
        self.quotient_factors.contains_key(binding)
    }

    /// Exact physical-ID row key of an installed quotient factor.
    pub(crate) fn quotient_row_key166(
        &self,
        binding: &SemanticIndexBinding,
        row_id: PhysicalRowId,
        registry: &SemanticRegistry,
    ) -> Result<Option<Vec<kernel_semantics::CanonicalEqKey>>, PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .admit_layout(binding.layout)?;
        let factor = self
            .quotient_factors
            .get(binding)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        if !factor.compatible_with(self.semantic_context(), registry)? {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        Ok(factor.full_key_for(row_id).map(ToOwned::to_owned))
    }

    /// Source-bound quotient cardinalities, shared with the native statistics type.
    pub fn quotient_statistics166(
        &self,
        binding: &SemanticIndexBinding,
        registry: &SemanticRegistry,
    ) -> Result<SemanticKeyStatistics, PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .admit_layout(binding.layout)?;
        let factor = self
            .quotient_factors
            .get(binding)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        if !factor.compatible_with(self.semantic_context(), registry)? {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        Ok(factor.statistics_snapshot())
    }

    /// Visit retained canonical Γ-masses without rescanning unchanged rows.
    pub fn visit_quotient_masses166(
        &self,
        binding: &SemanticIndexBinding,
        registry: &SemanticRegistry,
        visitor: &mut dyn FnMut(&[kernel_semantics::CanonicalEqKey], usize),
    ) -> Result<(), PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .admit_layout(binding.layout)?;
        let factor = self
            .quotient_factors
            .get(binding)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        if !factor.compatible_with(self.semantic_context(), registry)? {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        factor.visit_joint_masses(&mut |key, mass| visitor(key, mass));
        Ok(())
    }

    /// Indexed physical-ID probe; IDs remain generation-checked by the root.
    pub fn probe_i64(
        &self,
        binding: I64IndexBinding,
        key: i64,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .admit_layout(binding.layout)?;
        let index = self
            .i64_indexes
            .get(&binding)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        Ok(index.direct_probe165(key))
    }

    /// Preserve the native I64 index representation using *only* touched
    /// physical IDs from the source-certified direct transition. Untouched
    /// indexes retain the same Arc and their canonical bucket/FIFO ordinals.
    fn advance_i64_indexes165(
        &self,
        changes: &std::collections::BTreeMap<
            SemanticId,
            crate::physical_delta::PhysicalRelationDelta,
        >,
    ) -> Result<
        PersistentOrdMap<I64IndexBinding, Arc<MaterializedI64IndexState>>,
        PhysicalExecutionError,
    > {
        let mut result = self.i64_indexes.clone();
        for (binding, old) in &self.i64_indexes {
            let Some(delta) = changes.get(&binding.relation) else {
                continue;
            };
            if delta.removed.is_empty() && delta.inserted.is_empty() {
                continue;
            }
            let mut next = old.as_ref().clone();
            next.apply_direct_delta165(delta)?;
            result.insert(*binding, Arc::new(next));
        }
        Ok(result)
    }

    /// Apply the same native factor delta algorithm to only touched physical
    /// IDs; all unmodified factor Arc roots are reused across direct epochs.
    fn advance_quotient_factors166(
        &self,
        changes: &std::collections::BTreeMap<
            SemanticId,
            crate::physical_delta::PhysicalRelationDelta,
        >,
        registry: &SemanticRegistry,
    ) -> Result<
        PersistentOrdMap<SemanticIndexBinding, Arc<MaterializedSemanticQuotientFactorState>>,
        PhysicalExecutionError,
    > {
        let mut result = self.quotient_factors.clone();
        for (binding, state) in &self.quotient_factors {
            let Some(delta) = changes.get(&binding.relation) else {
                continue;
            };
            if delta.removed.is_empty() && delta.inserted.is_empty() {
                continue;
            }
            state.validate_physical_delta(delta, self.semantic_context(), registry)?;
            let mut updated = state.as_ref().clone();
            updated.apply_physical_delta(delta, self.semantic_context(), registry)?;
            result.insert(binding.clone(), Arc::new(updated));
        }
        Ok(result)
    }

    /// Advance cardinality-only native statistics by precisely the certified
    /// physical delta, reusing Arc roots for all unchanged relations.
    fn advance_semantic_statistics167(
        &self,
        changes: &std::collections::BTreeMap<
            SemanticId,
            crate::physical_delta::PhysicalRelationDelta,
        >,
    ) -> Result<
        PersistentOrdMap<SemanticIndexBinding, Arc<MaterializedSemanticStatisticsState>>,
        PhysicalExecutionError,
    > {
        let mut result = self.semantic_statistics.clone();
        for (binding, state) in &self.semantic_statistics {
            let Some(delta) = changes.get(&binding.relation) else {
                continue;
            };
            if delta.removed.is_empty() && delta.inserted.is_empty() {
                continue;
            }
            state.validate_physical_delta(delta)?;
            let mut updated = state.as_ref().clone();
            updated.apply_physical_delta(delta)?;
            result.insert(binding.clone(), Arc::new(updated));
        }
        Ok(result)
    }

    /// Import one existing native QCN authority over the direct physical catalog.
    /// Build is source-certified by the caller against the old native state.
    pub(crate) fn with_quotient_support172(
        self: &Arc<Self>,
        binding: SemanticQuotientSupportBinding,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if self.quotient_supports172.contains_key(&binding) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for leaf in &binding.leaves {
            RootRelativeRelationRead313::from_current(self, leaf.relation)?
                .admit_layout(leaf.layout)?;
        }
        let support = build_semantic_quotient_support_state(
            binding.clone(),
            self.as_ref(),
            self.semantic_context(),
            registry,
        )?
        .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let mut supports = self.quotient_supports172.clone();
        supports.insert(binding, Arc::new(support));
        Ok(Arc::new(Self {
            epoch_admission329: self.epoch_admission329,
            revision: self.revision,
            context: Arc::clone(&self.context),
            relations: self.relations.clone(),
            i64_indexes: self.i64_indexes.clone(),
            quotient_factors: self.quotient_factors.clone(),
            semantic_statistics: self.semantic_statistics.clone(),
            advisor_managed: self.advisor_managed.clone(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_atoms170: self.observable_atoms170.clone(),
            row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
            quotient_supports172: supports,
        }))
    }

    pub(crate) fn quotient_support_state172(
        &self,
        binding: &SemanticQuotientSupportBinding,
    ) -> Option<&MaterializedSemanticQuotientSupportState> {
        self.quotient_supports172.get(binding).map(Arc::as_ref)
    }

    /// Preserve the same native QCN fixed-point maintenance under the one direct
    /// successor. Structural refresh applies only the changed physical leaves;
    /// non-applicable refreshes are rebuilt and independently checked.
    fn advance_quotient_supports172(
        &self,
        changes: &std::collections::BTreeMap<
            SemanticId,
            crate::physical_delta::PhysicalRelationDelta,
        >,
        successor: &DirectRelationSetRoot,
        registry: &SemanticRegistry,
    ) -> Result<
        PersistentOrdMap<
            SemanticQuotientSupportBinding,
            Arc<MaterializedSemanticQuotientSupportState>,
        >,
        PhysicalExecutionError,
    > {
        let mut results = self.quotient_supports172.clone();
        for (binding, old) in &self.quotient_supports172 {
            let leaf_updates = binding
                .leaves
                .iter()
                .enumerate()
                .filter_map(|(idx, leaf)| changes.get(&leaf.relation).map(|delta| (idx, delta)))
                .collect::<Vec<_>>();
            if leaf_updates.is_empty() {
                continue;
            }
            let mut next = old.as_ref().clone();
            let refreshed = prepare_semantic_quotient_component_refresh(
                old,
                &leaf_updates,
                successor,
                self.semantic_context(),
                registry,
            )?
            .is_some_and(|refresh| refresh(&mut next));
            if !refreshed {
                next = build_semantic_quotient_support_state(
                    binding.clone(),
                    successor,
                    self.semantic_context(),
                    registry,
                )?
                .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            }
            results.insert(binding.clone(), Arc::new(next));
        }
        Ok(results)
    }

    /// Capture the sole direct physical image for every relation in one epoch.
    pub(crate) fn checkpoint158(&self) -> DirectRelationSetCheckpoint158 {
        DirectRelationSetCheckpoint158 {
            revision: self.revision,
            epoch_admission329: self.epoch_admission329,
            source_witnesses647: self
                .relations
                .iter()
                .map(|(&relation, leaf)| (relation, leaf.occurrence().clone()))
                .collect(),
            context: Arc::clone(&self.context),
            relations: self
                .relations
                .iter()
                .map(|(id, root)| (*id, root.checkpoint121()))
                .collect(),
            i64_index_bindings: self.i64_indexes.keys().copied().collect(),
            quotient_factor_bindings: self.quotient_factors.keys().cloned().collect(),
            semantic_statistics_bindings: self.semantic_statistics.keys().cloned().collect(),
            advisor_managed: self.advisor_managed.iter().cloned().collect(),
            semantic_encoding169: self.semantic_encoding169.clone(),
            observable_bindings170: self.observable_atoms170.keys().cloned().collect(),
            row_occurrence_bindings171: self
                .row_occurrence_atoms171
                .values()
                .map(|state| state.binding171().clone())
                .collect(),
            quotient_support_bindings172: self.quotient_supports172.keys().cloned().collect(),
        }
    }

    pub(crate) fn restore_durable_physical187(
        &self,
        images: &[kernel_durability::DurablePhysicalRelationImage],
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if images.len() != self.relation_count() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        if images.is_empty() {
            return Ok(Self::empty_runtime_catalog182(
                self.revision(),
                self.semantic_context(),
            ));
        }
        let mut exact = self.checkpoint158();
        let mut relations = Vec::with_capacity(images.len());
        for image in images {
            let source = self.relation(image.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(image.relation),
            )?;
            if u64::try_from(source.occurrence().next_occurrence_slot()).ok()
                != Some(image.next_occurrence_slot)
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                    image.relation,
                ));
            }
            relations.push((
                image.relation,
                source
                    .restore_durable_physical187(&image.bytes, registry)?
                    .checkpoint121(),
            ));
        }
        exact.relations = relations;
        let expected = self
            .relations
            .iter()
            .map(|(&relation, root)| (relation, root.occurrence().clone()))
            .collect();
        Self::recover_checkpoint158(exact, &expected, self.semantic_context(), registry)
    }

    /// Reconstruct every physical root against an independently supplied B1
    /// source. A bad final relation rejects the whole image, without exposing
    /// any restored prefix or allocating a parallel `PhysicalStore`.
    pub(crate) fn recover_checkpoint158(
        image: DirectRelationSetCheckpoint158,
        expected: &PersistentOrdMap<SemanticId, RelationBaseWitness>,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if image.context.as_ref() != context
            || image.relations.is_empty()
            || image.relations.len() != expected.len()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut recovered = Vec::with_capacity(image.relations.len());
        for (id, relation_image) in image.relations {
            let witness = expected
                .get(&id)
                .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(id))?;
            let source_provenance = image
                .source_witnesses647
                .get(&id)
                .is_some_and(|issued| issued.certifies_source_authority647(witness));
            let epoch_valid = match image.epoch_admission329 {
                RootEpochAdmission329::ExactLeafEpoch => witness.revision() == image.revision,
                RootEpochAdmission329::SparseCertified { inherited_before } => {
                    inherited_before < image.revision && witness.revision() <= image.revision
                }
            };
            if !source_provenance
                || !epoch_valid
                || witness.relation() != id
                || witness.semantic_context() != context
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
            }
            let root = DirectRelationRoot::recover_checkpoint121(
                relation_image,
                witness,
                context,
                registry,
            )?;
            if root.relation() != id || root.revision() != witness.revision() {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
            }
            recovered.push(root);
        }
        let mut relations = PersistentOrdMap::default();
        for root in recovered {
            if relations.insert(root.relation(), root).is_some() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        let mut result = Arc::new(Self {
            revision: image.revision,
            epoch_admission329: image.epoch_admission329,
            context: Arc::new(context.clone()),
            relations,
            i64_indexes: PersistentOrdMap::default(),
            quotient_factors: PersistentOrdMap::default(),
            semantic_statistics: PersistentOrdMap::default(),
            advisor_managed: PersistentOrdSet::default(),
            semantic_encoding169: None,
            observable_atoms170: PersistentOrdMap::default(),
            row_occurrence_atoms171: PersistentOrdMap::default(),
            quotient_supports172: PersistentOrdMap::default(),
        });
        for binding in image.i64_index_bindings {
            result = result.with_i64_index(binding, registry)?;
        }
        for binding in image.quotient_factor_bindings {
            result = result.with_quotient_factor(binding, registry)?;
        }
        for binding in image.semantic_statistics_bindings {
            result = result.with_semantic_statistics167(binding, registry)?;
        }
        if let Some(authority) = &image.semantic_encoding169 {
            authority.certify_direct(&result, context, registry)?;
        }
        result =
            result.with_semantic_encoding169(image.semantic_encoding169.as_deref().cloned())?;
        for binding in image.observable_bindings170 {
            result = result.with_observable170(binding, registry)?;
        }
        for binding in image.row_occurrence_bindings171 {
            result = result.with_row_occurrence171(binding, registry)?;
        }
        for binding in image.quotient_support_bindings172 {
            result = result.with_quotient_support172(binding, registry)?;
        }
        result = result.with_advisor_provenance168(image.advisor_managed.into_iter().collect())?;
        if result.revision != image.revision || result.relations.len() != expected.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(result)
    }

    /// One source-bound physical+derived-authority successor producer for both
    /// certified and locally computed B1 transitions. No separate allocator,
    /// SAMF, quotient or QCN maintenance branch is allowed here.
    fn prepare_with_relation_candidates173(
        self: &Arc<Self>,
        target: RevisionId,
        registry: &SemanticRegistry,
        affected_relations: impl IntoIterator<Item = SemanticId>,
        mut prepare_relation: impl FnMut(
            SemanticId,
            RootPinnedRelationEpoch<'_>,
        )
            -> Result<DirectRelationCandidate, PhysicalExecutionError>,
    ) -> Result<DirectRelationSetCandidate, PhysicalExecutionError> {
        let dependent_relations = self
            .i64_indexes
            .keys()
            .map(|binding| binding.relation)
            .chain(self.quotient_factors.keys().map(|binding| binding.relation))
            .chain(
                self.semantic_statistics
                    .keys()
                    .map(|binding| binding.relation),
            )
            .chain(
                self.observable_atoms170
                    .keys()
                    .map(|binding| binding.relation),
            )
            .chain(self.row_occurrence_atoms171.keys().map(|key| key.0))
            .chain(
                self.quotient_supports172
                    .keys()
                    .flat_map(|binding| binding.leaves.iter().map(|leaf| leaf.relation)),
            )
            .collect::<std::collections::BTreeSet<_>>();
        let mut index_deltas = std::collections::BTreeMap::new();
        let mut changed_relations = std::collections::BTreeMap::new();
        let mut last_relation = None;
        for id in affected_relations {
            if last_relation.is_some_and(|previous| previous >= id) {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            last_relation = Some(id);
            let admitted = self.pin_relation_epoch307(id)?;
            let prepared = prepare_relation(id, admitted)?;
            let has_physical_change = !prepared.removed_handles.is_empty()
                || !prepared.inserted_handles.is_empty()
                || !prepared.updated_handles.is_empty();
            if has_physical_change
                && (dependent_relations.contains(&id)
                    || self
                        .semantic_encoding169
                        .as_ref()
                        .is_some_and(|authority| authority.has_relation(id)))
            {
                let physical_delta = prepared.physical_delta165()?;
                if !physical_delta.removed.is_empty() || !physical_delta.inserted.is_empty() {
                    index_deltas.insert(id, physical_delta);
                }
            }
            if !prepared.removed_handles.is_empty()
                || !prepared.inserted_handles.is_empty()
                || !prepared.updated_handles.is_empty()
            {
                changed_relations.insert(id, prepared);
            }
        }
        let changed = changed_relations
            .iter()
            .map(|(&id, candidate)| (id, candidate))
            .collect::<Vec<_>>();
        let sparse = self.stage_sparse_epoch312(target, &changed)?;
        let successors = sparse.relations.clone();
        let unchanged_epoch_proof323 = UnchangedEpochProof323 {
            source_epoch: self.revision,
            target_epoch: target,
            total_relations: self.relation_count(),
            unchanged_relations: self.relation_count() - changed_relations.len(),
        };
        if index_deltas.is_empty() {
            return Ok(DirectRelationSetCandidate {
                source: Arc::clone(self),
                changed_relations,
                unchanged_epoch_proof323,
                successor: Arc::new(Self {
                    epoch_admission329: RootEpochAdmission329::SparseCertified {
                        inherited_before: self.revision,
                    },
                    revision: target,
                    context: Arc::clone(&self.context),
                    i64_indexes: self.i64_indexes.clone(),
                    quotient_factors: self.quotient_factors.clone(),
                    semantic_statistics: self.semantic_statistics.clone(),
                    advisor_managed: self.advisor_managed.clone(),
                    semantic_encoding169: self.semantic_encoding169.clone(),
                    observable_atoms170: self.observable_atoms170.clone(),
                    row_occurrence_atoms171: self.row_occurrence_atoms171.clone(),
                    quotient_supports172: self.quotient_supports172.clone(),
                    relations: successors,
                }),
            });
        }
        let semantic_encoding169 = self
            .semantic_encoding169
            .as_ref()
            .map(|state| {
                state
                    .advance(&index_deltas, self.semantic_context(), registry)
                    .map(Arc::new)
            })
            .transpose()?;
        let observable_atoms170 =
            self.advance_observable170(&index_deltas, semantic_encoding169.as_deref(), registry)?;
        let row_occurrence_atoms171 = self.advance_row_occurrence171(
            &index_deltas,
            semantic_encoding169.as_deref(),
            registry,
        )?;
        let mut candidate = DirectRelationSetCandidate {
            source: Arc::clone(self),
            changed_relations,
            unchanged_epoch_proof323,
            successor: Arc::new(Self {
                epoch_admission329: RootEpochAdmission329::SparseCertified {
                    inherited_before: self.revision,
                },
                revision: target,
                context: Arc::clone(&self.context),
                i64_indexes: self.advance_i64_indexes165(&index_deltas)?,
                quotient_factors: self.advance_quotient_factors166(&index_deltas, registry)?,
                semantic_statistics: self.advance_semantic_statistics167(&index_deltas)?,
                advisor_managed: self.advisor_managed.clone(),
                semantic_encoding169,
                observable_atoms170,
                row_occurrence_atoms171,
                quotient_supports172: self.quotient_supports172.clone(),
                relations: successors,
            }),
        };
        let refreshed = self.advance_quotient_supports172(
            &index_deltas,
            candidate.successor.as_ref(),
            registry,
        )?;
        Arc::get_mut(&mut candidate.successor)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
            .quotient_supports172 = refreshed;
        Ok(candidate)
    }

    /// Reuse B1 receipts already certified upstream, so direct physical
    /// preparation does not perform a second canonical occurrence advance.
    /// Every receipt is rechecked against this precise source revision.
    pub fn prepare_from_receipts(
        self: &Arc<Self>,
        target: RevisionId,
        changes: &[(SemanticId, &RelationDelta, &RelationBaseDeltaAdvance)],
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationSetCandidate, PhysicalExecutionError> {
        self.prepare_source_issued_edits647(
            target,
            &changes
                .iter()
                .map(|(relation, delta, receipt)| {
                    (
                        *relation,
                        SourceIssuedRelationEdits647::CertifiedDelta { delta, receipt },
                    )
                })
                .collect::<Vec<_>>(),
            registry,
        )
    }

    /// The finite edit language of the source-pinned P09 root producer.
    /// The two variants describe how the *same* B1/Physical issuer forms a
    /// candidate, not alternative storage paths or a fallback hierarchy.
    /// Each relation is prepared exactly once against the immutable source.
    pub fn prepare_source_issued_edits647(
        self: &Arc<Self>,
        target: RevisionId,
        changes: &[(SemanticId, SourceIssuedRelationEdits647<'_>)],
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationSetCandidate, PhysicalExecutionError> {
        if target <= self.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut by_relation = std::collections::BTreeMap::new();
        for (relation, edit) in changes {
            if !self.relations.contains_key(relation)
                || by_relation.insert(*relation, *edit).is_some()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            match edit {
                SourceIssuedRelationEdits647::CertifiedDelta { .. } => {}
                SourceIssuedRelationEdits647::ExactDelta { delta, removed } => {
                    if removed.len() != delta.removed.len() {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    }
                }
                SourceIssuedRelationEdits647::SameHandleUpdates { updates } => {
                    if updates.is_empty() {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    }
                }
                SourceIssuedRelationEdits647::MixedExact {
                    removed,
                    updated,
                    created,
                } => {
                    if removed.is_empty() && updated.is_empty() && created.is_empty() {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    }
                }
            }
        }
        let affected = by_relation.keys().copied().collect::<Vec<_>>();
        self.prepare_with_relation_candidates173(target, registry, affected, |id, pinned| {
            match by_relation
                .get(&id)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?
            {
                SourceIssuedRelationEdits647::CertifiedDelta { delta, receipt } => {
                    pinned.certify_receipt(target, delta, receipt)?;
                    pinned.prepare_from_receipt(target, delta, receipt)
                }
                SourceIssuedRelationEdits647::ExactDelta { delta, removed } => {
                    let receipt = pinned
                        .admitted_b1_source330()?
                        .advance_exact_source_handles641(target, delta, removed, registry)?;
                    pinned.prepare_from_receipt(target, delta, &receipt)
                }
                SourceIssuedRelationEdits647::SameHandleUpdates { updates } => Ok(pinned
                    .source()
                    .prepare_same_handle_updates644(target, updates, registry)?
                    .into_root_relation_candidate646()),
                SourceIssuedRelationEdits647::MixedExact {
                    removed,
                    updated,
                    created,
                } => {
                    let issued = pinned.admitted_b1_source330()?;
                    pinned.source().prepare_exact_mixed652(
                        target, removed, updated, created, &issued, registry,
                    )
                }
            }
        })
    }

    /// Existing exact-removal API, now issued by the common finite-edit P09.
    pub fn prepare_exact_source_handles641(
        self: &Arc<Self>,
        target: RevisionId,
        changes: &[(SemanticId, &RelationDelta, &[StableRowHandle])],
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationSetCandidate, PhysicalExecutionError> {
        self.prepare_source_issued_edits647(
            target,
            &changes
                .iter()
                .map(|(relation, delta, removed)| {
                    (
                        *relation,
                        SourceIssuedRelationEdits647::ExactDelta { delta, removed },
                    )
                })
                .collect::<Vec<_>>(),
            registry,
        )
    }

    /// Existing same-handle API, now issued by the common finite-edit P09.
    pub fn prepare_source_issued_updates646(
        self: &Arc<Self>,
        target: RevisionId,
        updates: &[(SemanticId, Vec<(StableRowHandle, Row, Row)>)],
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationSetCandidate, PhysicalExecutionError> {
        self.prepare_source_issued_edits647(
            target,
            &updates
                .iter()
                .map(|(relation, edits)| {
                    (
                        *relation,
                        SourceIssuedRelationEdits647::SameHandleUpdates { updates: edits },
                    )
                })
                .collect::<Vec<_>>(),
            registry,
        )
    }

    /// Prepare the *entire* physical catalog from one immutable source.
    /// No partial publication occurs even if the last relation's B1 receipt
    /// or physical slot admission fails. An empty mutation slice is allowed
    /// for a data-free revision advance; duplicate/unknown IDs fail closed.
    pub fn prepare(
        self: &Arc<Self>,
        target: RevisionId,
        deltas: &[(SemanticId, RelationDelta)],
        registry: &SemanticRegistry,
    ) -> Result<DirectRelationSetCandidate, PhysicalExecutionError> {
        if target <= self.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut mutation_by_relation = std::collections::BTreeMap::new();
        for (relation, delta) in deltas {
            if !self.relations.contains_key(relation)
                || mutation_by_relation.insert(*relation, delta).is_some()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        let affected = mutation_by_relation.keys().copied().collect::<Vec<_>>();
        self.prepare_with_relation_candidates173(target, registry, affected, |id, pinned| {
            if let Some(&delta) = mutation_by_relation.get(&id) {
                if delta.result_type != *pinned.occurrence().result_type() {
                    return Err(PhysicalExecutionError::Query(
                        kernel_query::RelQueryError::TypeMismatch,
                    ));
                }
                if delta.removed.is_empty() && delta.inserted.is_empty() {
                    pinned.prepare_unchanged_revision(target)
                } else {
                    pinned.prepare(target, delta, registry)
                }
            } else {
                pinned.prepare_unchanged_revision(target)
            }
        })
    }
}

/// A source-certified, sparse relation-catalog successor before committing the
/// shared Γ/physical/causal root. This is a *prepared view*, never an
/// independently publishable physical root: no WAL or historical authority is
/// created here. Unchanged relation leaves retain their original Arc identity.
///
/// Consumers must use `admit_relation`, which pins the semantic epoch to this
/// candidate instead of interpreting a leaf-local birth stamp as the current
/// revision. The existing fully stamped publisher is not replaced until its
/// durability and all readers consume this admission contract.
#[derive(Debug)]
pub(crate) struct SparseRelationCatalogEpoch312 {
    source: Arc<DirectRelationSetRoot>,
    target: RevisionId,
    relations: PersistentOrdMap<SemanticId, Arc<DirectRelationRoot>>,
}

/// Ephemeral B1 receipt issued by one exact prepared sparse root. The borrowed
/// issuer identity prevents a receipt from one independently staged branch
/// being accepted by another, even when their epochs and inherited leaves
/// happen to match. The receipt remains the only owned Γ transition payload.
pub(crate) struct RootIssuedRelationReceipt328<'a> {
    issuer: &'a SparseRelationCatalogEpoch312,
    relation: SemanticId,
    target: RevisionId,
    advance: RelationBaseDeltaAdvance,
}

impl RootIssuedRelationReceipt328<'_> {
    pub(crate) fn removed_handles(&self) -> &[StableRowHandle] {
        self.advance.removed_handles()
    }
}

/// A single borrowed read contract for both the current committed catalog and
/// a staged sparse successor. The epoch belongs to the catalog, not the leaf;
/// unchanged leaves may retain their older creation stamp.
///
/// Construction is private and requires admission by one exact pinned root.
pub(crate) struct RootRelativeRelationRead313<'a> {
    revision: RevisionId,
    relation: SemanticId,
    leaf: &'a Arc<DirectRelationRoot>,
}

impl<'a> RootRelativeRelationRead313<'a> {
    fn from_current(
        root: &'a DirectRelationSetRoot,
        relation: SemanticId,
    ) -> Result<Self, PhysicalExecutionError> {
        let source = root.pin_relation_epoch307(relation)?;
        Ok(Self {
            revision: root.revision,
            relation,
            leaf: source.source(),
        })
    }

    pub(crate) fn revision(&self) -> RevisionId {
        self.revision
    }

    fn admit_layout(&self, layout: LayoutBinding) -> Result<(), PhysicalExecutionError> {
        self.leaf.cont122_admit_read(self.relation, layout)
    }

    pub(crate) fn admit_binding(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<(), PhysicalExecutionError> {
        if self.relation != relation {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        self.admit_layout(layout)
    }

    fn admit_quotient(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<&DirectRelationRoot, PhysicalExecutionError> {
        if relation != self.relation {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        self.leaf.cont122_admit_read(relation, layout)?;
        Ok(self.leaf.as_ref())
    }

    pub(crate) fn pin_native_order1117(&self) -> kernel_model::PinnedRelationOrder1117 {
        self.leaf.occurrence().pin_native_order1117()
    }

    pub(crate) fn occurrence_handles_in_logical_order(&self) -> Vec<StableRowHandle> {
        self.leaf.occurrence().occurrence_handles_in_logical_order()
    }

    pub(crate) fn physical_id(&self, handle: StableRowHandle) -> Option<PhysicalRowId> {
        self.leaf.physical_id(handle)
    }

    /// Stable logical handle lookup under the issuer-pinned relation catalog.
    pub(crate) fn source_row_for_handle356(&self, handle: StableRowHandle) -> Option<Row> {
        self.leaf.row(handle)
    }

    pub(crate) fn ordered(&self) -> Result<Vec<(PhysicalRowId, Row)>, PhysicalExecutionError> {
        self.leaf.ordered()
    }

    /// Read the physical page image through the root-issued relation admission.
    /// The bytes encode slots/generations; Γ and the root epoch are certified
    /// separately and must not be inferred from this physical image.
    pub(crate) fn checkpoint_physical_bytes324(
        &self,
    ) -> Result<kernel_durability::PhysicalImageBytes1032, PhysicalExecutionError> {
        self.leaf.physical.encode_checkpoint_frames1032()
    }

    pub(crate) fn rows(
        &self,
        layout: LayoutBinding,
    ) -> Result<Vec<(PhysicalRowId, Row)>, PhysicalExecutionError> {
        self.leaf.cont122_admit_read(self.relation, layout)?;
        self.leaf.ordered()
    }

    // Legacy physical readers still accept a bare DirectRelationRoot. Do not
    // hand a rebased but unchanged leaf to such a reader: it would observe the
    // creation epoch instead of the admitted catalog epoch. Only the fully
    // stamped current root may cross this old boundary.
    fn current_stamped_leaf(
        &self,
        layout: LayoutBinding,
    ) -> Result<&'a DirectRelationRoot, PhysicalExecutionError> {
        self.leaf.cont122_admit_read(self.relation, layout)?;
        if self.leaf.revision() != self.revision {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                self.relation,
            ));
        }
        Ok(self.leaf.as_ref())
    }

    pub(crate) fn result_type(&self) -> &RelType {
        self.leaf.occurrence().result_type()
    }

    pub(crate) fn semantic_context(&self) -> &SemanticContext {
        self.leaf.occurrence().semantic_context()
    }

    pub(crate) fn logical_row_count(&self) -> usize {
        self.leaf.logical_row_count()
    }

    pub(crate) fn visit_logical_rows(
        &self,
        visitor: &mut dyn FnMut(&[kernel_model::Value]) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        self.leaf.visit_logical_rows(visitor)
    }

    pub(crate) fn visit_rule_ranks1058(
        &self,
        ranks: &mut dyn Iterator<Item = usize>,
        visitor: &mut dyn FnMut(
            usize,
            &[kernel_model::Value],
        ) -> Result<(), kernel_validation::RuleEvaluationError>,
    ) -> Result<(), kernel_validation::RuleEvaluationError> {
        use kernel_validation::RuleEvaluationError;
        let _phase = crate::allocation_phase1037::Phase::start("live1058_rank_validation");
        let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut previous = None;
        for rank in ranks {
            if previous.is_some_and(|p| p >= rank) {
                return Err(RuleEvaluationError::TypeMismatch);
            }
            let handle = self
                .leaf
                .occurrence()
                .occurrence_handle_at_position(rank)
                .ok_or(RuleEvaluationError::MissingValue)?;
            let id = self
                .leaf
                .physical_id(handle)
                .ok_or(RuleEvaluationError::Semantic)?;
            let mut error = None;
            let read = self
                .leaf
                .physical
                .visit_row_at1053(id, &mut scratch, |row| {
                    visitor(rank, row).map_err(|err| {
                        error = Some(err);
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(self.relation)
                    })
                });
            if let Some(err) = error {
                return Err(err);
            }
            read.map_err(|_| RuleEvaluationError::Semantic)?;
            previous = Some(rank);
        }
        Ok(())
    }

    pub(crate) fn filter_equal_rows(
        &self,
        column: usize,
        value: &kernel_model::Value,
        equivalence: SemanticId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Vec<Row>, kernel_query::RelQueryError> {
        if context != self.semantic_context() {
            return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
        }
        self.leaf
            .filter_equal_rows(column, value, equivalence, context, registry)
    }

    pub(crate) fn shares_leaf_with(&self, other: &Arc<DirectRelationRoot>) -> bool {
        Arc::ptr_eq(self.leaf, other)
    }
}

impl crate::OrderedPhysicalIdSource for RootRelativeRelationRead313<'_> {
    fn ordered_physical_ids(
        &self,
    ) -> Box<dyn Iterator<Item = Result<PhysicalRowId, PhysicalExecutionError>> + '_> {
        crate::OrderedPhysicalIdSource::ordered_physical_ids(self.leaf.as_ref())
    }
}

impl crate::semantic_quotient_store::SemanticQuotientStoreView for RootRelativeRelationRead313<'_> {
    fn semantic_quotient_logical_row_handles(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        self.admit_quotient(relation, layout)?
            .semantic_quotient_logical_row_handles(relation, layout)
    }

    fn semantic_quotient_row(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        row_id: PhysicalRowId,
    ) -> Result<Row, PhysicalExecutionError> {
        self.admit_quotient(relation, layout)?
            .semantic_quotient_row(relation, layout, row_id)
    }

    fn semantic_quotient_value(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        row_id: PhysicalRowId,
        column: usize,
    ) -> Result<crate::Value, PhysicalExecutionError> {
        self.admit_quotient(relation, layout)?
            .semantic_quotient_value(relation, layout, row_id, column)
    }

    fn visit_semantic_quotient_columns(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        columns: &[usize],
        visitor: &mut dyn FnMut(
            PhysicalRowId,
            &[crate::Value],
        ) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        self.admit_quotient(relation, layout)?
            .visit_semantic_quotient_columns(relation, layout, columns, visitor)
    }

    fn semantic_quotient_single_key(
        &self,
        binding: &crate::SemanticIndexBinding,
        row_id: PhysicalRowId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
        self.admit_quotient(binding.relation, binding.layout)?
            .semantic_quotient_single_key(binding, row_id, context, registry)
    }

    fn has_semantic_quotient_capability(
        &self,
        binding: &crate::SemanticIndexBinding,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        self.admit_quotient(binding.relation, binding.layout)?
            .has_semantic_quotient_capability(binding, context, registry)
    }
}

/// A single P16 image encoder for a published stamped root or its certified
/// sparse successor. Source admission supplies the effective root epoch; the
/// immutable leaf's creation epoch is never silently rewritten.
fn root_relative_physical_images324<'a>(
    epoch: RevisionId,
    context: &SemanticContext,
    relation_count: usize,
    mut admit: impl FnMut(SemanticId) -> Result<RootRelativeRelationRead313<'a>, PhysicalExecutionError>,
) -> Result<Vec<kernel_durability::DurablePhysicalRelationImage>, PhysicalExecutionError> {
    if relation_count != context.schema.relations().count() {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    let mut images = Vec::with_capacity(relation_count);
    for definition in context.schema.relations() {
        let view = admit(definition.id)?;
        if view.revision() != epoch || view.semantic_context() != context {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        images.push(kernel_durability::DurablePhysicalRelationImage {
            relation: definition.id,
            next_occurrence_slot: u64::try_from(view.leaf.occurrence().next_occurrence_slot())
                .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?,
            bytes: view.checkpoint_physical_bytes324()?,
        });
    }
    images.sort_by_key(|image| image.relation);
    Ok(images)
}

impl SparseRelationCatalogEpoch312 {
    /// Issue a B1 source capability relative to the sparse catalog's root
    /// epoch. The inherited leaf must be the exact Arc from the pinned source
    /// root; a same-value independently reconstructed leaf is not admitted.
    /// A changed leaf must instead be the certified target of P09 Apply.
    /// No second witness, payload store or leaf revision rebasing is created.
    fn pin_relation_epoch328(
        &self,
        id: SemanticId,
    ) -> Result<RootPinnedRelationEpoch<'_>, PhysicalExecutionError> {
        let admitted = self.admit_relation(id)?;
        Ok(RootPinnedRelationEpoch {
            revision: self.target,
            context: self.source.semantic_context(),
            relation: id,
            leaf: admitted.leaf,
        })
    }

    /// Derive an exact B1 receipt for the *next* successor from a prepared
    /// sparse root, including an unchanged leaf with an older birth stamp.
    /// Source admission belongs to the enclosing catalog, while the immutable
    /// occurrence authority is still the same source-certified leaf.
    pub(crate) fn derive_root_issued_receipt328<'a>(
        &'a self,
        relation: SemanticId,
        next_revision: RevisionId,
        delta: &RelationDelta,
        registry: &SemanticRegistry,
    ) -> Result<RootIssuedRelationReceipt328<'a>, PhysicalExecutionError> {
        let advance = self.pin_relation_epoch328(relation)?.derive_receipt320(
            next_revision,
            delta,
            registry,
        )?;
        Ok(RootIssuedRelationReceipt328 {
            issuer: self,
            relation,
            target: next_revision,
            advance,
        })
    }

    /// Consume the same root-issued B1 receipt in physical Apply. This keeps
    /// source admission and generational-slot mutation on one inherited leaf,
    /// rather than manufacturing a target-stamped compatibility source.
    pub(crate) fn prepare_from_root_receipt328(
        &self,
        relation: SemanticId,
        next_revision: RevisionId,
        delta: &RelationDelta,
        receipt: &RootIssuedRelationReceipt328<'_>,
    ) -> Result<DirectRelationCandidate, PhysicalExecutionError> {
        if !std::ptr::eq(self, receipt.issuer)
            || receipt.relation != relation
            || receipt.target != next_revision
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        self.pin_relation_epoch328(relation)?.prepare_from_receipt(
            next_revision,
            delta,
            &receipt.advance,
        )
    }

    /// Produce P16-compatible physical images without materializing any
    /// target-stamped copy of an unchanged Γ leaf. Only a prepared root may
    /// issue the admission for inherited source leaves.
    pub(crate) fn durable_physical_images324(
        &self,
    ) -> Result<Vec<kernel_durability::DurablePhysicalRelationImage>, PhysicalExecutionError> {
        root_relative_physical_images324(
            self.target,
            self.source.semantic_context(),
            self.relation_count(),
            |id| self.admit_relation(id),
        )
    }

    /// The current P16/P17 codec still expects every leaf to carry the target
    /// revision. Derive that compatibility image only after the one sparse
    /// source-bound producer has finished; never create a second B1 transition.
    /// The returned directory is a short-lived publication projection, not
    /// another authority retained alongside the prepared sparse catalog.
    fn materialize_stamped_publisher319(
        &self,
    ) -> Result<
        (
            PersistentOrdMap<SemanticId, Arc<DirectRelationRoot>>,
            UnchangedEpochProof323,
        ),
        PhysicalExecutionError,
    > {
        let mut stamped = self.relations.clone();
        let mut edits = Vec::new();
        for (&relation, source_leaf) in &self.source.relations {
            let admitted = self.admit_relation(relation)?;
            if admitted.shares_leaf_with(source_leaf) {
                let pinned = self.source.pin_relation_epoch307(relation)?;
                let lifted = pinned.prepare_unchanged_revision(self.target)?;
                if !lifted.successor().certifies_unchanged_epoch_lift_from(
                    source_leaf,
                    self.target,
                    self.source.semantic_context(),
                ) {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        relation,
                    ));
                }
                edits.push((relation, Some(Arc::clone(lifted.successor()))));
            }
        }
        let untouched = edits.len();
        if !stamped.patch_sorted_unique_owned(&edits)
            || stamped.len() != self.source.relation_count()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok((
            stamped,
            UnchangedEpochProof323 {
                source_epoch: self.source.revision,
                target_epoch: self.target,
                total_relations: self.source.relation_count(),
                unchanged_relations: untouched,
            },
        ))
    }

    /// Check the entire Γ/physical successor against the independent
    /// mathematical Revision without stamping every unchanged relation leaf.
    /// This is not durable admission: WAL root publication remains separate.
    pub(crate) fn certify_revision318(
        &self,
        revision: &kernel_revision::Revision,
        registry: &SemanticRegistry,
    ) -> Result<(), PhysicalExecutionError> {
        certify_root_relative_revision318(
            self.target,
            self.source.semantic_context(),
            self.relation_count(),
            revision,
            registry,
            |id| self.admit_relation(id),
        )
    }

    pub(crate) fn revision(&self) -> RevisionId {
        self.target
    }

    pub(crate) fn relation_count(&self) -> usize {
        self.relations.len()
    }

    pub(crate) fn admit_relation(
        &self,
        id: SemanticId,
    ) -> Result<RootRelativeRelationRead313<'_>, PhysicalExecutionError> {
        // Only an admitted source catalog can mint this view. A changed leaf
        // carries a target receipt; an unchanged leaf is *literally* the pinned
        // source Arc and has the identical Γ-content, slots, and generations.
        let source = self.source.pin_relation_epoch307(id)?.source();
        let leaf = self
            .relations
            .get(&id)
            .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(id))?;
        if leaf.relation != id
            || leaf.occurrence.relation() != id
            || leaf.occurrence.semantic_context() != self.source.semantic_context()
            || (!Arc::ptr_eq(leaf, source) && leaf.revision() != self.target)
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
        }
        Ok(RootRelativeRelationRead313 {
            revision: self.target,
            relation: id,
            leaf,
        })
    }
}

impl DirectRelationSetRoot {
    /// Stage a sparse, immutable successor from *already prepared* exact B1/P09
    /// candidates. No leaf rebasing and no full catalog scan: the unchanged AVL
    /// branches are shared by the existing persistent-map patch operation.
    /// This cannot be passed to `DirectRelationSetCell::publish` until the
    /// remaining readers, WAL and history use root-relative admission.
    pub(crate) fn stage_sparse_epoch312(
        self: &Arc<Self>,
        target: RevisionId,
        changed: &[(SemanticId, &DirectRelationCandidate)],
    ) -> Result<SparseRelationCatalogEpoch312, PhysicalExecutionError> {
        if target <= self.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut edits = Vec::with_capacity(changed.len());
        for &(id, candidate) in changed {
            let source = self.pin_relation_epoch307(id)?.source();
            if !Arc::ptr_eq(source, &candidate.source)
                || candidate.successor.relation != id
                || candidate.successor.revision() != target
                || candidate.successor.occurrence.semantic_context() != self.semantic_context()
                || candidate.successor.occurrence.schema_binding()
                    != source.occurrence.schema_binding()
                || (candidate.removed_handles.is_empty()
                    && candidate.inserted_handles.is_empty()
                    && candidate.updated_handles.is_empty())
            {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
            edits.push((id, Some(Arc::clone(&candidate.successor))));
        }
        let mut relations = self.relations.clone();
        if !relations.patch_sorted_unique_owned(&edits) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(SparseRelationCatalogEpoch312 {
            source: Arc::clone(self),
            target,
            relations,
        })
    }
}

/// Semantic certification shared by a fully stamped published root and a
/// source-certified sparse candidate. No Γ, Bag order, row payload, physical
/// generation or model-rule assertion is replaced by a hash/epoch comparison.
fn certify_root_relative_revision318<'a>(
    root_epoch: RevisionId,
    context: &SemanticContext,
    relation_count: usize,
    revision: &kernel_revision::Revision,
    registry: &SemanticRegistry,
    mut admit: impl FnMut(SemanticId) -> Result<RootRelativeRelationRead313<'a>, PhysicalExecutionError>,
) -> Result<(), PhysicalExecutionError> {
    let started = std::env::var_os("CFMD_RND84_STAGE").map(|_| std::time::Instant::now());
    if root_epoch != revision.id()
        || context != revision.semantic_context()
        || relation_count != revision.semantic_context().schema.relations().count()
    {
        return Err(PhysicalExecutionError::InvalidRevisionTransition);
    }
    for definition in revision.semantic_context().schema.relations() {
        let id = definition.id;
        let admitted = admit(id)?;
        let root = admitted.leaf.as_ref();
        if root.occurrence.schema_binding() != revision.schema_binding()
            || admitted.revision() != revision.id()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let shared = revision.state().model.relations.get_shared(&id);
        let expected_type =
            kernel_query::RelExpr::Scan(id).typecheck(revision.semantic_context(), registry)?;
        if !root.occurrence().certify_borrowed_live_rows(
            shared.into_iter().flat_map(|rows| rows.iter()),
            &expected_type,
            revision.semantic_context(),
            registry,
        )? {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
        }
        let mut carrier_handles = root.occurrence().iter_occurrence_handles_in_logical_order();
        if let Some(carriers) = shared.filter(|rows| rows.is_carrier_owned()) {
            for (rank, handle) in carrier_handles.by_ref().enumerate() {
                if carriers.carrier_at(rank).map(|c| c.occurrence()) != Some(handle) {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
                }
            }
        }
        // CONT175: certify the exact physical FIFO instead of allocating
        // and cloning an entire native row array. This is an independent
        // check against the actual physical order, not against a caller-
        // supplied sequence of physical IDs (which could hide swaps of
        // identical Bag occurrences).
        let mut physical_rank = 0usize;
        let mut logical_rows = shared.into_iter().flat_map(|rows| rows.iter());
        let mut logical_handles = root.occurrence().iter_occurrence_handles_in_logical_order();
        root.physical
            .visit_physical_fifo_borrowed(|physical_id, physical_row| {
                let handle = logical_handles
                    .next()
                    .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(id))?;
                let expected_row = logical_rows
                    .next()
                    .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(id))?;
                if root.physical_id(handle) != Some(physical_id)
                    || physical_row.columns() != expected_row.len()
                {
                    return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
                }
                for (column, value) in expected_row.iter().enumerate() {
                    if !physical_row.cell(column)?.matches_value(value) {
                        return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
                    }
                }
                physical_rank += 1;
                Ok(())
            })?;
        if logical_rows.next().is_some()
            || logical_handles.next().is_some()
            || physical_rank != root.occurrence().occurrence_count()
        {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id));
        }
    }
    if let Some(started) = started {
        eprintln!(
            "RND84_CERTIFY|elapsed_ms={:.3}|relations={}",
            started.elapsed().as_secs_f64() * 1000.0,
            relation_count,
        );
    }
    Ok(())
}

/// One CAS publication boundary for all direct relations (not one per table).
/// Reader snapshots own a coherent immutable catalog and survive later writes.
#[derive(Debug)]
pub struct DirectRelationSetCell {
    current: RwLock<Arc<DirectRelationSetRoot>>,
}

impl DirectRelationSetCell {
    #[must_use]
    pub fn new(root: Arc<DirectRelationSetRoot>) -> Self {
        Self {
            current: RwLock::new(root),
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> Arc<DirectRelationSetRoot> {
        Arc::clone(
            &self
                .current
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// Exact Arc-source CAS rejects stale competing changes and never exposes
    /// a partially installed relation set.
    pub fn publish(
        &self,
        candidate: DirectRelationSetCandidate,
    ) -> Result<Arc<DirectRelationSetRoot>, PhysicalExecutionError> {
        let mut current = self
            .current
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        if !Arc::ptr_eq(&current, &candidate.source) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        *current = Arc::clone(&candidate.successor);
        Ok(candidate.successor)
    }
}

/// One immutable publication root for two physical relations and their one
/// capability-compiled Γ/AntiJoin state. Γ stores handles and counts only;
/// rows and physical generations belong exclusively to DirectRelationRoot.
#[derive(Debug)]
pub struct DirectGammaPairRoot {
    revision: RevisionId,
    relations: [Arc<DirectRelationRoot>; 2],
    frame: Arc<kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame>,
}

impl DirectGammaPairRoot {
    pub fn register(
        left: Arc<DirectRelationRoot>,
        right: Arc<DirectRelationRoot>,
        anti: &kernel_query::RelExpr,
        gamma: &kernel_query::RelExpr,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, PhysicalExecutionError> {
        if left.revision() != right.revision() || left.relation() == right.relation() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let frame = kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame::compile_pair(
            left.revision(),
            anti,
            gamma,
            context,
            registry,
        )?
        .ok_or(PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
        if frame.relations() != [left.relation(), right.relation()] {
            return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch);
        }
        let [left_col, right_col] = match anti {
            kernel_query::RelExpr::AntiJoin {
                left_column,
                right_column,
                ..
            } => [*left_column, *right_column],
            _ => return Err(PhysicalExecutionError::MaterializationDependencyIndexMismatch),
        };
        let keys = |relation: &DirectRelationRoot, column| {
            relation
                .occurrence()
                .iter_occurrence_handles_in_logical_order()
                .map(|handle| {
                    relation
                        .i64_at(handle, column)
                        .map(|key| (handle, key))
                        .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)
                })
                .collect::<Result<Vec<_>, _>>()
        };
        let frame = frame.bootstrap_source_native_i64(
            keys(&left, left_col)?,
            keys(&right, right_col)?,
            context,
            registry,
        )?;
        Ok(Arc::new(Self {
            revision: left.revision(),
            relations: [left, right],
            frame,
        }))
    }

    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.revision
    }

    #[must_use]
    pub fn relation(&self, side: usize) -> Option<&Arc<DirectRelationRoot>> {
        self.relations.get(side)
    }

    #[must_use]
    pub fn gamma_count(&self) -> u128 {
        self.frame.gamma_count()
    }

    #[must_use]
    pub fn anti_count(&self) -> usize {
        self.frame.anti_count()
    }

    /// Output materialization is deliberately demand-driven. Commit maintains
    /// Γ membership; actual AntiJoin rows are resolved only via physical roots.
    pub fn anti_rows(&self) -> Result<Vec<Row>, PhysicalExecutionError> {
        let mut handles = self
            .frame
            .source_native_anti_handles()
            .ok_or(PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
        let left = &self.relations[0];
        handles
            .sort_unstable_by_key(|handle| left.occurrence().logical_position_of_handle(*handle));
        handles
            .into_iter()
            .map(|handle| {
                left.row(handle)
                    .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        left.relation(),
                    ))
            })
            .collect()
    }

    /// One source-certified relation receipt, one physical mutation, one Γ
    /// projection, and one immutable successor. Other relation root is shared.
    pub fn prepare(
        self: &Arc<Self>,
        side: usize,
        target: RevisionId,
        delta: &RelationDelta,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<DirectGammaPairCandidate, PhysicalExecutionError> {
        if target == self.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let source = self
            .relations
            .get(side)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let relation_candidate = source.prepare(target, delta, registry)?;
        // Reuse the already source-certified B1/Physical receipt. No eager row
        // reconstruction into Carrier payloads merely to recover I64 Γ keys.
        let events =
            relation_candidate.i64_events(side, self.frame.source_native_columns()[side])?;
        let (frame, effect) =
            self.frame
                .advance_source_native_keys(self.revision, target, events, context)?;
        let mut relations = self.relations.clone();
        relations[side] = Arc::clone(&relation_candidate.successor);
        Ok(DirectGammaPairCandidate {
            source: Arc::clone(self),
            successor: Arc::new(Self {
                revision: target,
                relations,
                frame,
            }),
            effect: Some(effect),
            relation_transition: Some(relation_candidate),
        })
    }

    /// Prepare one same-handle replacement across the physical source and
    /// the already registered Γ frame, without a value-based or rowless fallback.
    /// The candidate is not a durable commit and must not be published outside
    /// the ordinary root-level admission/WAL boundary.
    pub fn prepare_same_handle_update644(
        self: &Arc<Self>,
        side: usize,
        target: RevisionId,
        updates: &[(StableRowHandle, Row, Row)],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<DirectGammaPairUpdateCandidate644, PhysicalExecutionError> {
        if target <= self.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let source = self
            .relations
            .get(side)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let relation_transition =
            source.prepare_same_handle_updates644(target, updates, registry)?;
        let mutations = relation_transition
            .carrier()
            .mutations()
            .iter()
            .map(|mutation| {
                let CarrierMutation::Update { source, old, new } = mutation else {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                };
                Ok(CarrierMutation::Update {
                    source: SourceOccurrenceHandle::new(
                        self.revision,
                        source.owner,
                        source.occurrence,
                    ),
                    old: Arc::clone(old),
                    new: Arc::clone(new),
                })
            })
            .collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        let carrier_effect = CarrierCommitEffect::new(self.revision, target, mutations);
        let (frame, effect) = self
            .frame
            .advance_source_native_i64(&carrier_effect, context)?;
        let mut relations = self.relations.clone();
        relations[side] = Arc::clone(relation_transition.successor());
        Ok(DirectGammaPairUpdateCandidate644 {
            source: Arc::clone(self),
            successor: Arc::new(Self {
                revision: target,
                relations,
                frame,
            }),
            effect,
            relation_transition,
            carrier_effect,
        })
    }

    /// Differential oracle for the previous eager Carrier→Gamma route.
    /// It is not compiled into the production library.
    #[cfg(test)]
    pub(crate) fn prepare_carrier_oracle_for_test(
        self: &Arc<Self>,
        side: usize,
        target: RevisionId,
        delta: &RelationDelta,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<DirectGammaPairCandidate, PhysicalExecutionError> {
        if target == self.revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let source = self
            .relations
            .get(side)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let relation_candidate = source.prepare(target, delta, registry)?;
        let carrier = relation_candidate.carrier();
        let aggregate_effect =
            CarrierCommitEffect::new(self.revision, target, carrier.mutations().to_vec());
        let (frame, effect) = self
            .frame
            .advance_source_native_i64(&aggregate_effect, context)?;
        let mut relations = self.relations.clone();
        relations[side] = Arc::clone(&relation_candidate.successor);
        Ok(DirectGammaPairCandidate {
            source: Arc::clone(self),
            successor: Arc::new(Self {
                revision: target,
                relations,
                frame,
            }),
            effect: Some(effect),
            relation_transition: Some(relation_candidate),
        })
    }

    pub fn prepare_reencoding(
        self: &Arc<Self>,
        side: usize,
        chunk: usize,
        encoding: DirectChunkEncoding,
    ) -> Result<DirectGammaPairCandidate, PhysicalExecutionError> {
        let source = self
            .relations
            .get(side)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let candidate = source.prepare_reencoding(chunk, encoding)?;
        let mut relations = self.relations.clone();
        relations[side] = Arc::clone(&candidate.successor);
        Ok(DirectGammaPairCandidate {
            source: Arc::clone(self),
            successor: Arc::new(Self {
                revision: self.revision,
                relations,
                frame: Arc::clone(&self.frame),
            }),
            effect: None,
            relation_transition: Some(candidate),
        })
    }
}

#[derive(Debug)]
pub struct DirectGammaPairUpdateCandidate644 {
    source: Arc<DirectGammaPairRoot>,
    successor: Arc<DirectGammaPairRoot>,
    effect: kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierEffect,
    relation_transition: DirectRelationUpdateCandidate644,
    carrier_effect: CarrierCommitEffect,
}

impl DirectGammaPairUpdateCandidate644 {
    #[must_use]
    pub fn successor(&self) -> &Arc<DirectGammaPairRoot> {
        &self.successor
    }

    #[must_use]
    pub fn carrier_effect(&self) -> &CarrierCommitEffect {
        &self.carrier_effect
    }

    #[must_use]
    pub fn gamma_effect(&self) -> &kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierEffect {
        &self.effect
    }

    #[must_use]
    pub fn source(&self) -> &Arc<DirectGammaPairRoot> {
        &self.source
    }
}

#[derive(Debug)]
pub struct DirectGammaPairCandidate {
    source: Arc<DirectGammaPairRoot>,
    successor: Arc<DirectGammaPairRoot>,
    effect: Option<kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierEffect>,
    relation_transition: Option<DirectRelationCandidate>,
}

impl DirectGammaPairCandidate {
    #[must_use]
    pub fn successor(&self) -> &Arc<DirectGammaPairRoot> {
        &self.successor
    }

    #[must_use]
    pub fn gamma_effect(
        &self,
    ) -> Option<&kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierEffect> {
        self.effect.as_ref()
    }

    /// Recover exact Carrier provenance only when a public consumer needs it.
    /// No second row owner is installed; this derives the effect from the same
    /// immutable physical source and successor used by Gamma.
    #[must_use]
    pub fn carrier_effect(&self) -> Option<&CarrierCommitEffect> {
        self.relation_transition
            .as_ref()
            .map(DirectRelationCandidate::carrier)
    }

    /// Materialize the *changed* AntiJoin rows from the original source/target
    /// physical owners. Unchanged membership is never scanned or copied.
    /// Codec-only candidates return None because they have no logical delta.
    pub fn project_registered_deltas(
        &self,
        anti_type: RelType,
        gamma_type: RelType,
    ) -> Result<Option<(RelationDelta, RelationDelta)>, PhysicalExecutionError> {
        let Some(effect) = &self.effect else {
            return Ok(None);
        };
        if effect.source_revision != self.source.revision
            || effect.target_revision != self.successor.revision
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let (mut inserted, mut removed) = effect
            .source_native_anti_handle_deltas()
            .ok_or(PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
        let before = &self.source.relations[0];
        let after = &self.successor.relations[0];
        for handle in effect
            .source_native_anti_payload_candidates()
            .ok_or(PhysicalExecutionError::MaterializationDependencyIndexMismatch)?
        {
            let old =
                before
                    .row(handle)
                    .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        before.relation,
                    ))?;
            let new =
                after
                    .row(handle)
                    .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                        after.relation,
                    ))?;
            if old != new {
                removed.push(handle);
                inserted.push(handle);
            }
        }
        inserted
            .sort_unstable_by_key(|handle| after.occurrence.logical_position_of_handle(*handle));
        removed
            .sort_unstable_by_key(|handle| before.occurrence.logical_position_of_handle(*handle));
        let resolve = |root: &DirectRelationRoot, handles: Vec<StableRowHandle>| {
            handles
                .into_iter()
                .map(|handle| {
                    root.row(handle)
                        .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                            root.relation,
                        ))
                })
                .collect::<Result<Vec<_>, _>>()
        };
        let old_gamma = i64::try_from(effect.gamma_before)
            .map_err(|_| PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
        let new_gamma = i64::try_from(effect.gamma_after)
            .map_err(|_| PhysicalExecutionError::MaterializationDependencyIndexMismatch)?;
        Ok(Some((
            RelationDelta {
                inserted: resolve(after, inserted)?,
                removed: resolve(before, removed)?,
                result_type: anti_type,
            },
            RelationDelta {
                inserted: vec![vec![kernel_model::Value::I64(new_gamma)]],
                removed: vec![vec![kernel_model::Value::I64(old_gamma)]],
                result_type: gamma_type,
            },
        )))
    }
}

#[derive(Debug)]
pub struct DirectGammaPairCell {
    current: RwLock<Arc<DirectGammaPairRoot>>,
}

impl DirectGammaPairCell {
    #[must_use]
    pub fn new(root: Arc<DirectGammaPairRoot>) -> Self {
        Self {
            current: RwLock::new(root),
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> Arc<DirectGammaPairRoot> {
        self.current
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub fn publish(
        &self,
        candidate: DirectGammaPairCandidate,
    ) -> Result<Arc<DirectGammaPairRoot>, PhysicalExecutionError> {
        let mut current = self
            .current
            .write()
            .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
        if !Arc::ptr_eq(&*current, &candidate.source) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        *current = Arc::clone(&candidate.successor);
        Ok(candidate.successor)
    }

    /// Publish one exact source-bound root and return its registered output
    /// deltas. Projection occurs before CAS: failures cannot publish a root
    /// without corresponding deltas, and a failed CAS delivers no deltas.
    /// The returned deltas refer to the exact source and successor revisions.
    /// One exact-source publication with both registered output and optional
    /// full Carrier provenance. Compute every fallible projection before CAS;
    /// neither effects nor a successor escape if the root comparison fails.
    pub fn publish_registered_with_carrier(
        &self,
        candidate: DirectGammaPairCandidate,
        anti_type: RelType,
        gamma_type: RelType,
    ) -> Result<
        (
            Arc<DirectGammaPairRoot>,
            Option<CarrierCommitEffect>,
            Option<(RelationDelta, RelationDelta)>,
        ),
        PhysicalExecutionError,
    > {
        let outputs = candidate.project_registered_deltas(anti_type, gamma_type)?;
        let carrier = if candidate.effect.is_some() {
            candidate.carrier_effect().map(|local| {
                CarrierCommitEffect::new(
                    candidate.source.revision,
                    candidate.successor.revision,
                    local.mutations().to_vec(),
                )
            })
        } else {
            None
        };
        let successor = self.publish(candidate)?;
        Ok((successor, carrier, outputs))
    }

    pub fn publish_registered(
        &self,
        candidate: DirectGammaPairCandidate,
        anti_type: RelType,
        gamma_type: RelType,
    ) -> Result<
        (
            Arc<DirectGammaPairRoot>,
            Option<(RelationDelta, RelationDelta)>,
        ),
        PhysicalExecutionError,
    > {
        let deltas = candidate.project_registered_deltas(anti_type, gamma_type)?;
        let successor = self.publish(candidate)?;
        Ok((successor, deltas))
    }
}

// CONT122: the existing semantic-quotient and factorized multiway execution
// consumes a storage capability rather than a NativeRelation. Implement it
// directly on the source-native owner: no InstalledRelation reconstruction, no
// row payload mirror, and no physical/semantic identity conflation.
// Direct roots currently advertise the recovery row-store layout only. Other
// layout bindings fail closed rather than silently resolving the wrong source.
impl crate::semantic_quotient_store::SemanticQuotientStoreView for DirectRelationRoot {
    fn semantic_quotient_logical_row_handles(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        self.cont122_admit_read(relation, layout)?;
        self.occurrence
            .iter_occurrence_handles_in_logical_order()
            .map(|handle| {
                self.locations.get(&handle).copied().ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                )
            })
            .collect()
    }

    fn semantic_quotient_row(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
        row_id: PhysicalRowId,
    ) -> Result<Row, PhysicalExecutionError> {
        self.cont122_admit_read(relation, layout)?;
        self.physical
            .row(row_id)
            .ok_or(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ))
    }

    fn semantic_quotient_value(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
        row_id: PhysicalRowId,
        column: usize,
    ) -> Result<crate::Value, PhysicalExecutionError> {
        self.cont122_admit_read(relation, layout)?;
        // Read just the requested column from the same generational physical
        // owner. Do not clone or decode the rest of the row for a quotient key.
        if let Some(value) = self.physical.value_owned(row_id, column) {
            return Ok(value);
        }
        if !self.physical.contains_live_id(row_id) {
            return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(
                relation,
            ));
        }
        Err(kernel_query::RelQueryError::ColumnOutOfBounds.into())
    }

    fn visit_semantic_quotient_columns(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
        columns: &[usize],
        visitor: &mut dyn FnMut(
            PhysicalRowId,
            &[crate::Value],
        ) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        self.cont122_admit_read(relation, layout)?;
        let mut scratch = Vec::with_capacity(columns.len());
        for handle in self.occurrence.iter_occurrence_handles_in_logical_order() {
            let id = self.locations.get(&handle).copied().ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
            )?;
            scratch.clear();
            for &column in columns {
                if column >= self.occurrence.result_type().columns.len() {
                    return Err(kernel_query::RelQueryError::ColumnOutOfBounds.into());
                }
                scratch.push(self.physical.value_owned(id, column).ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                )?);
            }
            visitor(id, &scratch)?;
        }
        Ok(())
    }

    // No retained quotient-index state in the direct physical owner yet.
    // The existing QCN consumer canonicalizes actual physical values instead.
    fn semantic_quotient_single_key(
        &self,
        binding: &crate::SemanticIndexBinding,
        _row_id: PhysicalRowId,
        _context: &SemanticContext,
        _registry: &SemanticRegistry,
    ) -> Result<Option<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
        self.cont122_admit_read(binding.relation, binding.layout)?;
        Ok(None)
    }

    fn has_semantic_quotient_capability(
        &self,
        binding: &crate::SemanticIndexBinding,
        _context: &SemanticContext,
        _registry: &SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        self.cont122_admit_read(binding.relation, binding.layout)?;
        Ok(false)
    }
}

impl DirectRelationRoot {
    fn cont122_admit_read(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
    ) -> Result<(), PhysicalExecutionError> {
        if relation != self.relation || layout != self.layout {
            return Err(PhysicalExecutionError::MissingPhysicalRelation {
                relation,
                layout: layout.id,
            });
        }
        Ok(())
    }
}

// Runtime consumer admission for the whole direct relation catalog: one
// source-bound physical owner, arbitrary installed layout identity, no second
// materialized PhysicalStore and no per-relation publication cell.
impl DirectRelationSetRoot {
    /// Read through the catalog-issued revision pin. Unlike a raw leaf,
    /// this view is valid for a certified sparse successor whose unchanged
    /// physical/Γ content predates the catalog epoch.
    pub(crate) fn read_relation_epoch320(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<RootRelativeRelationRead313<'_>, PhysicalExecutionError> {
        let admitted = RootRelativeRelationRead313::from_current(self, relation)?;
        admitted.admit_layout(layout)?;
        Ok(admitted)
    }

    pub(crate) fn physical_read_relation161(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<&DirectRelationRoot, PhysicalExecutionError> {
        if !self.relations.contains_key(&relation) {
            return Err(PhysicalExecutionError::MissingPhysicalRelation {
                relation,
                layout: layout.id,
            });
        }
        RootRelativeRelationRead313::from_current(self, relation)?.current_stamped_leaf(layout)
    }
}

impl crate::semantic_quotient_store::SemanticQuotientStoreView for DirectRelationSetRoot {
    fn semantic_quotient_logical_row_handles(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, relation)?
            .semantic_quotient_logical_row_handles(relation, layout)
    }

    fn semantic_quotient_row(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        row_id: PhysicalRowId,
    ) -> Result<Row, PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, relation)?
            .semantic_quotient_row(relation, layout, row_id)
    }

    fn semantic_quotient_value(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        row_id: PhysicalRowId,
        column: usize,
    ) -> Result<crate::Value, PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, relation)?
            .semantic_quotient_value(relation, layout, row_id, column)
    }

    fn visit_semantic_quotient_columns(
        &self,
        relation: SemanticId,
        layout: LayoutBinding,
        columns: &[usize],
        visitor: &mut dyn FnMut(
            PhysicalRowId,
            &[crate::Value],
        ) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        RootRelativeRelationRead313::from_current(self, relation)?
            .visit_semantic_quotient_columns(relation, layout, columns, visitor)
    }

    fn semantic_quotient_single_key(
        &self,
        binding: &crate::SemanticIndexBinding,
        row_id: PhysicalRowId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
        if self.semantic_context() != context {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        if binding.key_parts.len() == 1 && self.quotient_factors.contains_key(binding) {
            return Ok(self
                .quotient_row_key166(binding, row_id, registry)?
                .and_then(|mut tuple| if tuple.len() == 1 { tuple.pop() } else { None }));
        }
        RootRelativeRelationRead313::from_current(self, binding.relation)?
            .semantic_quotient_single_key(binding, row_id, context, registry)
    }

    fn has_semantic_quotient_capability(
        &self,
        binding: &crate::SemanticIndexBinding,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        if self.semantic_context() != context {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        RootRelativeRelationRead313::from_current(self, binding.relation)?;
        match self.quotient_factors.get(binding) {
            Some(state) => state.compatible_with(context, registry),
            None => Ok(false),
        }
    }
}

// A two-relation multiway plan observes exactly the two roots already retained
// by its Γ state. Dispatch by relation identity; do not copy/convert payloads.
impl crate::semantic_quotient_store::SemanticQuotientStoreView for DirectGammaPairRoot {
    fn semantic_quotient_logical_row_handles(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        self.cont122_relation(relation, layout)?
            .semantic_quotient_logical_row_handles(relation, layout)
    }
    fn semantic_quotient_row(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
        row_id: PhysicalRowId,
    ) -> Result<Row, PhysicalExecutionError> {
        self.cont122_relation(relation, layout)?
            .semantic_quotient_row(relation, layout, row_id)
    }
    fn semantic_quotient_value(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
        row_id: PhysicalRowId,
        column: usize,
    ) -> Result<crate::Value, PhysicalExecutionError> {
        self.cont122_relation(relation, layout)?
            .semantic_quotient_value(relation, layout, row_id, column)
    }
    fn visit_semantic_quotient_columns(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
        columns: &[usize],
        visitor: &mut dyn FnMut(
            PhysicalRowId,
            &[crate::Value],
        ) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        self.cont122_relation(relation, layout)?
            .visit_semantic_quotient_columns(relation, layout, columns, visitor)
    }

    fn semantic_quotient_single_key(
        &self,
        binding: &crate::SemanticIndexBinding,
        row_id: PhysicalRowId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<kernel_semantics::CanonicalEqKey>, PhysicalExecutionError> {
        self.cont122_relation(binding.relation, binding.layout)?
            .semantic_quotient_single_key(binding, row_id, context, registry)
    }
    fn has_semantic_quotient_capability(
        &self,
        binding: &crate::SemanticIndexBinding,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<bool, PhysicalExecutionError> {
        self.cont122_relation(binding.relation, binding.layout)?
            .has_semantic_quotient_capability(binding, context, registry)
    }
}

impl DirectGammaPairRoot {
    fn cont122_relation(
        &self,
        relation: SemanticId,
        layout: crate::LayoutBinding,
    ) -> Result<&DirectRelationRoot, PhysicalExecutionError> {
        self.relations
            .iter()
            .find(|root| root.relation() == relation)
            .map(Arc::as_ref)
            .ok_or(PhysicalExecutionError::MissingPhysicalRelation {
                relation,
                layout: layout.id,
            })
    }
}

#[cfg(test)]
mod cont641_exact_carrier_retire_tests {
    use super::*;
    use kernel_model::Value;
    use kernel_query::{RelExpr, RelationDelta};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    #[test]
    fn exact_b1_physical_retire_preserves_other_equal_bag_occurrence() {
        let relation = SemanticId::new(641_001);
        let eq = SemanticId::new(641_002);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(641_003));
        env.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(641_004));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment: env,
        };
        let rows = vec![vec![Value::I64(7)], vec![Value::I64(7)]];
        let ty = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let leaf = DirectRelationRoot::install(
            RevisionId::new(12),
            relation,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        let root = DirectRelationSetRoot::assemble(vec![leaf]).unwrap();
        let before = root.relation(relation).unwrap();
        let handles = before.occurrence().occurrence_handles_in_logical_order();
        let delta = RelationDelta {
            removed: vec![vec![Value::I64(7)]],
            inserted: Vec::new(),
            result_type: ty,
        };
        let exact = root
            .prepare_exact_source_handles641(
                RevisionId::new(13),
                &[(relation, &delta, &[handles[1]])],
                &registry,
            )
            .unwrap();
        let next = exact.successor().relation(relation).unwrap();
        assert_eq!(
            next.occurrence().occurrence_handles_in_logical_order(),
            vec![handles[0]]
        );
        assert_eq!(next.row(handles[0]), Some(rows[0].clone()));
        assert_eq!(next.row(handles[1]), None);
        assert_eq!(before.row(handles[1]), Some(rows[1].clone()));
        let fifo = root
            .prepare(RevisionId::new(13), &[(relation, delta.clone())], &registry)
            .unwrap();
        let fifo_next = fifo.successor().relation(relation).unwrap();
        assert!(fifo_next.row(handles[0]).is_none());
        assert_eq!(fifo_next.row(handles[1]), Some(rows[1].clone()));
        assert!(
            root.prepare_exact_source_handles641(
                RevisionId::new(13),
                &[(
                    relation,
                    &delta,
                    &[StableRowHandle {
                        slot: 1234,
                        generation: 0
                    }]
                )],
                &registry,
            )
            .is_err()
        );
        assert!(
            root.prepare_exact_source_handles641(
                RevisionId::new(13),
                &[(relation, &delta, &[])],
                &registry,
            )
            .is_err()
        );
    }
}

#[cfg(test)]
mod cont1056_leaf_admission_tests {
    use super::*;
    use kernel_model::Value;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticEnvironment, TypeExpr,
    };
    use kernel_semantics::EquivalenceModule;
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    #[test]
    fn cont1056_cold_leaf_and_sparse_successor_preserve_exact_gamma_and_postings() {
        let kind = SemanticId::new(610_561);
        let relation = SemanticId::new(610_562);
        let eq = SemanticId::new(610_563);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind));
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(610_564));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(610_565));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind))],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let ty = kernel_query::RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let row = |i| {
            vec![Value::HistoricalEntityId {
                entity_type: kind,
                id: kernel_types::EntityId::new(i),
            }]
        };
        let rows = vec![row(1), row(1), row(2), row(3)];
        let source = DirectRelationRoot::install(
            RevisionId::new(1),
            relation,
            &rows,
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        // The imported B1 is not allowed to rely on the physical row count alone.
        let wrong = RelationBaseWitness::build(
            RevisionId::new(1),
            relation,
            &[row(9), row(1), row(2), row(3)],
            ty.clone(),
            &context,
            &registry,
        )
        .unwrap();
        assert!(
            DirectRelationRoot::import_runtime_source160(
                &wrong,
                source.layout(),
                source.durable_layout_kind176(),
                source.physical.clone()
            )
            .is_err()
        );
        let valid = DirectRelationRoot::import_runtime_source160(
            source.occurrence(),
            source.layout(),
            source.durable_layout_kind176(),
            source.physical.clone(),
        )
        .unwrap();
        valid.audit_source_leaf1056().unwrap();
        let delta = RelationDelta {
            removed: vec![row(1)],
            inserted: vec![row(4)],
            result_type: ty,
        };
        let candidate = source
            .prepare(RevisionId::new(2), &delta, &registry)
            .unwrap();
        let successor = candidate.successor();
        successor.audit_source_leaf1056().unwrap();
        let h = successor
            .occurrence()
            .occurrence_handle_at_position(0)
            .unwrap();
        assert_eq!(successor.row(h), Some(row(1)));
        let updates = [(h, row(1), row(5))];
        let update = successor
            .prepare_same_handle_updates644(RevisionId::new(3), &updates, &registry)
            .unwrap();
        update.successor().audit_source_leaf1056().unwrap();
        let handles = update
            .successor()
            .occurrence()
            .occurrence_handles_in_logical_order();
        let forged = update.successor().with_forged_locator_for_test215(
            handles[0],
            update.successor().physical_id(handles[1]).unwrap(),
        );
        assert!(forged.audit_source_leaf1056().is_err());
    }
}

#[cfg(test)]
mod cont1106_private_placement_tests {
    use super::*;
    use kernel_model::{FiniteModel, Value};
    use kernel_query::{AggregateSpec, OrderDirection, RelDifferentialProgram, RelExpr};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticEnvironment, TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, OrderingModule};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    #[test]
    fn cont1574_initial_exact_equi_join_cold_and_b1_share_budget() {
        use kernel_transport::{MigrationRelationRewrite, RelationRewrite, SchemaMigrationProgram};
        let (left, right, out, eq) = (
            SemanticId::new(15740),
            SemanticId::new(15741),
            SemanticId::new(15742),
            SemanticId::new(15743),
        );
        let mut registry = SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1574));
        environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        let context = |epoch, relations: &[(SemanticId, usize)]| {
            let mut schema = Schema::new(SchemaRevisionId::new(epoch));
            for &(id, width) in relations {
                schema
                    .define_relation(RelationDef {
                        id,
                        columns: vec![TypeExpr::Scalar(ScalarType::I64); width],
                        semantics: RelationSemantics::Bag {
                            column_equivalences: vec![eq; width],
                        },
                    })
                    .unwrap();
            }
            SemanticContext {
                schema,
                environment: environment.clone(),
            }
        };
        let source_context = context(15745, &[(left, 1), (right, 1)]);
        let target_context = context(15746, &[(out, 2)]);
        let left_data = (0..400i64)
            .rev()
            .map(|n| vec![Value::I64(n)])
            .collect::<Vec<_>>();
        let right_data = (398..798i64)
            .map(|n| vec![Value::I64(n)])
            .collect::<Vec<_>>();
        let source = DirectRelationSetRoot::assemble(
            [(left, &left_data), (right, &right_data)].map(|(id, rows)| {
                let ty = RelExpr::Scan(id)
                    .typecheck(&source_context, &registry)
                    .unwrap();
                DirectRelationRoot::install(
                    RevisionId::new(1),
                    id,
                    rows,
                    ty,
                    &source_context,
                    &registry,
                )
                .unwrap()
            }),
        )
        .unwrap();
        let expr = RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        // Both admitted sources contain 400 rows. The independent natural
        // nested-loop result has only 2 matches in left FIFO order.
        let expected = vec![
            vec![Value::I64(399), Value::I64(399)],
            vec![Value::I64(398), Value::I64(398)],
        ];
        let counts = [(left, 400), (right, 400)].into_iter().collect();
        let plan = RelDifferentialProgram::compile(&expr, &source_context, &registry).unwrap();
        assert!(
            kernel_query::OrderedOccurrenceGraph1105::initial_work_bound(&plan, &counts)
                .unwrap()
                .unwrap()
                > 1_048_576
        );
        let transport = Arc::new(
            SchemaMigrationProgram::new(
                target_context.clone(),
                vec![],
                vec![MigrationRelationRewrite::Query(RelationRewrite {
                    target_relation: out,
                    transform: expr,
                })],
            )
            .verify(&source_context, &registry)
            .unwrap(),
        );
        let pool = Arc::new(kernel_query::CoveredPreviewBudget1252::new(
            16 * 1024 * 1024,
        ));
        let issue = || {
            DirectRelationSetRoot::issue_verified_migration_images1086(
                &source,
                RevisionId::new(2),
                &transport,
                None,
                &registry,
                None,
                None,
                false,
                None,
                Some(&pool),
            )
        };
        {
            let mut another =
                OccurrenceWork1105::new(1).with_shared_preview_budget1252(Arc::clone(&pool));
            another
                .reserve_plan_layout1253(16 * 1024 * 1024 - 1)
                .unwrap();
            assert!(matches!(
                issue(),
                Err(PhysicalExecutionError::MigrationTransport(_))
            ));
            assert_eq!(pool.reserved(), 16 * 1024 * 1024 - 1);
        }
        let (images, target, reuse) = issue().unwrap();
        assert!(
            reuse.query_graphs1105.is_empty(),
            "test exercises the explicit initial evaluator"
        );
        let leaf = target.relation(out).unwrap();
        assert_eq!(
            leaf.ordered()
                .unwrap()
                .into_iter()
                .map(|(_, r)| r)
                .collect::<Vec<_>>(),
            expected
        );
        let ty = RelExpr::Scan(out)
            .typecheck(&target_context, &registry)
            .unwrap();
        let witness = RelationBaseWitness::build(
            RevisionId::new(2),
            out,
            &expected,
            ty,
            &target_context,
            &registry,
        )
        .unwrap();
        let legacy = DirectRelationSetRoot::install_migration_leaf1097(
            out,
            leaf.layout(),
            leaf.durable_layout_kind176(),
            2,
            expected,
            witness,
        )
        .unwrap();
        assert_eq!(
            images[0].bytes,
            legacy.physical.encode_checkpoint_frames1032().unwrap()
        );
        // The native frame keeps the one source-issued physical chunk
        // alive after the runtime root is gone. Compute it from independent
        // fixed-array geometry (not the pool's value before a drop).
        let fixed = leaf.physical.audit_bootstrap_i64_fixed1578(2, 2);
        let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
        let archive_pinned = fixed + fund;
        drop(legacy);
        drop(reuse);
        drop(target);
        assert_eq!(pool.reserved(), archive_pinned);
        drop(images);
        assert_eq!(pool.reserved(), 0);
        println!(
            "CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned={archive_pinned} fixed_arrays={fixed} shared_fund={fund} original_wire=true concurrent_pressure=true last_release=true PASS"
        );
    }

    #[test]
    fn cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget() {
        use kernel_transport::{MigrationRelationRewrite, RelationRewrite, SchemaMigrationProgram};
        let (source_key, out, eq) = (
            SemanticId::new(16540),
            SemanticId::new(16541),
            SemanticId::new(16542),
        );
        let mut registry = SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1654));
        environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        let context = |epoch, relation| {
            let mut schema = Schema::new(SchemaRevisionId::new(epoch));
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
            SemanticContext {
                schema,
                environment: environment.clone(),
            }
        };
        let source_context = context(16543, source_key);
        let target_context = context(16544, out);
        let rows = (0..256)
            .map(|i| vec![Value::I64(i % 2)])
            .collect::<Vec<_>>();
        let source_type = RelExpr::Scan(source_key)
            .typecheck(&source_context, &registry)
            .unwrap();
        let source = DirectRelationSetRoot::assemble([DirectRelationRoot::install(
            RevisionId::new(1),
            source_key,
            &rows,
            source_type,
            &source_context,
            &registry,
        )
        .unwrap()])
        .unwrap();
        let expr = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(source_key)),
            column: 0,
            value: Value::I64(1),
            equivalence: eq,
        };
        let transport = Arc::new(
            SchemaMigrationProgram::new(
                target_context.clone(),
                vec![],
                vec![MigrationRelationRewrite::Query(RelationRewrite {
                    target_relation: out,
                    transform: expr,
                })],
            )
            .verify(&source_context, &registry)
            .unwrap(),
        );
        assert!(transport.bag_occurrence_query1104(out).is_some());
        let pool = Arc::new(kernel_query::CoveredPreviewBudget1252::new(1 << 20));
        let issue = || {
            DirectRelationSetRoot::issue_verified_migration_images1086(
                &source,
                RevisionId::new(2),
                &transport,
                None,
                &registry,
                None,
                None,
                true,
                None,
                Some(&pool),
            )
        };
        let mut blocker =
            OccurrenceWork1105::new(1).with_shared_preview_budget1252(Arc::clone(&pool));
        blocker.reserve_plan_layout1253((1 << 20) - 1).unwrap();
        assert!(matches!(
            issue(),
            Err(PhysicalExecutionError::Query(
                kernel_query::RelQueryError::OccurrenceSharedBudgetBusy1252
            ))
        ));
        assert_eq!(pool.reserved(), (1 << 20) - 1);
        drop(blocker);
        let (images, target, reuse) = issue().unwrap();
        assert!(
            reuse.query_graphs1105.is_empty(),
            "original source-order specialization stays in use"
        );
        let leaf = target.relation(out).unwrap();
        let handles = leaf
            .occurrence()
            .iter_occurrence_handles_in_logical_order()
            .collect::<Vec<_>>();
        assert_eq!(
            handles.iter().map(|h| h.slot).collect::<Vec<_>>(),
            (1..256).step_by(2).collect::<Vec<_>>()
        );
        assert_eq!(leaf.occurrence().next_occurrence_slot(), 256);
        for (physical_slot, h) in handles.into_iter().enumerate() {
            assert_eq!(
                leaf.physical_id(h),
                Some(PhysicalRowId {
                    slot: physical_slot,
                    generation: 0
                })
            );
            assert_eq!(leaf.row(h), Some(vec![Value::I64(1)]));
        }
        let independent = DirectRelationSetRoot::recover_source_native_migration393(
            &source,
            RevisionId::new(2),
            &target_context,
            &[],
            &images,
            &registry,
            &transport,
        )
        .unwrap();
        let independent = independent.relation(out).unwrap();
        assert_eq!(independent.occurrence(), leaf.occurrence());
        assert_eq!(
            independent.checkpoint_physical_image1032().unwrap(),
            leaf.checkpoint_physical_image1032().unwrap()
        );
        let fixed = leaf.physical.audit_bootstrap_i64_fixed1578(128, 1);
        let before = pool.reserved();
        let loc = leaf
            .locations_map()
            .audit_requested_owners1665(&mut std::collections::BTreeSet::new(), |a| {
                a.0.issued_by1665(&pool)
            });
        assert!(loc > 0);
        let classes = leaf
            .occurrence()
            .private_query_class_index_requested1681(&pool);
        assert!(classes > 0);
        assert_eq!(
            before,
            fixed + loc + classes + OccurrenceWork1105::replay_backing_fund_layout1259()
        );
        drop(reuse);
        drop(target);
        let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
        assert_eq!(pool.reserved(), fixed + fund);
        drop(images);
        assert_eq!(pool.reserved(), 0);
        println!(
            "CONT1654_POINTWISE_BOOTSTRAP source=256 projected=128 fixed={fixed} resident={before} matching_odd_source_handles=true cold_exact=true last_drop=0 PASS"
        );
    }

    #[test]
    fn cont1465_retained_graph_catalog_shares_and_retires_original_backing() {
        use kernel_transport::{MigrationRelationRewrite, RelationRewrite, SchemaMigrationProgram};
        let source_key = SemanticId::new(14651);
        let target_keys = [SemanticId::new(14653), SemanticId::new(14652)];
        let eq = SemanticId::new(14654);
        let mut registry = SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14655));
        environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        let context = |epoch, relations: &[SemanticId]| {
            let mut schema = Schema::new(SchemaRevisionId::new(epoch));
            for &id in relations {
                schema
                    .define_relation(RelationDef {
                        id,
                        columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                        semantics: RelationSemantics::Bag {
                            column_equivalences: vec![eq],
                        },
                    })
                    .unwrap();
            }
            SemanticContext {
                schema,
                environment: environment.clone(),
            }
        };
        let source_context = context(14656, &[source_key]);
        let target_context = context(14657, &target_keys);
        let ty = RelExpr::Scan(source_key)
            .typecheck(&source_context, &registry)
            .unwrap();
        let rows = [1_i64, 1, 7, 9].map(|v| vec![Value::I64(v)]).to_vec();
        let source = DirectRelationSetRoot::assemble([DirectRelationRoot::install(
            RevisionId::new(1),
            source_key,
            &rows,
            ty,
            &source_context,
            &registry,
        )
        .unwrap()])
        .unwrap();
        let expr = RelExpr::Union {
            left: Box::new(RelExpr::Scan(source_key)),
            right: Box::new(RelExpr::Scan(source_key)),
        };
        let rewrites = target_keys
            .into_iter()
            .map(|target_relation| {
                MigrationRelationRewrite::Query(RelationRewrite {
                    target_relation,
                    transform: expr.clone(),
                })
            })
            .collect();
        let transport = Arc::new(
            SchemaMigrationProgram::new(target_context, vec![], rewrites)
                .verify(&source_context, &registry)
                .unwrap(),
        );
        let pool = Arc::new(kernel_query::CoveredPreviewBudget1252::new(
            16 * 1024 * 1024,
        ));
        let issue = |prior, suffix| {
            DirectRelationSetRoot::issue_verified_migration_images1086(
                &source,
                RevisionId::new(2),
                &transport,
                None,
                &registry,
                prior,
                suffix,
                true,
                None,
                Some(&pool),
            )
        };
        let first = issue(None, None).unwrap();
        let resident = pool.reserved();
        assert_eq!(first.2.query_graphs1105.len(), 2);
        let layout = first.2.query_graphs1105.estimated_heap_bytes();
        assert!(layout > 0 && resident >= layout);
        let next = issue(Some(&first.2), Some(&[])).unwrap();
        assert_eq!(next.0, first.0);
        assert!(Arc::ptr_eq(&next.0, &first.0));
        assert!(Arc::ptr_eq(&next.1, &first.1));
        assert!(next.2.query_touched1105.is_empty());
        let next_epoch = DirectRelationSetRoot::issue_verified_migration_images1086(
            &source,
            RevisionId::new(3),
            &transport,
            None,
            &registry,
            Some(&next.2),
            Some(&[]),
            true,
            None,
            Some(&pool),
        )
        .unwrap();
        assert_eq!(next_epoch.1.revision(), RevisionId::new(3));
        assert!(next_epoch.1.relations.shares_root_with(&next.1.relations));
        assert!(Arc::ptr_eq(&next_epoch.0, &next.0));
        drop(next_epoch);
        assert!(
            next.2
                .query_graphs1105
                .shares_root_with(&first.2.query_graphs1105)
        );
        assert_eq!(pool.reserved(), resident);
        drop(first);
        assert_eq!(pool.reserved(), resident);
        drop(next);
        assert_eq!(pool.reserved(), 0);
        println!(
            "CONT1465_GRAPH_CATALOG graph_map_layout={layout} resident={resident} shared_old_pin=true final_zero=true PASS"
        );
    }

    #[test]
    fn cont1472_placement_window_exact_requested_layout_one_short() {
        use kernel_transport::{MigrationRelationRewrite, RelationRewrite, SchemaMigrationProgram};
        let source_key = SemanticId::new(14651);
        let target_keys = [SemanticId::new(14653), SemanticId::new(14652)];
        let eq = SemanticId::new(14654);
        let mut registry = SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14655));
        environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        let context = |epoch, relations: &[SemanticId]| {
            let mut schema = Schema::new(SchemaRevisionId::new(epoch));
            for &id in relations {
                schema
                    .define_relation(RelationDef {
                        id,
                        columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                        semantics: RelationSemantics::Bag {
                            column_equivalences: vec![eq],
                        },
                    })
                    .unwrap();
            }
            SemanticContext {
                schema,
                environment: environment.clone(),
            }
        };
        let source_context = context(14656, &[source_key]);
        let target_context = context(14657, &target_keys);
        let ty = RelExpr::Scan(source_key)
            .typecheck(&source_context, &registry)
            .unwrap();
        let rows = [1_i64, 1, 7, 9].map(|v| vec![Value::I64(v)]).to_vec();
        let source = DirectRelationSetRoot::assemble([DirectRelationRoot::install(
            RevisionId::new(1),
            source_key,
            &rows,
            ty,
            &source_context,
            &registry,
        )
        .unwrap()])
        .unwrap();
        let expr = RelExpr::Union {
            left: Box::new(RelExpr::Scan(source_key)),
            right: Box::new(RelExpr::Scan(source_key)),
        };
        let rewrites = target_keys
            .into_iter()
            .map(|target_relation| {
                MigrationRelationRewrite::Query(RelationRewrite {
                    target_relation,
                    transform: expr.clone(),
                })
            })
            .collect();
        let transport = Arc::new(
            SchemaMigrationProgram::new(target_context, vec![], rewrites)
                .verify(&source_context, &registry)
                .unwrap(),
        );
        let pool = Arc::new(kernel_query::CoveredPreviewBudget1252::new(
            16 * 1024 * 1024,
        ));
        let issue = |prior, suffix| {
            DirectRelationSetRoot::issue_verified_migration_images1086(
                &source,
                RevisionId::new(2),
                &transport,
                None,
                &registry,
                prior,
                suffix,
                true,
                None,
                Some(&pool),
            )
        };
        let first = issue(None, None).unwrap();
        let graph = first.2.query_graphs1105.get(&target_keys[0]).unwrap();
        let physical = first.1.relation(target_keys[0]).unwrap();
        let h = source
            .relation(source_key)
            .unwrap()
            .occurrence()
            .occurrence_handle_at_position(0)
            .unwrap();
        let mut edits = PersistentOrdMap::default();
        edits.insert(
            source_key,
            vec![ScanOccurrenceChange1105 {
                handle: h,
                before: Some(rows[0].clone()),
                after: None,
            }],
        );
        let (next, delta) = graph
            .advance(&edits, &registry, &mut OccurrenceWork1105::new(10000))
            .unwrap();
        assert_eq!(delta.len(), 2);
        let revision = RevisionId::new(3);
        let direct = physical
            .advance_private_graph1106(revision, graph, &next, &delta)
            .unwrap();
        let issue = |cap| -> Result<_, PhysicalExecutionError> {
            let mut work = OccurrenceWork1105::new(10000).with_covered_scratch_limit1241(cap);
            let mut window = PrivatePlacementWindow1112::new(graph);
            window.push(graph, &next, &delta, &mut work)?;
            let (placed, changed, count) =
                window.finish(physical, &next, revision, &mut work, &registry)?;
            assert_eq!(count, delta.len());
            Ok((placed, changed, work.covered_scratch_peak1241()))
        };
        let mut probe = OccurrenceWork1105::new(10000).with_covered_scratch_limit1241(1024 * 1024);
        let mut window = PrivatePlacementWindow1112::new(graph);
        window.push(graph, &next, &delta, &mut probe).unwrap();
        window
            .finish(physical, &next, revision, &mut probe, &registry)
            .unwrap();
        let peak = probe.covered_scratch_peak1241();
        assert!(peak > 0);
        probe.reserve_plan_layout1253(1024 * 1024).unwrap();
        let (exact, handles, actual) = issue(peak).unwrap();
        assert_eq!(handles, direct.1);
        assert_eq!(actual, peak);
        assert_eq!(exact.occurrence(), direct.0.occurrence());
        assert_eq!(
            exact.checkpoint_physical_image1032().unwrap(),
            direct.0.checkpoint_physical_image1032().unwrap()
        );
        assert!(matches!(
            issue(peak - 1),
            Err(PhysicalExecutionError::Query(
                kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105
            ))
        ));
        assert_eq!(physical.revision(), RevisionId::new(2));
        println!(
            "CONT1472_WINDOW_LAYOUT measured_peak={peak} exact_b1_wire=true one_byte_short=true original_unchanged=true PASS"
        );
    }

    #[test]
    fn cont1445_migration_layout_direct_source_matches_external_recipe_oracle() {
        use kernel_durability::{
            DurablePhysicalArtifactSpec as Recipe, DurableRelationLayoutKind as Kind,
        };
        use kernel_transport::SchemaMigrationProgram;
        let relation = SemanticId::new(14450);
        let eq = SemanticId::new(14451);
        let mut registry = SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14452));
        environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        let context = |epoch| {
            let mut schema = Schema::new(SchemaRevisionId::new(epoch));
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
            SemanticContext {
                schema,
                environment: environment.clone(),
            }
        };
        let source_context = context(14453);
        let target_context = context(14454);
        let transport = Arc::new(
            SchemaMigrationProgram::new(target_context.clone(), vec![], vec![])
                .verify(&source_context, &registry)
                .unwrap(),
        );
        let source_revision = RevisionId::new(1);
        let target_revision = RevisionId::new(2);
        let rows = [1_i64, 1, 7, 9].map(|v| vec![Value::I64(v)]).to_vec();
        let ty = RelExpr::Scan(relation)
            .typecheck(&source_context, &registry)
            .unwrap();
        for (index, kind) in [Kind::RowStore, Kind::ValueColumnar, Kind::TypedColumnar]
            .into_iter()
            .enumerate()
        {
            let id = crate::LayoutId(7_500 + index as u128);
            let family = if index == 0 {
                crate::LayoutFamily::RowStore
            } else {
                crate::LayoutFamily::Columnar
            };
            let expected = LayoutBinding { id, family };
            let witness = RelationBaseWitness::build(
                source_revision,
                relation,
                &rows,
                ty.clone(),
                &source_context,
                &registry,
            )
            .unwrap();
            let leaf = DirectRelationSetRoot::install_migration_leaf1097(
                relation,
                expected,
                kind,
                1,
                rows.clone(),
                witness,
            )
            .unwrap();
            let source = DirectRelationSetRoot::assemble([leaf]).unwrap();
            let explicit = source.durable_physical_artifact_specs176();
            assert!(source.has_only_relation_layout_artifacts1444());
            assert_eq!(
                explicit,
                vec![Recipe::RelationLayout {
                    relation,
                    layout_id: id.0,
                    kind
                }]
            );
            let (wire, old) = DirectRelationSetRoot::issue_verified_migration_images617(
                &source,
                target_revision,
                &transport,
                &explicit,
                &registry,
            )
            .unwrap();
            let (native, checked, _) = DirectRelationSetRoot::issue_verified_migration_images1086(
                &source,
                target_revision,
                &transport,
                None,
                &registry,
                None,
                None,
                false,
                None,
                None,
            )
            .unwrap();
            assert_eq!(native.as_slice(), wire.as_slice());
            let actual = checked.relation(relation).unwrap();
            assert_eq!(actual.layout(), expected);
            assert_eq!(actual.durable_layout_kind176(), kind);
            assert_eq!(
                actual.occurrence(),
                old.relation(relation).unwrap().occurrence()
            );
            let mut duplicate = explicit.clone();
            duplicate.extend(explicit.clone());
            assert!(
                DirectRelationSetRoot::issue_verified_migration_images617(
                    &source,
                    target_revision,
                    &transport,
                    &duplicate,
                    &registry
                )
                .is_err()
            );
            let cold = DirectRelationSetRoot::recover_source_native_migration393(
                &source,
                target_revision,
                &target_context,
                &explicit,
                &native,
                &registry,
                &transport,
            )
            .unwrap();
            assert_eq!(
                cold.relation(relation).unwrap().ordered().unwrap(),
                actual.ordered().unwrap()
            );
            println!(
                "CONT1445_DIRECT_LAYOUT kind={kind:?} independent_wire_equal=true duplicate_refused=true exact_cold=true PASS"
            );
        }
    }

    #[test]
    fn cont1422_native_cold_recipe_owner_matches_original_map_exact_and_one_short() {
        use kernel_durability::{
            DurablePhysicalArtifactSpec as Recipe, DurableRelationLayoutKind as Kind,
        };
        let count = 257usize;
        let mut schema = Schema::new(SchemaRevisionId::new(14220));
        for n in 0..count {
            schema
                .define_relation(RelationDef {
                    id: SemanticId::new((n + 1) as u128),
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![SemanticId::new(14221)],
                    },
                })
                .unwrap();
        }
        let cx = SemanticContext {
            schema,
            environment: SemanticEnvironment::new(SemanticEnvId::new(14220)),
        };
        let recipe = |n: usize| Recipe::RelationLayout {
            relation: SemanticId::new((n + 1) as u128),
            layout_id: (n + 100) as u128,
            kind: if n % 2 == 0 {
                Kind::RowStore
            } else {
                Kind::TypedColumnar
            },
        };
        let mut recipes = (0..count).rev().map(recipe).collect::<Vec<_>>();
        recipes.extend([recipe(777), recipe(777)]);
        let old = DirectRelationSetRoot::durable_relation_layout_expectations_by1375(
            |id| cx.schema.relation(*id).is_some(),
            &recipes,
        )
        .unwrap();
        let size = core::alloc::Layout::array::<(SemanticId, (LayoutBinding, Kind))>(count)
            .unwrap()
            .size();
        let work = |cap| {
            OccurrenceWork1105::new(usize::MAX)
                .with_native_cold_scan1265()
                .with_covered_scratch_limit1241(cap)
        };
        let mut reject = work(size - 1);
        assert!(
            DirectRelationSetRoot::cold_layout_recipes1421(&cx, &recipes, &mut reject).is_err()
        );
        assert_eq!(reject.native_cold_fixed_index_probes1421(), 0);
        let mut exact = work(size);
        let (got, bytes) =
            DirectRelationSetRoot::cold_layout_recipes1421(&cx, &recipes, &mut exact).unwrap();
        assert_eq!(bytes, size);
        assert!(got.iter().map(|(id, entry)| (id, entry)).eq(old.iter()));
        let probes = exact.native_cold_fixed_index_probes1421();
        assert!(probes >= count - 1);
        drop(got);
        exact.release_native_cold_catalog1375(bytes);
        recipes.push(recipe(12));
        let fail = || OccurrenceWork1105::new(usize::MAX).with_native_cold_scan1265();
        assert!(
            DirectRelationSetRoot::cold_layout_recipes1421(&cx, &recipes, &mut fail()).is_err()
        );
        assert!(
            DirectRelationSetRoot::durable_relation_layout_expectations_by1375(
                |id| cx.schema.relation(*id).is_some(),
                &recipes
            )
            .is_err()
        );
        println!(
            "CONT1422_COLD_RECIPES rows={count} requested_layout={bytes} exact_scalar_sort_probes={probes} one_short=true PASS"
        );
    }

    #[test]
    fn cont1249_covered_suffix_debt_retires_exact_prefix() {
        let cap = kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114;
        let rev = RevisionId::new;
        let sem =
            kernel_types::SemanticRevision::new(SchemaRevisionId::new(1), SemanticEnvId::new(1));
        let mut replay = OrderedQueryLeaseReplay1107 {
            anchor: rev(1),
            graph: Arc::new(OrderedQueryLeaseGraph1112 {
                cursor: rev(1),
                semantic: sem,
                dependencies: Arc::new(BTreeSet::new()),
                graphs: PersistentOrdMap::default(),
            }),
            steps: ReplayMap1257::default(),
            work_used: 0,
            covered_pending1249: 0,
            physical_debt1114: None,
        };
        let append = |prior: &OrderedQueryLeaseReplay1107, dst: u64, bytes: usize| {
            if bytes > prior.covered_left1249() {
                return None;
            }
            let graph = Arc::new(OrderedQueryLeaseGraph1112 {
                cursor: rev(dst),
                ..prior.graph.as_ref().clone()
            });
            let transition = Arc::new(OrderedQueryLeasePreview1107 {
                semantic: sem,
                effect: CarrierCommitEffect::new(prior.cursor(), rev(dst), Vec::new()),
                successor: Arc::clone(&graph),
                edits: PersistentOrdMap::default(),
                work: 1,
                covered_peak1249: bytes,
                retirement_headroom1256: OrderedQueryLeaseReplay1107::retirement_headroom1256(0)
                    .unwrap(),
                capture_bytes1250: 0,
                page_spans1114: Vec::new_in(cfmd_allocator::MetadataAllocation),
                _covered_reservation1252: None,
            });
            let (steps, old) = prior.steps.clone().into_insert1085(
                rev(dst),
                OrderedQueryLeaseStep1107 {
                    id: None,
                    preview: Arc::clone(&transition),
                },
            );
            assert!(old.is_none());
            let successor = OrderedQueryLeaseReplay1107 {
                graph,
                steps,
                work_used: prior.work_used + 1,
                covered_pending1249: prior.covered_pending1249 + bytes,
                physical_debt1114: prior.physical_debt1114.clone(),
                anchor: prior.anchor,
            };
            let mut prepared = PreparedOrderedQueryReplay1254 {
                predecessor: prior.clone(),
                transition,
                successor: Some(successor),
            };
            Some(
                prepared
                    .bind_id1254(prior, kernel_change::RevisionEffectId(dst.into()))
                    .unwrap(),
            )
        };
        replay = append(&replay, 2, cap / 2).unwrap();
        assert_eq!(replay.covered_left1249(), cap / 2);
        let pinned = replay.clone();
        assert!(append(&replay, 3, cap / 2 + 1).is_none());
        replay = append(&replay, 3, cap / 2).unwrap();
        assert_eq!(replay.covered_left1249(), 0);
        assert!(append(&replay, 4, 1).is_none());
        assert!(replay.retire_prefix1112(rev(4)).is_none());
        let retired = replay.retire_prefix1112(rev(2)).unwrap();
        assert_eq!(retired.len(), 1);
        assert_eq!(replay.covered_left1249(), cap / 2);
        assert_eq!(pinned.cursor(), rev(2));
        assert_eq!(pinned.covered_left1249(), cap / 2);
        replay = append(&replay, 4, cap / 2).unwrap();
        assert_eq!(replay.covered_left1249(), 0);
        assert_eq!(replay.work_used(), 2);
        let retired = replay.retire_prefix1112(rev(4)).unwrap();
        assert_eq!(retired.len(), 2);
        assert_eq!(replay.covered_left1249(), cap);
        assert_eq!(replay.work_used(), 0);
        eprintln!(
            "CONT1249_COVERED_SUFFIX cap={cap} exact=true one_short=true pinned=true refund=true PASS"
        );
    }

    #[test]
    fn cont1254_replay_page_boundaries_and_retirement() {
        let cap = kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114;
        let rev = RevisionId::new;
        let sem =
            kernel_types::SemanticRevision::new(SchemaRevisionId::new(1), SemanticEnvId::new(1));
        let pool = Arc::new(kernel_query::CoveredPreviewBudget1252::new(cap));
        let registry = SemanticRegistry::default();
        let mut replay = OrderedQueryLeaseReplay1107 {
            anchor: rev(1),
            graph: Arc::new(OrderedQueryLeaseGraph1112 {
                cursor: rev(1),
                semantic: sem,
                dependencies: Arc::new(BTreeSet::new()),
                graphs: PersistentOrdMap::default(),
            }),
            steps: ReplayMap1257::default(),
            work_used: 0,
            covered_pending1249: 0,
            physical_debt1114: None,
        };
        let mut first_half = 0;
        let mut boundary_pin = None;
        for dst in 2..=257u64 {
            let effect = CarrierCommitEffect::new(rev(dst - 1), rev(dst), Vec::new());
            let old = replay.clone();
            let mut next = replay
                .preview_effect(
                    &effect,
                    &registry,
                    65536,
                    replay.covered_left1249(),
                    Arc::clone(&pool),
                )
                .unwrap();
            let peak = next.transition.covered_peak1249;
            replay = next
                .bind_id1254(&replay, kernel_change::RevisionEffectId(u128::from(dst)))
                .unwrap();
            drop(next);
            assert_eq!(old.cursor(), rev(dst - 1));
            assert_eq!(old.steps.len(), dst as usize - 2);
            assert_eq!(
                replay.steps.get(&rev(dst)).unwrap().id,
                Some(kernel_change::RevisionEffectId(u128::from(dst)))
            );
            assert_eq!(pool.reserved(), replay.covered_used1250());
            if dst <= 129 {
                first_half += peak;
            }
            if dst == 129 {
                boundary_pin = Some(replay.clone());
            }
        }
        assert!(replay.steps.structural_node_count() > 1);
        let total = replay.covered_used1250();
        assert_eq!(replay.steps.len(), 256);
        let retired = replay.retire_prefix1112(rev(129)).unwrap();
        assert_eq!(retired.len(), 128);
        assert_eq!(replay.steps.len(), 128);
        assert_eq!(replay.covered_used1250(), total - first_half);
        assert_eq!(pool.reserved(), total);
        assert!(replay.steps.keys().copied().eq((130..=257).map(rev)));
        drop(retired);
        assert_eq!(pool.reserved(), total);
        drop(boundary_pin);
        let retained = pool.reserved().checked_sub(total - first_half).unwrap();
        assert!(retained > 0);
        let retired = replay.retire_prefix1112(rev(257)).unwrap();
        assert_eq!(retired.len(), 128);
        assert_eq!(pool.reserved(), total - first_half + retained);
        drop(retired);
        assert_eq!(pool.reserved(), 0);
        assert_eq!(replay.covered_used1250(), 0);
        assert!(replay.steps.is_empty());
        println!(
            "CONT1254_REPLAY_PAGES records=256 retired=128+128 total={total} prefix={first_half} retained={retained} private_binding=true pinned_refund=true released=true PASS"
        );
    }

    #[test]
    fn cont1241_migration_query_workspace_uses_physical_byte_ceiling() {
        let size = std::mem::size_of::<ScanOccurrenceChange1105>();
        let limit = kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114;
        let mut work = migration_query_work1241(1_048_576);
        assert!(matches!(
            work.capture_changes1241(limit / size + 1),
            Err(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)
        ));
        assert_eq!(work.used(), 0);
        assert_eq!(work.covered_scratch_peak1241(), 0);
        let changes = work.capture_changes1241(limit / size).unwrap();
        assert!(changes.capacity() >= limit / size);
        assert_eq!(work.covered_scratch_peak1241(), limit / size * size);
        assert!(matches!(
            work.capture_row1241(&vec![
                Value::I64(0);
                size / std::mem::size_of::<Value>() + 1
            ]),
            Err(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)
        ));
        assert_eq!(work.used(), 0);
    }

    #[test]
    fn cont1243_building_capture_layout_matches_replay() {
        let cap = kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114;
        let widths = [31usize, 17, 0];
        let expected = kernel_query::OccurrenceWork1105::source_capture_layout1243(
            widths[..2].iter().copied(),
        )
        .unwrap()
            + kernel_query::OccurrenceWork1105::source_capture_layout1243([widths[2]]).unwrap();
        let mut work = migration_query_work1241(65536);
        let changes = work.capture_changes1241(2).unwrap();
        let a = work.capture_row1241(&vec![Value::Unit; 31]).unwrap();
        let b = work.capture_row1241(&vec![Value::Unit; 17]).unwrap();
        let c = work.capture_row1241(&[]).unwrap();
        assert_eq!(work.covered_scratch_peak1241(), expected);
        drop((changes, a, b, c));
        let width = 1024;
        let bytes = kernel_query::OccurrenceWork1105::source_capture_layout1243([width]).unwrap();
        assert!((cap / bytes) * bytes <= cap);
        assert!((cap / bytes + 1) * bytes > cap);
        assert!(
            kernel_query::OccurrenceWork1105::source_capture_layout1243([usize::MAX]).is_none()
        );
    }

    #[test]
    fn cont1253_graph_successor_exact_admission() {
        let sid = SemanticId::new;
        let rev = RevisionId::new;
        let (l, r, a, b, c, eq) = (
            sid(1253001),
            sid(1253002),
            sid(1253003),
            sid(1253004),
            sid(1253005),
            sid(1253006),
        );
        let mut registry = SemanticRegistry::default();
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(1253007));
        env.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        let mut schema = Schema::new(SchemaRevisionId::new(1253008));
        for id in [l, r, a, b, c] {
            schema
                .define_relation(RelationDef {
                    id,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq; 2],
                    },
                })
                .unwrap();
        }
        let ctx = SemanticContext {
            schema,
            environment: env,
        };
        let row = |k, v| vec![Value::I64(k), Value::I64(v)];
        let handle = |slot| StableRowHandle {
            slot,
            generation: 0,
        };
        let input = BTreeMap::from([
            (l, vec![(handle(0), row(1, 11))]),
            (r, vec![(handle(0), row(2, 22))]),
        ]);
        let union = RelExpr::Union {
            left: Box::new(RelExpr::Scan(l)),
            right: Box::new(RelExpr::Scan(r)),
        };
        let scan = RelExpr::Scan(r);
        let build = |expr: &RelExpr| {
            OrderedOccurrenceGraph1105::build(
                Arc::new(RelDifferentialProgram::compile(expr, &ctx, &registry).unwrap()),
                &input,
                &registry,
                &mut OccurrenceWork1105::new(100000),
            )
            .unwrap()
            .unwrap()
        };
        let union_graph = build(&union);
        let unaffected = build(&scan);
        let mut graphs = PersistentOrdMap::default();
        let both = Arc::new(BTreeSet::from([l, r]));
        let right = Arc::new(BTreeSet::from([r]));
        for (relation, expr, graph, deps) in [
            (a, &union, &union_graph, &both),
            (b, &union, &union_graph, &both),
            (c, &scan, &unaffected, &right),
        ] {
            let ty = expr.typecheck(&ctx, &registry).unwrap();
            let rows = graph
                .occurrences()
                .map(|e| e.row.as_ref().clone())
                .collect::<Vec<_>>();
            let witness =
                RelationBaseWitness::build(rev(1), relation, &rows, ty.clone(), &ctx, &registry)
                    .unwrap()
                    .bind_private_graph_order1106(
                        graph
                            .placed_occurrences1106()
                            .map(|(h, e)| (h, e.order.clone())),
                    )
                    .unwrap();
            let leaf = DirectRelationSetRoot::install_migration_leaf1097(
                relation,
                LayoutBinding::RECOVERY_ROW_STORE,
                kernel_durability::DurableRelationLayoutKind::RowStore,
                ty.columns.len(),
                rows,
                witness,
            )
            .unwrap();
            let placement = OrderedPhysicalPlacement1114::initial(&leaf, graph).unwrap();
            graphs.insert(relation, (Arc::clone(deps), graph.clone(), placement));
        }
        let prior = Arc::new(OrderedQueryLeaseGraph1112 {
            cursor: rev(1),
            semantic: ctx.revision(),
            dependencies: both,
            graphs,
        });
        let effect = CarrierCommitEffect::new(
            rev(1),
            rev(2),
            vec![CarrierMutation::Create {
                new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    l,
                    Arc::new(row(3, 33)),
                    rev(2),
                    handle(1),
                    Arc::from([]),
                )),
            }],
        );
        let cap = kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114;
        let pool = Arc::new(kernel_query::CoveredPreviewBudget1252::new(cap));
        let mut replay = OrderedQueryLeaseReplay1107 {
            anchor: rev(1),
            graph: Arc::clone(&prior),
            steps: ReplayMap1257::default(),
            work_used: 0,
            covered_pending1249: 0,
            physical_debt1114: None,
        };
        let prepared = replay
            .preview_effect(&effect, &registry, 65536, cap, Arc::clone(&pool))
            .unwrap();
        let first = &prepared.transition;
        let peak = first.covered_peak1249;
        assert!(peak > first.capture_bytes1250);
        let (da, _) = first.edits.get(&a).unwrap();
        let (db, _) = first.edits.get(&b).unwrap();
        assert!(Arc::ptr_eq(da, db));
        assert_eq!(da.len(), 1);
        assert!(first.edits.get(&c).is_none());
        let (_, next_a, _) = first.successor.graphs.get(&a).unwrap();
        let (_, next_b, _) = first.successor.graphs.get(&b).unwrap();
        let (_, next_c, _) = first.successor.graphs.get(&c).unwrap();
        assert_eq!(next_a.len(), 3);
        assert!(next_a.shares_state1231(next_b));
        assert!(next_c.shares_state1231(&unaffected));
        let expected = union_graph
            .advance(
                &PersistentOrdMap::from_iter([(
                    l,
                    vec![ScanOccurrenceChange1105 {
                        handle: handle(1),
                        before: None,
                        after: Some(row(3, 33)),
                    }],
                )]),
                &registry,
                &mut OccurrenceWork1105::new(65536),
            )
            .unwrap();
        assert_eq!(da.as_ref(), &expected.1);
        assert_eq!(
            next_a.placed_occurrences1106().collect::<Vec<_>>(),
            expected.0.placed_occurrences1106().collect::<Vec<_>>()
        );
        assert_eq!(pool.reserved(), peak);
        drop(prepared);
        assert_eq!(pool.reserved(), 0);
        assert!(matches!(
            replay.preview_effect(&effect, &registry, 65536, peak - 1, Arc::clone(&pool)),
            Err(PhysicalExecutionError::Query(
                kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105
            ))
        ));
        assert_eq!(pool.reserved(), 0);
        assert_eq!(prior.cursor(), rev(1));
        assert!(
            prior
                .graphs
                .get(&a)
                .unwrap()
                .1
                .shares_state1231(&union_graph)
        );
        let short = Arc::new(kernel_query::CoveredPreviewBudget1252::new(peak - 1));
        assert!(matches!(
            replay.preview_effect(&effect, &registry, 65536, cap, Arc::clone(&short)),
            Err(PhysicalExecutionError::Query(
                kernel_query::RelQueryError::OccurrenceSharedBudgetBusy1252
            ))
        ));
        assert_eq!(short.reserved(), 0);
        let mut exact = replay
            .preview_effect(&effect, &registry, 65536, peak, Arc::clone(&pool))
            .unwrap();
        assert_eq!(exact.transition.covered_peak1249, peak);
        let successor = Arc::clone(&exact.transition.successor);
        let expected_log = exact
            .successor
            .as_ref()
            .unwrap()
            .steps
            .structural_node_count();
        let debt = Arc::clone(
            exact
                .successor
                .as_ref()
                .unwrap()
                .physical_debt1114
                .as_ref()
                .unwrap(),
        );
        replay = exact
            .bind_id1254(&replay, kernel_change::RevisionEffectId(1253u64.into()))
            .unwrap();
        drop(exact);
        assert!(Arc::ptr_eq(&successor, &replay.graph_pin1112()));
        assert!(Arc::ptr_eq(
            &debt,
            replay.physical_debt1114.as_ref().unwrap()
        ));
        assert_eq!(replay.steps.structural_node_count(), expected_log);
        assert_eq!(prior.cursor(), rev(1));
        assert_eq!(replay.cursor(), rev(2));
        assert_eq!(pool.reserved(), peak);
        assert!(replay.physical_debt_totals1114().0 > 0);
        // Form a real successor against the outstanding first record. A
        // synchronized refund leaves the graph unchanged, but invalidates
        // the prepared log and per-page debt successor.
        let effect2 = CarrierCommitEffect::new(
            rev(2),
            rev(3),
            vec![CarrierMutation::Create {
                new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                    l,
                    Arc::new(row(4, 44)),
                    rev(3),
                    handle(2),
                    Arc::from([]),
                )),
            }],
        );
        let mut stale = replay
            .preview_effect(
                &effect2,
                &registry,
                65536,
                replay.covered_left1249(),
                Arc::clone(&pool),
            )
            .unwrap();
        let stale_peak = stale.transition.covered_peak1249;
        let pinned = replay.clone();
        let retired = replay.retire_prefix1112(rev(2)).unwrap();
        assert_eq!(retired.len(), 1);
        assert!(Arc::ptr_eq(&successor, &replay.graph_pin1112()));
        assert_eq!(replay.physical_debt_totals1114(), (0, 0, 0));
        assert!(!replay.same_cut1254(&pinned));
        assert!(matches!(
            stale.bind_id1254(&replay, kernel_change::RevisionEffectId(1254u64.into())),
            Err(PhysicalExecutionError::StalePreparedTransition)
        ));
        assert_eq!(pool.reserved(), peak + stale_peak);
        drop(retired);
        drop(pinned);
        drop(stale);
        let metadata = kernel_query::RetirementBackingLoan1257::metadata_layout1257(0).unwrap();
        let debt_only = debt.backing_layout1258();
        // Exactly one new 2-cell Scan row is live per acknowledged append.
        // Each Bag Union branch and shared target references that same row.
        let row_only = plan_arc_layout1253::<(
            Vec<kernel_model::Value>,
            kernel_query::ReplayHeaderCharge1257,
        )>()
        .unwrap()
            + plan_layout1253::<kernel_model::Value>(2).unwrap();
        let provenance = plan_arc_layout1253::<(
            kernel_query::Derivation1105,
            kernel_query::ReplayHeaderCharge1257,
        )>()
        .unwrap();
        let order = plan_arc_layout1253::<(
            kernel_query::OccurrenceOrder1105,
            (usize, usize),
            kernel_query::ReplayHeaderCharge1257,
        )>()
        .unwrap();
        let count_row = row_only + metadata + 2 * (provenance + order);
        let old_index_layout = successor
            .graphs
            .get(&a)
            .unwrap()
            .1
            .changed_single_leaf_graph_layout1282(&union_graph)
            .unwrap();
        assert!(old_index_layout > 0); // changed graph state and Output; alias B shares.
        let first_retained = count_row + old_index_layout;
        assert_eq!(Arc::strong_count(&debt), 1);
        assert_eq!(pool.reserved(), debt_only + first_retained);
        drop(debt);
        assert_eq!(pool.reserved(), first_retained);
        println!(
            "CONT1260_DEBT_AND_ROW_PIN old_debt={debt_only} row_with_fund={count_row} retained_output={old_index_layout} debt_release_exact=true PASS"
        );
        let mut fresh = replay
            .preview_effect(&effect2, &registry, 65536, cap, Arc::clone(&pool))
            .unwrap();
        let new_peak = fresh.transition.covered_peak1249;
        replay = fresh
            .bind_id1254(&replay, kernel_change::RevisionEffectId(1254u64.into()))
            .unwrap();
        drop(fresh);
        assert_eq!(replay.steps.len(), 1);
        assert_eq!(replay.anchor, rev(2));
        assert!(replay.physical_debt_totals1114().0 > 0);
        let retired = replay.retire_prefix1112(rev(3)).unwrap();
        assert_eq!(pool.reserved(), new_peak + first_retained);
        drop(retired);
        let second_index_layout = replay
            .graph
            .graphs
            .get(&a)
            .unwrap()
            .1
            .changed_single_leaf_graph_layout1282(&successor.graphs.get(&a).unwrap().1)
            .unwrap();
        assert_eq!(
            pool.reserved(),
            first_retained + count_row + second_index_layout
        );
        assert_eq!(replay.graph.graphs.get(&a).unwrap().1.len(), 4);
        assert_eq!(replay.physical_debt_totals1114(), (0, 0, 0));
        let create = |dst: u64| {
            CarrierCommitEffect::new(
                rev(dst - 1),
                rev(dst),
                vec![CarrierMutation::Create {
                    new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        l,
                        Arc::new(row(dst as i64, dst as i64)),
                        rev(dst),
                        handle(dst as usize - 1),
                        Arc::from([]),
                    )),
                }],
            )
        };
        for dst in 4..=5 {
            let mut next = replay
                .preview_effect(
                    &create(dst),
                    &registry,
                    65536,
                    replay.covered_left1249(),
                    Arc::clone(&pool),
                )
                .unwrap();
            replay = next
                .bind_id1254(&replay, kernel_change::RevisionEffectId(dst.into()))
                .unwrap();
        }
        let old_cut = replay.clone();
        let mut stale = replay
            .preview_effect(
                &create(6),
                &registry,
                65536,
                replay.covered_left1249(),
                Arc::clone(&pool),
            )
            .unwrap();
        let mut pressure = OccurrenceWork1105::new(1)
            .with_covered_scratch_limit1241(cap)
            .with_shared_preview_budget1252(Arc::clone(&pool));
        let pressure_bytes = cap - pool.reserved();
        pressure.reserve_plan_layout1253(pressure_bytes).unwrap();
        assert_eq!(pool.reserved(), cap);
        let headroom = replay.steps[&rev(4)].preview.retirement_headroom1256;
        let cancelled = replay.prepare_prefix1256(rev(4)).unwrap().unwrap();
        drop(cancelled);
        assert_eq!(pool.reserved(), cap);
        let candidate = replay.prepare_prefix1256(rev(4)).unwrap().unwrap();
        let requested = candidate.requested;
        assert!(requested <= headroom && requested > 0);
        assert_eq!(pool.reserved(), cap);
        let mut independent = OrderedPhysicalDebt1114::default();
        for (&dst, step) in replay.steps.iter().skip(1) {
            independent = independent
                .reserve(
                    dst,
                    &step.preview.page_spans1114,
                    &mut OccurrenceWork1105::new(65536),
                )
                .unwrap()
                .unwrap();
        }
        let retired = candidate.publish(&mut replay);
        assert_eq!(replay.cursor(), rev(5));
        assert_eq!(replay.anchor, rev(4));
        assert_eq!(replay.steps.len(), 1);
        assert_eq!(replay.physical_debt_totals1114(), independent.totals());
        assert_eq!(old_cut.steps.len(), 2);
        assert!(matches!(
            stale.bind_id1254(&replay, kernel_change::RevisionEffectId(6)),
            Err(PhysicalExecutionError::StalePreparedTransition)
        ));
        assert_eq!(pool.reserved(), cap);
        drop(retired);
        drop(old_cut);
        drop(stale);
        let retained = pool
            .reserved()
            .checked_sub(pressure_bytes + replay.covered_used1250())
            .unwrap();
        assert!(retained > 0);
        drop(pressure);
        drop(replay.retire_prefix1112(rev(5)).unwrap());
        let newest_index_layout = replay
            .graph
            .graphs
            .get(&a)
            .unwrap()
            .1
            .changed_single_leaf_graph_layout1282(&successor.graphs.get(&a).unwrap().1)
            .unwrap();
        assert_eq!(
            pool.reserved(),
            first_retained + 3 * count_row + newest_index_layout
        );
        drop(replay);
        assert_eq!(
            pool.reserved(),
            first_retained,
            "only the explicit first graph pin survives"
        );
        drop(successor);
        assert_eq!(pool.reserved(), 0);
        println!(
            "CONT1256_RETIRE_EXACT_CAP cap={cap} escrow={headroom} requested={requested} retained={retained} stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS"
        );
        println!(
            "CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak={peak} stale_peak={stale_peak} fresh_peak={new_peak} released=true PASS"
        );
        println!(
            "CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak={peak} shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS"
        );
    }

    #[test]
    fn cont1262_cold_fifo_exact_image_rejects_wrong_rows() {
        use kernel_durability::{
            DurablePhysicalArtifactSpec as Recipe, DurableRelationLayoutKind as Kind,
        };
        use kernel_transport::{MigrationRelationRewrite, RelationRewrite, SchemaMigrationProgram};
        let (source_rel, target_rel, eq) =
            (SemanticId::new(1), SemanticId::new(2), SemanticId::new(3));
        let mut registry = SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::TextExact),
        );
        let context = |revision, relation| {
            let mut schema = Schema::new(SchemaRevisionId::new(revision));
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
            SemanticContext {
                schema,
                environment: environment.clone(),
            }
        };
        let source_context = context(1, source_rel);
        let target_context = context(2, target_rel);
        let text = |c: char| vec![Value::Text(c.to_string().repeat(300 * 1024).into())];
        let rows = vec![text('a'), text('a'), vec![Value::Text("tail".into())]];
        let ty = RelExpr::Scan(source_rel)
            .typecheck(&source_context, &registry)
            .unwrap();
        let r1 = RevisionId::new(1);
        let r2 = RevisionId::new(2);
        let source = DirectRelationSetRoot::assemble([DirectRelationRoot::install(
            r1,
            source_rel,
            &rows,
            ty,
            &source_context,
            &registry,
        )
        .unwrap()])
        .unwrap();
        let transport = SchemaMigrationProgram::new(
            target_context.clone(),
            vec![],
            vec![MigrationRelationRewrite::Query(RelationRewrite {
                target_relation: target_rel,
                transform: RelExpr::Union {
                    left: Box::new(RelExpr::Scan(source_rel)),
                    right: Box::new(RelExpr::Scan(source_rel)),
                },
            })],
        )
        .verify(&source_context, &registry)
        .unwrap();
        let mut expected = rows.clone();
        expected.extend(rows);
        for kind in [Kind::RowStore, Kind::ValueColumnar, Kind::TypedColumnar] {
            let recipes = [Recipe::RelationLayout {
                relation: target_rel,
                layout_id: 99,
                kind,
            }];
            let (images, admitted) = DirectRelationSetRoot::issue_verified_migration_images617(
                &source, r2, &transport, &recipes, &registry,
            )
            .unwrap();
            let recover = |imgs: &[_]| {
                DirectRelationSetRoot::recover_source_native_migration393(
                    &source,
                    r2,
                    &target_context,
                    &recipes,
                    imgs,
                    &registry,
                    &transport,
                )
            };
            let restored = recover(&images).unwrap();
            let restored = restored.relation(target_rel).unwrap();
            let exact = admitted.relation(target_rel).unwrap();
            assert_eq!(
                restored
                    .ordered()
                    .unwrap()
                    .into_iter()
                    .map(|(_, r)| r)
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(restored.occurrence(), exact.occurrence());
            let raw = ChunkAuthority62::recover_native_image1032(&images[0].bytes).unwrap();
            let order = raw.ordered().unwrap();
            let wrong_value = raw
                .replace_live_rows644(&[(order[0].0, text('b'))])
                .unwrap();
            let wrong_order = raw
                .reorder_private_graph1106(&[(order[2].0, None)])
                .unwrap();
            for wrong in [wrong_value, wrong_order] {
                let mut candidate = images.clone();
                candidate[0].bytes = wrong.encode_checkpoint_frames1032().unwrap();
                // Framing and checksums are valid; source-native raw FIFO
                // admission itself must reject the semantic corruption.
                assert!(ChunkAuthority62::recover_native_image1032(&candidate[0].bytes).is_ok());
                assert!(
                    matches!(recover(&candidate),Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id)) if id==target_rel)
                );
            }
            let mut wrong_frontier = images.clone();
            wrong_frontier[0].next_occurrence_slot += 1;
            assert!(
                matches!(recover(&wrong_frontier),Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(id)) if id==target_rel)
            );
            println!(
                "CONT1262_COLD_FIFO_ORACLE kind={kind:?} rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS"
            );
        }
    }

    #[test]
    fn cont1106_private_graph_stable_placement_and_cold_fifo() {
        let l = SemanticId::new(1106001);
        let r = SemanticId::new(1106002);
        let out = SemanticId::new(1106003);
        let eq = SemanticId::new(1106004);
        let ord = SemanticId::new(1106005);
        let mut registry = SemanticRegistry::default();
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(1106006));
        env.pin_module(
            eq,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        env.pin_module(ord, registry.install_ordering(OrderingModule::I64Ascending));
        let mut schema = Schema::new(SchemaRevisionId::new(1106007));
        for id in [l, r, out] {
            schema
                .define_relation(RelationDef {
                    id,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq; 2],
                    },
                })
                .unwrap();
        }
        let ctx = SemanticContext {
            schema,
            environment: env,
        };
        let scan = |id| Box::new(RelExpr::Scan(id));
        let union = RelExpr::Union {
            left: scan(l),
            right: scan(r),
        };
        let join = RelExpr::JoinEq {
            left: scan(l),
            right: scan(r),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let exprs = [
            union.clone(),
            join.clone(),
            RelExpr::Difference {
                left: scan(l),
                right: scan(r),
            },
            RelExpr::AntiJoin {
                left: scan(l),
                right: scan(r),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            },
            RelExpr::Distinct {
                input: Box::new(union.clone()),
                column_equivalences: vec![eq; 2],
            },
            RelExpr::Group {
                input: Box::new(join),
                group_columns: vec![0],
                group_equivalences: vec![eq],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            },
            RelExpr::TopKWithTies {
                input: Box::new(union),
                column: 1,
                ordering: ord,
                direction: OrderDirection::Descending,
                k: 3,
            },
        ];
        let h = |slot| StableRowHandle {
            slot,
            generation: 0,
        };
        let row = |k, v| vec![Value::I64(k), Value::I64(v)];
        let mut moves = 0;
        let mut middle = 0;
        let mut removals = 0;
        let mut transitions = 0;
        let mut window_publications = 0;
        let mut window_barriers = 0;
        let mut native_pages = 0;
        let mut window_pages = 0;
        for expr in exprs {
            // Deliberately nonmonotone input handles: raw evaluator order is
            // the reader's logical order, not a sort by stable identity.
            let mut inputs = BTreeMap::from([
                (
                    l,
                    vec![(h(9), row(1, 11)), (h(2), row(2, 22)), (h(5), row(1, 11))],
                ),
                (
                    r,
                    vec![(h(7), row(1, 31)), (h(3), row(2, 22)), (h(1), row(3, 33))],
                ),
            ]);
            let ty = expr.typecheck(&ctx, &registry).unwrap();
            let program =
                Arc::new(RelDifferentialProgram::compile(&expr, &ctx, &registry).unwrap());
            let mut graph = OrderedOccurrenceGraph1105::build(
                program,
                &inputs,
                &registry,
                &mut OccurrenceWork1105::new(100000),
            )
            .unwrap()
            .unwrap();
            let rows = graph
                .occurrences()
                .map(|e| e.row.as_ref().clone())
                .collect::<Vec<_>>();
            let witness = RelationBaseWitness::build(
                RevisionId::new(1),
                out,
                &rows,
                ty.clone(),
                &ctx,
                &registry,
            )
            .unwrap()
            .bind_private_graph_order1106(
                graph
                    .placed_occurrences1106()
                    .map(|(h, e)| (h, e.order.clone())),
            )
            .unwrap();
            let mut leaf = DirectRelationSetRoot::install_migration_leaf1097(
                out,
                LayoutBinding::RECOVERY_ROW_STORE,
                kernel_durability::DurableRelationLayoutKind::RowStore,
                ty.columns.len(),
                rows,
                witness,
            )
            .unwrap();
            let oracle =
                |g: &OrderedOccurrenceGraph1105,
                 leaf: &Arc<DirectRelationRoot>,
                 inputs: &BTreeMap<SemanticId, Vec<(StableRowHandle, Row)>>| {
                    let mut model = FiniteModel::default();
                    for (rel, rows) in inputs {
                        model.relations.insert(
                            *rel,
                            rows.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>(),
                        );
                    }
                    let expected = expr.evaluate(&model, &ctx, &registry).unwrap().into_rows();
                    assert_eq!(
                        leaf.ordered()
                            .unwrap()
                            .into_iter()
                            .map(|(_, r)| r)
                            .collect::<Vec<_>>(),
                        expected,
                        "{expr:?}"
                    );
                    let handles = g
                        .placed_occurrences1106()
                        .map(|(h, _)| h)
                        .collect::<Vec<_>>();
                    assert_eq!(
                        leaf.occurrence().occurrence_handles_in_logical_order(),
                        handles
                    );
                    assert_eq!(
                        leaf.occurrence().next_occurrence_slot(),
                        g.placement_frontier1106()
                    );
                    for (rank, (h, e)) in g.placed_occurrences1106().enumerate() {
                        assert_eq!(leaf.occurrence().logical_position_of_handle(h), Some(rank));
                        assert_eq!(leaf.row(h).as_ref(), Some(e.row.as_ref()));
                        assert_eq!(
                            leaf.physical_id(h),
                            Some(PhysicalRowId {
                                slot: h.slot,
                                generation: h.generation
                            })
                        );
                    }
                    leaf.audit_source_leaf1056().unwrap();
                    // Cold order labels are independently recovered from certified
                    // physical FIFO and identity mapping, not graph/rank labels.
                    let rebuilt = RelationBaseWitness::build_with_occurrence_handles(
                        leaf.revision(),
                        out,
                        &expected,
                        &handles,
                        ty.clone(),
                        &ctx,
                        &registry,
                    )
                    .unwrap()
                    .admit_recovered_order1106(&handles)
                    .unwrap()
                    .restore_checkpoint_frontier1048(g.placement_frontier1106())
                    .unwrap();
                    assert_eq!(leaf.occurrence(), &rebuilt);
                    let bytes = leaf.checkpoint_physical_image1032().unwrap();
                    let cold = DirectRelationRoot::recover_durable_image190(
                        &rebuilt,
                        leaf.layout(),
                        leaf.durable_layout_kind176(),
                        &bytes,
                        &ctx,
                        &registry,
                    )
                    .unwrap();
                    assert_eq!(cold.ordered().unwrap(), leaf.ordered().unwrap());
                    DirectRelationRoot::recover_checkpoint121(
                        leaf.checkpoint121(),
                        &rebuilt,
                        &ctx,
                        &registry,
                    )
                    .unwrap();
                    if handles.len() > 1 {
                        let mut wrong = handles.clone();
                        wrong.swap(0, 1);
                        let wrong = rebuilt.clone().admit_recovered_order1106(&wrong).unwrap();
                        assert!(
                            DirectRelationRoot::recover_checkpoint121(
                                leaf.checkpoint121(),
                                &wrong,
                                &ctx,
                                &registry
                            )
                            .is_err()
                        );
                    }
                };
            oracle(&graph, &leaf, &inputs);
            let mut placement1114 = OrderedPhysicalPlacement1114::initial(&leaf, &graph).unwrap();
            let mut batched = leaf.clone();
            let mut window = PrivatePlacementWindow1112::new(&graph);
            let mut placement_work = OccurrenceWork1105::new(100000);
            let mut span_window = PageSpans1114::new_in(cfmd_allocator::MetadataAllocation);
            let mut seed = 33u64;
            let mut frontier = 20;
            for step in 0..30 {
                let prior = graph.clone();
                let previous = leaf.clone();
                let previous_inputs = inputs.clone();
                let mut changes = PersistentOrdMap::default();
                for rel in [l, r] {
                    let entries = inputs.get_mut(&rel).unwrap();
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let action = seed % 3;
                    let next = row(((seed >> 12) % 3 + 1) as i64, ((seed >> 20) % 8) as i64);
                    let edit = if entries.is_empty() || action == 0 {
                        let id = h(frontier);
                        frontier += 1;
                        entries.push((id, next.clone()));
                        ScanOccurrenceChange1105 {
                            handle: id,
                            before: None,
                            after: Some(next),
                        }
                    } else {
                        let rank = (seed >> 8) as usize % entries.len();
                        let (id, before) = entries[rank].clone();
                        if action == 1 {
                            entries.remove(rank);
                            ScanOccurrenceChange1105 {
                                handle: id,
                                before: Some(before),
                                after: None,
                            }
                        } else {
                            entries[rank].1 = next.clone();
                            ScanOccurrenceChange1105 {
                                handle: id,
                                before: Some(before),
                                after: Some(next),
                            }
                        }
                    };
                    changes.insert(rel, vec![edit]);
                }
                let (next, delta) = graph
                    .advance(&changes, &registry, &mut OccurrenceWork1105::new(100000))
                    .unwrap();
                for edit in &delta {
                    match (&edit.before, &edit.after) {
                        (Some(a), Some(b)) => {
                            assert_eq!(
                                graph.placed_handle1106(&a.identity),
                                next.placed_handle1106(&b.identity)
                            );
                            if a.order != b.order {
                                moves += 1;
                            }
                        }
                        (Some(a), None) => {
                            assert!(next.placed_handle1106(&a.identity).is_none());
                            removals += 1;
                        }
                        (None, Some(b)) => {
                            let id = next.placed_handle1106(&b.identity).unwrap();
                            assert!(id.slot >= graph.placement_frontier1106());
                            if next.rank(&b.identity).unwrap() < graph.len() {
                                middle += 1;
                            }
                        }
                        _ => panic!(),
                    }
                }
                if window.needs_barrier(&delta) {
                    let (next_leaf, _, _) = window
                        .finish(
                            &batched,
                            &graph,
                            RevisionId::new(step + 1),
                            &mut placement_work,
                            &registry,
                        )
                        .unwrap();
                    window_pages += physical_debt1114::assert_page_spans1114(
                        out,
                        &batched,
                        &next_leaf,
                        &span_window,
                    );
                    span_window.clear();
                    batched = next_leaf;
                    oracle(&graph, &batched, &previous_inputs);
                    window_publications += 1;
                    window_barriers += 1;
                }
                window
                    .push(&graph, &next, &delta, &mut placement_work)
                    .unwrap();
                let (successor, _) = leaf
                    .advance_private_graph1106(RevisionId::new(step + 2), &graph, &next, &delta)
                    .unwrap();
                let (next_placement, spans) = placement1114
                    .preview(
                        out,
                        &graph,
                        &next,
                        &delta,
                        &mut OccurrenceWork1105::new(100000),
                    )
                    .unwrap();
                native_pages +=
                    physical_debt1114::assert_page_spans1114(out, &leaf, &successor, &spans);
                physical_debt1114::merge_page_spans1114(&mut span_window, &spans);
                next_placement.assert_payloads1114(&successor, &next);
                placement1114 = next_placement;
                leaf = successor;
                graph = next;
                oracle(&graph, &leaf, &inputs);
                oracle(&prior, &previous, &previous_inputs);
                transitions += 1;
                if step % 7 == 6 || step == 29 {
                    let (next_leaf, _, _) = window
                        .finish(
                            &batched,
                            &graph,
                            RevisionId::new(step + 2),
                            &mut placement_work,
                            &registry,
                        )
                        .unwrap();
                    window_pages += physical_debt1114::assert_page_spans1114(
                        out,
                        &batched,
                        &next_leaf,
                        &span_window,
                    );
                    span_window.clear();
                    batched = next_leaf;
                    oracle(&graph, &batched, &inputs);
                    window_publications += 1;
                    assert_eq!(batched.occurrence(), leaf.occurrence());
                    assert_eq!(batched.ordered().unwrap(), leaf.ordered().unwrap());
                    assert_eq!(batched.physical.free_len120(), leaf.physical.free_len120());
                    for i in 0..batched.physical.free_len120() {
                        match (
                            batched.physical.free_page_bytes120(i).unwrap(),
                            leaf.physical.free_page_bytes120(i).unwrap(),
                        ) {
                            (None, None) => break,
                            (a, b) => assert_eq!(a, b, "free-stack page {i}"),
                        }
                    }
                }
            }
        }
        assert!(window_barriers > 0 && window_publications < transitions);
        assert!(native_pages > 0);
        println!(
            "CONT1114_PAGE_ORACLE transitions={transitions} native_pages={native_pages} window_pages={window_pages} PASS"
        );
        println!(
            "CONT1112_PLACEMENT_ORACLE transitions={transitions} windows={window_publications} barriers={window_barriers} PASS"
        );
        assert!(moves > 0 && middle > 0 && removals > 0);
        println!(
            "CONT1106_PRIVATE_PLACEMENT,transitions={transitions},middle={middle},moves={moves},removals={removals},PASS"
        );
    }
}
