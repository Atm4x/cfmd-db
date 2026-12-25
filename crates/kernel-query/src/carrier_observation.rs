use std::{collections::BTreeMap, sync::Arc};

use kernel_exact::ExactNatural;
use kernel_model::{CarrierOwner, FiniteModel, Value};
use kernel_persistent::PersistentOrdMap;
use kernel_semantics::{Carrier, CarrierCommitEffect, CarrierMutation};
use kernel_types::SemanticId;

use crate::factor_program::{
    CarrierFactorBridge, FactorProgram, PersistentFactorBlockerProjection,
};
use crate::{
    CanonicalRowKey, ExactDelta, ExactDeltaSink, OrderComparison, RelExpr, RelObservationForest,
    RelQueryError, RelType, RelationReadSource, RelationValue, Row, canonical_row_key,
    materialize_exact_delta_view,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservationRow {
    Carrier(Arc<Carrier>),
    Derived(Arc<Row>),
}

impl ObservationRow {
    pub fn row(&self) -> Result<&Row, RelQueryError> {
        match self {
            Self::Carrier(carrier) => carrier.relation_row().ok_or(RelQueryError::TypeMismatch),
            Self::Derived(row) => Ok(row.as_ref()),
        }
    }

    #[must_use]
    pub fn carrier(&self) -> Option<&Arc<Carrier>> {
        match self {
            Self::Carrier(carrier) => Some(carrier),
            Self::Derived(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierObservationEffect {
    pub inserted: Vec<ObservationRow>,
    pub removed: Vec<ObservationRow>,
    pub result_type: RelType,
}

impl CarrierObservationEffect {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inserted.is_empty() && self.removed.is_empty()
    }

    #[must_use]
    pub fn materialize_relation_delta(&self) -> Option<crate::RelationDelta> {
        let rows = |observations: &[ObservationRow]| -> Option<Vec<Row>> {
            observations
                .iter()
                .map(|observation| observation.row().ok().cloned())
                .collect()
        };
        Some(crate::RelationDelta {
            inserted: rows(&self.inserted)?,
            removed: rows(&self.removed)?,
            result_type: self.result_type.clone(),
        })
    }

    /// Consumes an observation effect at the RelationDelta delivery boundary.
    /// Derived rows are moved out of uniquely-owned Arcs instead of deep-cloned;
    /// Carrier rows remain shared authority and therefore materialize by clone.
    pub fn into_relation_delta(self) -> Option<crate::RelationDelta> {
        let rows = |observations: Vec<ObservationRow>| -> Option<Vec<Row>> {
            observations
                .into_iter()
                .map(|observation| match observation {
                    ObservationRow::Carrier(carrier) => carrier.relation_row().cloned(),
                    ObservationRow::Derived(row) => {
                        Some(Arc::try_unwrap(row).unwrap_or_else(|row| row.as_ref().clone()))
                    }
                })
                .collect()
        };
        Some(crate::RelationDelta {
            inserted: rows(self.inserted)?,
            removed: rows(self.removed)?,
            result_type: self.result_type,
        })
    }
}

/// Ordered physical B1 leaf occurrences and logical axes of an exact Bag product.
/// `aliases` includes every physical branch for admission; `role_sources` groups
/// branches into ordered logical axes, without distributing the output product.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyProductPlan1127 {
    pub aliases: Vec<(SemanticId, usize)>,
    /// Logical axes in left-major order. Each axis is a concatenation of leaf
    /// branches, with columns mapped from the physical source to axis columns.
    pub role_sources: Vec<Vec<ProductBranch1133>>,
    pub output_width: usize,
    pub left_output_columns: Vec<usize>,
    pub payload_projection: Option<PayloadProductProjection1130>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductBranch1133 {
    pub relation: SemanticId,
    pub columns: Vec<usize>,
    pub predicates: Vec<ProductBranchPredicate1133>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProductBranchPredicate1133 {
    EqualColumns(usize, usize),
    Constant(usize, i64, Option<OrderComparison>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadProductProjection1130 {
    pub columns: Vec<Vec<usize>>,
    pub output: Vec<(usize, usize)>,
    /// Equality constraints, including redundant, intra-role and cyclic edges.
    /// Coordinates index captured columns; empty means the common-key specialization.
    pub tree_edges: Vec<((usize, usize), (usize, usize))>,
    /// Local exact predicates, evaluated before the role enters the ordered product.
    /// None means equality; Some uses the certified I64Ascending ordering.
    pub predicates: Vec<(usize, usize, i64, Option<OrderComparison>)>,
    /// Empty for ordinary scan axes; otherwise the number of ordered branches
    /// in each logical axis. Branch ordinal qualifies the physical B1 handle.
    pub branch_counts: Vec<usize>,
    pub structural: Option<crate::StructuralProduct1134>,
}

/// Compiled Carrier-native observation program selected for one watch consumer.
///
/// This first production slice owns only stateless linear operators. Stateful
/// blocker/Γ/Factor producers are intentionally not guessed here; they will be
/// added as explicit producer variants selected by the workload compiler.
#[derive(Debug, Clone, PartialEq, Eq)]
enum WorkloadSelectedObservationProducer {
    Linear(RelExpr),
    KeyProduct1127(RelExpr),
    NativeSet1173(RelExpr),
    SharedGamma(GammaBinaryCountProducer),
    Blocker(Box<DirectBlockerProducer>),
    Factor(Box<CarrierFactorBridge>, Arc<RelExpr>),
}

pub(crate) fn visit_carrier_signed_rows1120(
    commit: &CarrierCommitEffect,
    visit: &mut dyn FnMut(SemanticId, bool, &[Value]) -> Result<(), RelQueryError>,
) -> Result<(), RelQueryError> {
    for mutation in commit.mutations() {
        let CarrierOwner::Relation(relation) = mutation.owner() else {
            continue;
        };
        if let Some(old) = mutation.previous() {
            visit(
                relation,
                false,
                old.relation_row().ok_or(RelQueryError::TypeMismatch)?,
            )?;
        }
        if let Some(new) = mutation.replacement() {
            visit(
                relation,
                true,
                new.relation_row().ok_or(RelQueryError::TypeMismatch)?,
            )?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DirectBlockerProducer {
    expression: Arc<RelExpr>,
    left_relation: SemanticId,
    right_relation: SemanticId,
    state: PersistentFactorBlockerProjection,
}

impl DirectBlockerProducer {
    fn from_selected1120(expression: &RelExpr, forest: &RelObservationForest) -> Option<Self> {
        let state = forest.selected_blocker1120(0)?;
        let (left, right) = match expression {
            RelExpr::Difference { left, right } | RelExpr::AntiJoin { left, right, .. } => {
                (left.as_ref(), right.as_ref())
            }
            _ => return None,
        };
        let (RelExpr::Scan(left_relation), RelExpr::Scan(right_relation)) = (left, right) else {
            return None;
        };
        Some(Self {
            expression: Arc::new(expression.clone()),
            left_relation: *left_relation,
            right_relation: *right_relation,
            state: state.clone(),
        })
    }

    fn plan_signed_rows1122(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        emit_effect: bool,
        visit: impl FnOnce(
            &mut dyn FnMut(SemanticId, bool, &[Value]) -> Result<(), RelQueryError>,
        ) -> Result<(), RelQueryError>,
    ) -> Result<
        crate::PlannedDeltaEffect<
            crate::factor_program::FactorBlockerProjectionPatch,
            ExactDelta<Row>,
        >,
        RelQueryError,
    > {
        let mut left = ExactDelta::default();
        let mut right = ExactDelta::default();
        visit(&mut |relation, insert, row| {
            let weight = kernel_exact::ExactInteger::from_i64(if insert { 1 } else { -1 });
            if relation == self.left_relation {
                left.push_exact(weight.clone(), row.to_vec());
            }
            if relation == self.right_relation {
                right.push_exact(weight, row.to_vec());
            }
            Ok(())
        })?;
        self.state
            .plan_exact_delta_views1122(&left, &right, context, registry, emit_effect)
    }

    fn observe(
        &mut self,
        commit: &CarrierCommitEffect,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<CarrierObservationEffect, RelQueryError> {
        let planned = self.plan_signed_rows1122(context, registry, true, |visit| {
            visit_carrier_signed_rows1120(commit, visit)
        })?;
        let result_type = self.state.result_type().clone();
        let delta = materialize_exact_delta_view(&planned.effect, result_type.clone())?;
        self.state.commit_patch(planned.patch);
        Ok(CarrierObservationEffect {
            inserted: delta
                .inserted
                .into_iter()
                .map(|row| ObservationRow::Derived(Arc::new(row)))
                .collect(),
            removed: delta
                .removed
                .into_iter()
                .map(|row| ObservationRow::Derived(Arc::new(row)))
                .collect(),
            result_type,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GammaCountBinding {
    relation: SemanticId,
    column: usize,
    counts: PersistentOrdMap<kernel_semantics::CanonicalEqKey, ExactNatural>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GammaCountLaw1120 {
    Join,
    AntiJoin,
}

impl GammaCountLaw1120 {
    fn bind(expression: &RelExpr) -> Option<(Self, SemanticId, [(SemanticId, usize); 2])> {
        let RelExpr::Group {
            input,
            group_columns,
            group_equivalences,
            aggregate: crate::AggregateSpec::Count { .. },
        } = expression
        else {
            return None;
        };
        if !group_columns.is_empty() || !group_equivalences.is_empty() {
            return None;
        }
        let (law, left, right, left_column, right_column, equivalence) = match input.as_ref() {
            RelExpr::JoinEq {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => (
                Self::Join,
                left,
                right,
                *left_column,
                *right_column,
                *equivalence,
            ),
            RelExpr::AntiJoin {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => (
                Self::AntiJoin,
                left,
                right,
                *left_column,
                *right_column,
                *equivalence,
            ),
            _ => return None,
        };
        let (RelExpr::Scan(left), RelExpr::Scan(right)) = (left.as_ref(), right.as_ref()) else {
            return None;
        };
        Some((
            law,
            equivalence,
            [(*left, left_column), (*right, right_column)],
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GammaBinaryCountProducer {
    law: GammaCountLaw1120,
    equivalence: SemanticId,
    bindings: [GammaCountBinding; 2],
    total: ExactNatural,
    result_type: RelType,
}

impl GammaBinaryCountProducer {
    fn build(
        expression: &RelExpr,
        source: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        let Some((law, equivalence, coordinates)) = GammaCountLaw1120::bind(expression) else {
            return Ok(None);
        };
        // Typecheck before building retained coordinates so the join equality and
        // aggregate result equivalences are validated by the canonical query contract.
        let result_type = expression.typecheck(context, registry)?;
        let build_binding =
            |relation: SemanticId, column: usize| -> Result<GammaCountBinding, RelQueryError> {
                let mut counts = BTreeMap::<kernel_semantics::CanonicalEqKey, ExactNatural>::new();
                source.visit_rows(relation, &mut |row| {
                    let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
                    let key = registry
                        .canonical_equivalence_key(context, equivalence, value)
                        .map_err(RelQueryError::from)?;
                    counts.entry(key).or_default().add_u128(1);
                    Ok(())
                })?;
                Ok(GammaCountBinding {
                    relation,
                    column,
                    counts: counts.into_iter().collect(),
                })
            };
        let bindings = [
            build_binding(coordinates[0].0, coordinates[0].1)?,
            build_binding(coordinates[1].0, coordinates[1].1)?,
        ];
        let total = Self::recompute_total(law, &bindings);
        Ok(Some(Self {
            law,
            equivalence,
            bindings,
            total,
            result_type,
        }))
    }

    fn contribution(
        law: GammaCountLaw1120,
        bindings: &[GammaCountBinding; 2],
        key: &kernel_semantics::CanonicalEqKey,
    ) -> ExactNatural {
        let Some(left) = bindings[0].counts.get(key) else {
            return ExactNatural::zero();
        };
        let right = bindings[1].counts.get(key);
        match law {
            GammaCountLaw1120::Join => {
                right.map_or_else(ExactNatural::zero, |right| left.multiplied(right))
            }
            GammaCountLaw1120::AntiJoin => {
                if right.is_none_or(ExactNatural::is_zero) {
                    left.clone()
                } else {
                    ExactNatural::zero()
                }
            }
        }
    }

    fn recompute_total(law: GammaCountLaw1120, bindings: &[GammaCountBinding; 2]) -> ExactNatural {
        let mut total = ExactNatural::zero();
        for key in bindings[0].counts.keys() {
            total.add_assign(&Self::contribution(law, bindings, key));
        }
        total
    }

    fn count_row(total: &ExactNatural) -> Result<Row, RelQueryError> {
        let mut count = kernel_aggregate::ExactCount::default();
        count.add_exact(total);
        Ok(vec![Value::I64(
            count.finish_i64().map_err(RelQueryError::from)?,
        )])
    }

    fn key_for(
        &self,
        binding: usize,
        row: &[kernel_model::Value],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_semantics::CanonicalEqKey, RelQueryError> {
        let value = row
            .get(self.bindings[binding].column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        registry
            .canonical_equivalence_key(context, self.equivalence, value)
            .map_err(RelQueryError::from)
    }

    fn adjust_binding(
        &mut self,
        binding: usize,
        key: kernel_semantics::CanonicalEqKey,
        insert: bool,
    ) -> Result<(), RelQueryError> {
        let counts = &mut self.bindings[binding].counts;
        if insert {
            if let Some(count) = counts.get_mut(&key) {
                count.add_u128(1);
            } else {
                let mut count = ExactNatural::zero();
                count.add_u128(1);
                counts.insert(key, count);
            }
            return Ok(());
        }
        let Some(count) = counts.get_mut(&key) else {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        };
        if !count.checked_sub_assign(&ExactNatural::one()) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if count.is_zero() {
            counts.remove(&key);
        }
        Ok(())
    }

    fn apply_signed_rows1119(
        &mut self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        visit: impl FnOnce(
            &mut dyn FnMut(SemanticId, bool, &[kernel_model::Value]) -> Result<(), RelQueryError>,
        ) -> Result<(), RelQueryError>,
    ) -> Result<(), RelQueryError> {
        let mut touched = BTreeMap::new();
        visit(&mut |relation, insert, row| {
            // A binding update only changes its own key's contribution, so
            // first touch also works when a self-join binds different columns.
            for binding in 0..self.bindings.len() {
                if self.bindings[binding].relation != relation {
                    continue;
                }
                let key = self.key_for(binding, row, context, registry)?;
                if !touched.contains_key(&key) {
                    touched.insert(
                        key.clone(),
                        Self::contribution(self.law, &self.bindings, &key),
                    );
                }
                self.adjust_binding(binding, key, insert)?;
            }
            Ok(())
        })?;
        for (key, old_contribution) in &touched {
            if !self.total.checked_sub_assign(old_contribution) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            self.total
                .add_assign(&Self::contribution(self.law, &self.bindings, key));
        }
        Ok(())
    }

    fn observe(
        &mut self,
        commit: &CarrierCommitEffect,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<CarrierObservationEffect, RelQueryError> {
        let old_total = self.total.clone();
        self.apply_signed_rows1119(context, registry, |visit| {
            visit_carrier_signed_rows1120(commit, visit)
        })?;
        if self.total == old_total {
            return Ok(CarrierObservationEffect {
                inserted: Vec::new(),
                removed: Vec::new(),
                result_type: self.result_type.clone(),
            });
        }
        Ok(CarrierObservationEffect {
            inserted: vec![ObservationRow::Derived(Arc::new(Self::count_row(
                &self.total,
            )?))],
            removed: vec![ObservationRow::Derived(Arc::new(Self::count_row(
                &old_total,
            )?))],
            result_type: self.result_type.clone(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkloadSelectedObservationPlan {
    producer: WorkloadSelectedObservationProducer,
    result_type: RelType,
    semantic_revision: kernel_types::SemanticRevision,
    bound_revision: Option<kernel_types::RevisionId>,
}

fn shared_gamma_exact_successor(
    current_output: &RelationValue,
    effect: &CarrierObservationEffect,
) -> Result<RelationValue, RelQueryError> {
    let RelationValue::Set {
        rows: current_rows,
        column_equivalences,
    } = current_output
    else {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    };
    if effect.is_empty() {
        return Ok(current_output.clone());
    }
    if current_rows.len() != 1 || effect.removed.len() != 1 || effect.inserted.len() != 1 {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    if effect.removed[0].row()? != &current_rows[0] {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok(RelationValue::Set {
        rows: vec![effect.inserted[0].row()?.clone()],
        column_equivalences: column_equivalences.clone(),
    })
}

fn blocker_exact_bag_successor(
    current_output: &RelationValue,
    effect: &CarrierObservationEffect,
) -> Result<Option<RelationValue>, RelQueryError> {
    let RelationValue::Bag(current_rows) = current_output else {
        return Ok(None);
    };
    if !matches!(
        effect.result_type.semantics,
        kernel_schema::RelationSemantics::Bag { .. }
    ) {
        return Ok(None);
    }
    if effect.is_empty() {
        return Ok(Some(current_output.clone()));
    }

    let removed = effect
        .removed
        .iter()
        .map(ObservationRow::row)
        .collect::<Result<Vec<_>, _>>()?;
    let mut consumed = vec![false; removed.len()];
    let mut next = Vec::with_capacity(
        current_rows
            .len()
            .saturating_sub(removed.len())
            .saturating_add(effect.inserted.len()),
    );
    for row in current_rows {
        let matched = removed
            .iter()
            .enumerate()
            .find_map(|(index, witness)| (!consumed[index] && *witness == row).then_some(index));
        if let Some(index) = matched {
            consumed[index] = true;
        } else {
            next.push(row.clone());
        }
    }
    if consumed.iter().any(|matched| !matched) {
        return Ok(None);
    }
    for inserted in &effect.inserted {
        next.push(inserted.row()?.clone());
    }
    Ok(Some(RelationValue::Bag(next)))
}

impl WorkloadSelectedObservationPlan {
    pub fn compile_linear(
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        if !linear_expression_supported(expression, context, registry)? {
            return Ok(None);
        }
        Ok(Some(Self {
            producer: WorkloadSelectedObservationProducer::Linear(expression.clone()),
            result_type: expression.typecheck(context, registry)?,
            semantic_revision: context.revision(),
            bound_revision: None,
        }))
    }

    /// Compiles the exact producer selected for one workload root.
    ///
    /// Stateless linear operators remain Carrier-native. Stateful Factor execution is enabled
    /// only after the genuine workload forest selects a Factor owner; `FactorProgram::compile`
    /// alone is never treated as an ownership certificate.
    pub fn compile_workload_selected(
        expression: &RelExpr,
        model: &FiniteModel,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        Self::compile_workload_selected_from_source(expression, model, context, registry)
    }

    /// Selects the actual retained Factor/forest owner using only the caller-admitted
    /// row stream and the certified semantic context, without a FiniteModel input.
    /// Direct physical Bag products have a separate causal coordinate owner.
    /// The ordinary Carrier-only compiler cannot issue that capability.
    pub fn compile_physical_workload_selected1126(
        expression: &RelExpr,
        gamma_source: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        // Factor boundary projections and ordered aggregate outputs remain
        // distinct active producers. Select their certified workload owner
        // before admitting a composed structural coordinate graph.
        if matches!(
            expression,
            RelExpr::Distinct { .. } | RelExpr::TopKWithTies { .. }
        ) && FactorProgram::compile(expression, context, registry).is_some()
        {
            return Self::compile_workload_selected_from_source(
                expression,
                gamma_source,
                context,
                registry,
            );
        }
        if Self::native_set_plan1173(expression, context).is_some() {
            let result_type = expression.typecheck(context, registry)?;
            if !matches!(
                result_type.semantics,
                kernel_schema::RelationSemantics::Set { .. }
            ) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            return Ok(Some(Self {
                producer: WorkloadSelectedObservationProducer::NativeSet1173(expression.clone()),
                result_type,
                semantic_revision: context.revision(),
                bound_revision: None,
            }));
        }
        if Self::key_product_plan1127(expression, context).is_some() {
            let result_type = expression.typecheck(context, registry)?;
            if !matches!(
                result_type.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            ) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            return Ok(Some(Self {
                producer: WorkloadSelectedObservationProducer::KeyProduct1127(expression.clone()),
                result_type,
                semantic_revision: context.revision(),
                bound_revision: None,
            }));
        }
        Self::compile_workload_selected_from_source(expression, gamma_source, context, registry)
    }

    /// Certifies an exact typed equality constraint graph with ordered Bag leaf aliases.
    /// A common-key tree has a specialized coordinate representation.
    pub fn key_product_plan1127(
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<KeyProductPlan1127> {
        if crate::structural_product1134::set_semantics1176(expression, context) == Some(true) {
            return None;
        }
        // Both compile routes certify a native product owner; no execution fallback.
        if crate::structural_product1134::requires_structural_product1134(expression)
            || expression.scan_relations().into_iter().any(|id| {
                context.schema.relation(id).is_some_and(|d| {
                    d.columns.is_empty()
                        || matches!(d.semantics, kernel_schema::RelationSemantics::Set { .. })
                })
            })
            || matches!(expression,RelExpr::PromoteToBag(input) if Self::set_result1177(input,context)==Some(true))
        {
            return crate::structural_product1134::compile_structural_product1134(
                expression, context, false,
            );
        }
        Self::i64_key_product_plan1127(expression, context).or_else(|| {
            crate::structural_product1134::compile_structural_product1134(expression, context, true)
        })
    }

    /// Context-derived result multiplicity, not a substitute for full pinned typechecking.
    pub fn set_result1177(
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<bool> {
        crate::structural_product1134::set_semantics1176(expression, context)
    }

    /// Direct Set scans and filters retain the authoritative physical HEAD owner.
    pub fn head_owned_set_source1177(
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<kernel_types::SemanticId> {
        match expression {
            RelExpr::Scan(id) if Self::set_result1177(expression, context) == Some(true) => {
                Some(*id)
            }
            RelExpr::FilterEqConst { input, .. }
            | RelExpr::FilterEqColumns { input, .. }
            | RelExpr::FilterOrderConst { input, .. } => {
                Self::head_owned_set_source1177(input, context)
            }
            _ => None,
        }
    }

    /// Structural reduction roots own an extensional Set, not a Bag chronology.
    /// Keep the already specialized direct Factor/Gamma producers for their
    /// non-structural grammar; select this owner for composed structural input.
    pub fn native_set_plan1173(
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<KeyProductPlan1127> {
        if Self::head_owned_set_source1177(expression, context).is_some() {
            return None;
        }
        fn composed(input: &RelExpr) -> bool {
            match input {
                RelExpr::JoinEq { .. }
                | RelExpr::Union { .. }
                | RelExpr::Difference { .. }
                | RelExpr::AntiJoin { .. }
                | RelExpr::Group { .. }
                | RelExpr::Distinct { .. }
                | RelExpr::PromoteToBag(_)
                | RelExpr::TopKWithTies { .. } => true,
                RelExpr::Project { input, .. }
                | RelExpr::FilterEqColumns { input, .. }
                | RelExpr::FilterEqConst { input, .. }
                | RelExpr::FilterOrderConst { input, .. } => composed(input),
                _ => false,
            }
        }
        match expression {
            RelExpr::Group { input, .. }
                if crate::structural_product1134::requires_structural_product1134(input)
                    || Self::set_result1177(input, context) == Some(true)
                    || input.scan_relations().into_iter().any(|id| {
                        context
                            .schema
                            .relation(id)
                            .is_some_and(|d| d.columns.is_empty())
                    }) => {}
            RelExpr::Distinct { input, .. }
                if composed(input)
                    || Self::set_result1177(input, context) == Some(true)
                    || input.scan_relations().into_iter().any(|id| {
                        context
                            .schema
                            .relation(id)
                            .is_some_and(|d| d.columns.is_empty())
                    }) => {}
            RelExpr::Project { .. }
            | RelExpr::Union { .. }
            | RelExpr::JoinEq { .. }
            | RelExpr::Difference { .. }
            | RelExpr::AntiJoin { .. }
            | RelExpr::FilterEqConst { .. }
            | RelExpr::FilterEqColumns { .. }
            | RelExpr::FilterOrderConst { .. }
            | RelExpr::TopKWithTies { .. }
                if crate::structural_product1134::set_semantics1176(expression, context)
                    == Some(true) => {}
            _ => return None,
        }
        crate::structural_product1134::compile_structural_product1134(expression, context, false)
    }

    pub fn certifies_native_set1173(
        &self,
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> bool {
        matches!(&self.producer, WorkloadSelectedObservationProducer::NativeSet1173(retained) if retained == expression)
            && Self::native_set_plan1173(expression, context).is_some()
    }

    fn i64_key_product_plan1127(
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> Option<KeyProductPlan1127> {
        type Origin = (usize, usize);
        type Edge = (Origin, Origin);
        fn exact(context: &kernel_schema::SemanticContext, equivalence: SemanticId) -> bool {
            context.environment.module(equivalence)
                == Some(kernel_semantics::EquivalenceModule::I64Exact.digest())
        }
        fn check(
            context: &kernel_schema::SemanticContext,
            relation: SemanticId,
            column: usize,
        ) -> Option<()> {
            let definition = context.schema.relation(relation)?;
            let kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            } = &definition.semantics
            else {
                return None;
            };
            (definition.columns.get(column)?
                == &kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::I64)
                && exact(context, *column_equivalences.get(column)?))
            .then_some(())
        }
        fn leaf(
            expression: &RelExpr,
            context: &kernel_schema::SemanticContext,
        ) -> Option<Vec<ProductBranch1133>> {
            match expression {
                RelExpr::Scan(relation) => {
                    let definition = context.schema.relation(*relation)?;
                    if !matches!(
                        definition.semantics,
                        kernel_schema::RelationSemantics::Bag { .. }
                    ) {
                        return None;
                    }
                    Some(vec![ProductBranch1133 {
                        relation: *relation,
                        columns: (0..definition.columns.len()).collect(),
                        predicates: Vec::new(),
                    }])
                }
                RelExpr::Project { input, columns } => {
                    let mut branches = leaf(input, context)?;
                    for branch in &mut branches {
                        branch.columns = columns
                            .iter()
                            .map(|c| branch.columns.get(*c).copied())
                            .collect::<Option<Vec<_>>>()?;
                    }
                    Some(branches)
                }
                RelExpr::Union { left, right } => {
                    let mut l = leaf(left, context)?;
                    let r = leaf(right, context)?;
                    if l.first()?.columns.len() != r.first()?.columns.len() {
                        return None;
                    }
                    l.extend(r);
                    Some(l)
                }
                RelExpr::FilterEqColumns {
                    input,
                    left_column,
                    right_column,
                    equivalence,
                } => {
                    if !exact(context, *equivalence) {
                        return None;
                    }
                    let mut branches = leaf(input, context)?;
                    for branch in &mut branches {
                        let l = *branch.columns.get(*left_column)?;
                        let r = *branch.columns.get(*right_column)?;
                        check(context, branch.relation, l)?;
                        check(context, branch.relation, r)?;
                        branch
                            .predicates
                            .push(ProductBranchPredicate1133::EqualColumns(l, r));
                    }
                    Some(branches)
                }
                RelExpr::FilterEqConst {
                    input,
                    column,
                    value: Value::I64(value),
                    equivalence,
                } => {
                    if !exact(context, *equivalence) {
                        return None;
                    }
                    let mut branches = leaf(input, context)?;
                    for branch in &mut branches {
                        let c = *branch.columns.get(*column)?;
                        check(context, branch.relation, c)?;
                        branch
                            .predicates
                            .push(ProductBranchPredicate1133::Constant(c, *value, None));
                    }
                    Some(branches)
                }
                RelExpr::FilterOrderConst {
                    input,
                    column,
                    value: Value::I64(value),
                    ordering,
                    comparison,
                } => {
                    if context.environment.module(*ordering)
                        != Some(kernel_semantics::OrderingModule::I64Ascending.digest())
                    {
                        return None;
                    }
                    let mut branches = leaf(input, context)?;
                    for branch in &mut branches {
                        let c = *branch.columns.get(*column)?;
                        check(context, branch.relation, c)?;
                        branch.predicates.push(ProductBranchPredicate1133::Constant(
                            c,
                            *value,
                            Some(*comparison),
                        ));
                    }
                    Some(branches)
                }
                _ => None,
            }
        }
        fn check_role(
            context: &kernel_schema::SemanticContext,
            roles: &[Vec<ProductBranch1133>],
            origin: Origin,
        ) -> Option<()> {
            for branch in roles.get(origin.0)? {
                check(context, branch.relation, *branch.columns.get(origin.1)?)?;
            }
            Some(())
        }
        fn walk(
            expression: &RelExpr,
            context: &kernel_schema::SemanticContext,
            roles: &mut Vec<Vec<ProductBranch1133>>,
            edges: &mut Vec<Edge>,
            predicates: &mut Vec<(Origin, i64, Option<OrderComparison>)>,
        ) -> Option<Vec<Origin>> {
            match expression {
                RelExpr::Scan(_) | RelExpr::Union { .. } => {
                    let branches = leaf(expression, context)?;
                    let width = branches.first()?.columns.len();
                    let alias = roles.len();
                    roles.push(branches);
                    Some((0..width).map(|column| (alias, column)).collect())
                }
                RelExpr::Project { input, columns } => {
                    let origins = walk(input, context, roles, edges, predicates)?;
                    columns
                        .iter()
                        .map(|column| origins.get(*column).copied())
                        .collect()
                }
                RelExpr::JoinEq {
                    left,
                    right,
                    left_column,
                    right_column,
                    equivalence,
                } => {
                    if !exact(context, *equivalence) {
                        return None;
                    }
                    let mut left = walk(left, context, roles, edges, predicates)?;
                    let right = walk(right, context, roles, edges, predicates)?;
                    let l = *left.get(*left_column)?;
                    let r = *right.get(*right_column)?;
                    check_role(context, roles, l)?;
                    check_role(context, roles, r)?;
                    edges.push((l, r));
                    left.extend(right);
                    Some(left)
                }
                RelExpr::FilterEqColumns {
                    input,
                    left_column,
                    right_column,
                    equivalence,
                } => {
                    if !exact(context, *equivalence) {
                        return None;
                    }
                    let origins = walk(input, context, roles, edges, predicates)?;
                    let l = *origins.get(*left_column)?;
                    let r = *origins.get(*right_column)?;
                    check_role(context, roles, l)?;
                    check_role(context, roles, r)?;
                    edges.push((l, r));
                    Some(origins)
                }
                RelExpr::FilterEqConst {
                    input,
                    column,
                    value: Value::I64(value),
                    equivalence,
                } => {
                    if !exact(context, *equivalence) {
                        return None;
                    }
                    let origins = walk(input, context, roles, edges, predicates)?;
                    let origin = *origins.get(*column)?;
                    check_role(context, roles, origin)?;
                    predicates.push((origin, *value, None));
                    Some(origins)
                }
                RelExpr::FilterOrderConst {
                    input,
                    column,
                    value: Value::I64(value),
                    ordering,
                    comparison,
                } => {
                    if context.environment.module(*ordering)
                        != Some(kernel_semantics::OrderingModule::I64Ascending.digest())
                    {
                        return None;
                    }
                    let origins = walk(input, context, roles, edges, predicates)?;
                    let origin = *origins.get(*column)?;
                    check_role(context, roles, origin)?;
                    predicates.push((origin, *value, Some(*comparison)));
                    Some(origins)
                }
                _ => None,
            }
        }
        let mut roles = Vec::new();
        let mut edges = Vec::new();
        let mut predicates = Vec::new();
        let outputs = walk(expression, context, &mut roles, &mut edges, &mut predicates)?;
        if roles.len() < 2 || outputs.is_empty() || edges.len() + 1 < roles.len() {
            return None;
        }
        let mut columns = vec![Vec::new(); roles.len()];
        for &(l, r) in &edges {
            for (role, column) in [l, r] {
                if !columns[role].contains(&column) {
                    columns[role].push(column);
                }
            }
        }
        let keys = columns
            .iter()
            .map(|c| c.first().copied())
            .collect::<Option<Vec<_>>>()?;
        let mut aliases = Vec::new();
        for (i, branches) in roles.iter().enumerate() {
            for branch in branches {
                aliases.push((branch.relation, *branch.columns.get(keys[i])?));
            }
        }
        let has_union = roles.iter().any(|r| r.len() > 1);
        let branch_counts = if has_union {
            roles.iter().map(Vec::len).collect()
        } else {
            Vec::new()
        };
        let multi = columns.iter().any(|c| c.len() > 1)
            || edges.len() + 1 != roles.len()
            || !predicates.is_empty();
        let mut right_payload = false;
        for &(alias, column) in &outputs {
            check_role(context, &roles, (alias, column))?;
            right_payload |= alias != 0 && column != keys[alias];
        }
        let (left_output_columns, payload_projection) = if multi || right_payload || has_union {
            let tree_edges = if multi {
                edges
                    .iter()
                    .map(|&(l, r)| {
                        let remap = |(i, c): Origin| {
                            (
                                i,
                                columns[i]
                                    .iter()
                                    .position(|&x| x == c)
                                    .expect("certified key column"),
                            )
                        };
                        (remap(l), remap(r))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let mut local = Vec::with_capacity(predicates.len());
            for ((alias, column), value, comparison) in predicates {
                let position = if let Some(p) = columns[alias].iter().position(|&x| x == column) {
                    p
                } else {
                    columns[alias].push(column);
                    columns[alias].len() - 1
                };
                local.push((alias, position, value, comparison));
            }
            let mut output = Vec::with_capacity(outputs.len());
            for &(alias, column) in &outputs {
                let position = if let Some(p) = columns[alias].iter().position(|&c| c == column) {
                    p
                } else {
                    columns[alias].push(column);
                    columns[alias].len() - 1
                };
                output.push((alias, position));
            }
            (
                Vec::new(),
                Some(PayloadProductProjection1130 {
                    columns,
                    output,
                    tree_edges,
                    predicates: local,
                    branch_counts,
                    structural: None,
                }),
            )
        } else {
            (
                outputs
                    .iter()
                    .map(|&(alias, column)| {
                        if keys[alias] == column {
                            keys[0]
                        } else {
                            column
                        }
                    })
                    .collect(),
                None,
            )
        };
        Some(KeyProductPlan1127 {
            aliases,
            role_sources: roles,
            output_width: outputs.len(),
            left_output_columns,
            payload_projection,
        })
    }

    pub fn certifies_key_product1127(
        &self,
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> bool {
        matches!(&self.producer, WorkloadSelectedObservationProducer::KeyProduct1127(retained) if retained == expression)
            && Self::key_product_plan1127(expression, context).is_some()
    }

    /// Only the physical causal owner can advance the publication frontier.
    pub fn advance_physical_owner1173(
        &mut self,
        expression: &RelExpr,
        source: kernel_types::RevisionId,
        target: kernel_types::RevisionId,
        context: &kernel_schema::SemanticContext,
    ) -> Result<(), RelQueryError> {
        if !(self.certifies_key_product1127(expression, context)
            || self.certifies_native_set1173(expression, context))
            || self.semantic_revision != context.revision()
            || self.bound_revision != Some(source)
            || source >= target
        {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        self.bound_revision = Some(target);
        Ok(())
    }

    pub fn compile_workload_selected_from_source(
        expression: &RelExpr,
        gamma_source: &dyn RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        if let Some(linear) = Self::compile_linear(expression, context, registry)? {
            return Ok(Some(linear));
        }
        // V37/V38 established that a direct two-input keyed Join Count (including the
        // same-relation case) has a strictly narrower Γ sufficient statistic than a Factor
        // owner. Compile that retained coordinate before consulting Factor ownership so this
        // capability can never regress into a universal Factor lowering.
        if let Some(gamma) =
            GammaBinaryCountProducer::build(expression, gamma_source, context, registry)?
        {
            return Ok(Some(Self {
                result_type: gamma.result_type.clone(),
                producer: WorkloadSelectedObservationProducer::SharedGamma(gamma),
                semantic_revision: context.revision(),
                bound_revision: None,
            }));
        }
        let (forest, _) = RelObservationForest::build_with_stats_source(
            std::slice::from_ref(expression),
            gamma_source,
            context,
            registry,
        )?;
        if let Some(blocker) = DirectBlockerProducer::from_selected1120(expression, &forest) {
            return Ok(Some(Self {
                result_type: blocker.state.result_type().clone(),
                producer: WorkloadSelectedObservationProducer::Blocker(Box::new(blocker)),
                semantic_revision: context.revision(),
                bound_revision: None,
            }));
        }
        if forest.factor_owner_route(0).is_none() {
            return Ok(None);
        }
        let result_type = expression.typecheck(context, registry)?;
        let bridge = forest
            .selected_single_factor1120()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if bridge.is_canonical_set1121() {
            bridge.validate_canonical_root1121()?;
        }
        Ok(Some(Self {
            producer: WorkloadSelectedObservationProducer::Factor(
                Box::new(bridge),
                Arc::new(expression.clone()),
            ),
            result_type,
            semantic_revision: context.revision(),
            bound_revision: None,
        }))
    }

    #[must_use]
    pub fn result_type(&self) -> &RelType {
        &self.result_type
    }

    pub fn bind_revision(
        &mut self,
        revision: kernel_types::RevisionId,
    ) -> Result<(), RelQueryError> {
        if self.bound_revision.is_some_and(|bound| bound != revision) {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        self.bound_revision = Some(revision);
        Ok(())
    }

    #[must_use]
    pub const fn bound_revision(&self) -> Option<kernel_types::RevisionId> {
        self.bound_revision
    }

    /// Rebinds a retained producer from its dependency-frontier revision to the
    /// current global revision after the runtime has certified that none of this
    /// plan's source relations changed in the intervening commits.
    pub fn certify_dependency_frontier_rebind(
        &mut self,
        retained_revision: kernel_types::RevisionId,
        current_revision: kernel_types::RevisionId,
    ) -> Result<(), RelQueryError> {
        if self.bound_revision != Some(retained_revision) {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        self.bound_revision = Some(current_revision);
        Ok(())
    }

    /// Certifies that an output can be reconstructed from the current physical
    /// source without losing chronological Bag/FIFO order. The single-stream
    /// operators are append homomorphisms; a global COUNT has one output row.
    /// Union and blocker/factor outputs with multiple rows need a separate
    /// causal order witness and cannot use physical-only reconstruction.
    #[must_use]
    pub fn certifies_deferred_output_order413(
        &self,
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, RelQueryError> {
        match &self.producer {
            WorkloadSelectedObservationProducer::Linear(_) => {
                fn source_append_law(
                    expression: &RelExpr,
                    context: &kernel_schema::SemanticContext,
                    registry: &kernel_semantics::SemanticRegistry,
                ) -> Result<bool, RelQueryError> {
                    match expression {
                        RelExpr::Scan(_) => Ok(true),
                        RelExpr::FilterEqConst { input, .. }
                        | RelExpr::FilterOrderConst { input, .. }
                        | RelExpr::FilterEqColumns { input, .. } => {
                            source_append_law(input, context, registry)
                        }
                        RelExpr::Project { input, columns } => {
                            let source_width = input.typecheck(context, registry)?.columns.len();
                            let is_bijective = columns.len() == source_width
                                && columns
                                    .iter()
                                    .copied()
                                    .collect::<std::collections::BTreeSet<_>>()
                                    .len()
                                    == source_width
                                && columns.iter().all(|column| *column < source_width);
                            Ok(is_bijective && source_append_law(input, context, registry)?)
                        }
                        _ => Ok(false),
                    }
                }
                source_append_law(expression, context, registry)
            }
            WorkloadSelectedObservationProducer::KeyProduct1127(_) => Ok(false),
            WorkloadSelectedObservationProducer::NativeSet1173(_) => {
                Ok(self.certifies_native_set1173(expression, context))
            }
            WorkloadSelectedObservationProducer::Factor(bridge, retained) => {
                Ok(retained.as_ref() == expression && bridge.is_canonical_set1121())
            }
            WorkloadSelectedObservationProducer::SharedGamma(_)
            | WorkloadSelectedObservationProducer::Blocker(_) => Ok(matches!(
                expression,
                RelExpr::Group {
                    group_columns,
                    aggregate: crate::AggregateSpec::Count { .. },
                    ..
                } if group_columns.is_empty()
            )),
        }
    }

    pub fn certifies_lazy_bag1123(
        &self,
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> bool {
        if self.certifies_key_product1127(expression, context) {
            return true;
        }
        let selected = match (&self.producer, expression) {
            (
                WorkloadSelectedObservationProducer::Blocker(blocker),
                RelExpr::AntiJoin { .. } | RelExpr::Difference { .. },
            ) => blocker.expression.as_ref() == expression,
            (WorkloadSelectedObservationProducer::Linear(retained), RelExpr::Union { .. }) => {
                retained == expression
            }
            _ => false,
        };
        selected && Self::certifies_lazy_bag_shape1123(expression, context)
    }

    pub fn certifies_lazy_bag_shape1123(
        expression: &RelExpr,
        context: &kernel_schema::SemanticContext,
    ) -> bool {
        let (left, right) = match expression {
            RelExpr::AntiJoin { left, right, .. }
            | RelExpr::Difference { left, right }
            | RelExpr::Union { left, right } => (left, right),
            _ => return false,
        };
        let (RelExpr::Scan(left), RelExpr::Scan(right)) = (left.as_ref(), right.as_ref()) else {
            return false;
        };
        let (Some(l), Some(r)) = (
            context.schema.relation(*left),
            context.schema.relation(*right),
        ) else {
            return false;
        };
        let (
            kernel_schema::RelationSemantics::Bag {
                column_equivalences: le,
            },
            kernel_schema::RelationSemantics::Bag {
                column_equivalences: re,
            },
        ) = (&l.semantics, &r.semantics)
        else {
            return false;
        };
        if !l
            .columns
            .iter()
            .chain(&r.columns)
            .all(|ty| *ty == kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::I64))
            || !le.iter().chain(re).all(|eq| {
                context.environment.module(*eq)
                    == Some(kernel_semantics::EquivalenceModule::I64Exact.digest())
            })
        {
            return false;
        }
        match expression {
            RelExpr::AntiJoin {
                left_column,
                right_column,
                equivalence,
                ..
            } => {
                *right_column == 0
                    && r.columns.len() == 1
                    && le.get(*left_column) == Some(equivalence)
                    && re.first() == Some(equivalence)
            }
            RelExpr::Difference { .. } | RelExpr::Union { .. } => {
                l.columns == r.columns && le == re
            }
            _ => false,
        }
    }

    fn matches_migration_producer1119(&self, expression: &RelExpr) -> bool {
        match &self.producer {
            WorkloadSelectedObservationProducer::Linear(retained)
            | WorkloadSelectedObservationProducer::KeyProduct1127(retained)
            | WorkloadSelectedObservationProducer::NativeSet1173(retained) => {
                retained == expression
            }
            WorkloadSelectedObservationProducer::SharedGamma(gamma) => GammaCountLaw1120::bind(
                expression,
            )
            .is_some_and(|(law, equivalence, coordinates)| {
                law == gamma.law
                    && equivalence == gamma.equivalence
                    && coordinates.into_iter().zip(&gamma.bindings).all(
                        |((relation, column), binding)| {
                            relation == binding.relation && column == binding.column
                        },
                    )
            }),
            WorkloadSelectedObservationProducer::Factor(bridge, retained) => {
                retained.as_ref() == expression && bridge.is_canonical_set1121()
            }
            WorkloadSelectedObservationProducer::Blocker(blocker) => {
                blocker.expression.as_ref() == expression
            }
        }
    }

    /// An initially rebuilt target producer must be closed under exact target
    /// B1 deltas. This is a static capability check, not a bootstrap scan.
    pub fn certifies_migration_derivative1119(
        &self,
        expression: &RelExpr,
        target: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<bool, RelQueryError> {
        if !self.matches_migration_producer1119(expression) {
            return Ok(false);
        }
        expression.typecheck(target, registry)?;
        if self.certifies_lazy_bag1123(expression, target) {
            return Ok(true);
        }
        if matches!(
            &self.producer,
            WorkloadSelectedObservationProducer::Blocker(_)
        ) {
            return Ok(false);
        }
        if matches!(
            &self.producer,
            WorkloadSelectedObservationProducer::Linear(_)
        ) && !linear_expression_supported(expression, target, registry)?
        {
            return Ok(false);
        }
        if matches!(
            &self.producer,
            WorkloadSelectedObservationProducer::Factor(..)
        ) {
            let Some(program) = FactorProgram::compile(expression, target, registry) else {
                return Ok(false);
            };
            let Some(witness) = program.plan_decomposition() else {
                return Ok(false);
            };
            if program
                .check_certificate(expression, &witness, target, registry)
                .is_none()
            {
                return Ok(false);
            }
            for variable in program.observable.boundary() {
                let Some(binding) = program
                    .variables
                    .iter()
                    .find(|binding| binding.id == *variable)
                else {
                    return Ok(false);
                };
                if !registry
                    .resolve_primitive_equivalence(target, binding.equivalence)?
                    .is_some_and(|section| section.has_canonical_section())
                {
                    return Ok(false);
                }
            }
        }
        self.certifies_deferred_output_order413(expression, target, registry)
    }

    /// Consume the cloned, already target-schema-bound plan and the exact B1
    /// row stream. The caller pins the same semantic authority and dependencies.
    /// No fictitious Carrier birth or output delta materialization is needed.
    pub fn advance_migration_rows1119(
        mut self,
        expression: &RelExpr,
        source_revision: kernel_types::RevisionId,
        target_revision: kernel_types::RevisionId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        visit: impl FnOnce(
            &mut dyn FnMut(SemanticId, bool, &[kernel_model::Value]) -> Result<(), RelQueryError>,
        ) -> Result<(), RelQueryError>,
    ) -> Result<Option<Self>, RelQueryError> {
        if self.semantic_revision != context.revision()
            || self.bound_revision != Some(source_revision)
            || source_revision >= target_revision
            || !self.matches_migration_producer1119(expression)
        {
            return Ok(None);
        }
        let blocker_eligible = self.certifies_lazy_bag1123(expression, context);
        match &mut self.producer {
            WorkloadSelectedObservationProducer::SharedGamma(gamma) => {
                gamma.apply_signed_rows1119(context, registry, visit)?;
                GammaBinaryCountProducer::count_row(&gamma.total)?;
            }
            WorkloadSelectedObservationProducer::Factor(bridge, _) => {
                bridge.apply_signed_rows1120(context, registry, visit)?;
            }
            WorkloadSelectedObservationProducer::Linear(_)
            | WorkloadSelectedObservationProducer::KeyProduct1127(_)
            | WorkloadSelectedObservationProducer::NativeSet1173(_) => {}
            WorkloadSelectedObservationProducer::Blocker(blocker) => {
                if !blocker_eligible {
                    return Ok(None);
                }
                let planned = blocker.plan_signed_rows1122(context, registry, false, visit)?;
                blocker.state.commit_patch(planned.patch);
            }
        }
        self.bound_revision = Some(target_revision);
        Ok(Some(self))
    }

    /// Only producers whose retained state is independent of the schema binding.
    /// The runtime must also certify unchanged source payloads and dependency frontier.
    pub fn rebind_passthrough_schema1118(
        &self,
        expression: &RelExpr,
        source: &kernel_schema::SemanticContext,
        target: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        target_revision: kernel_types::RevisionId,
    ) -> Result<Option<Self>, RelQueryError> {
        if self.semantic_revision != source.revision()
            || !self
                .bound_revision
                .is_some_and(|revision| revision < target_revision)
            || !source.schema.migration_base_equivalent(&target.schema)
            || !source
                .environment
                .definitionally_equivalent(&target.environment)
            || !expression
                .scan_relations()
                .into_iter()
                .all(|id| source.schema.relation(id) == target.schema.relation(id))
            || (!self.certifies_deferred_output_order413(expression, target, registry)?
                && !(self.certifies_lazy_bag1123(expression, source)
                    && self.certifies_lazy_bag1123(expression, target)))
            || expression.typecheck(target, registry)? != self.result_type
        {
            return Ok(None);
        }
        if !self.matches_migration_producer1119(expression) {
            return Ok(None);
        }
        let mut successor = self.clone();
        if let WorkloadSelectedObservationProducer::Blocker(blocker) = &mut successor.producer {
            if !self.certifies_lazy_bag1123(expression, source)
                || !self.certifies_lazy_bag1123(expression, target)
            {
                return Ok(None);
            }
            blocker
                .state
                .rebind_exact_passthrough1124(source, target, registry)?;
        }
        successor.semantic_revision = target.revision();
        successor.bound_revision = Some(target_revision);
        Ok(Some(successor))
    }

    /// Read the retained exact global join count without enumerating its join.
    pub fn retained_count_output1118(
        &self,
        context: &kernel_schema::SemanticContext,
    ) -> Result<Option<RelationValue>, RelQueryError> {
        if self.semantic_revision != context.revision() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        if let WorkloadSelectedObservationProducer::Factor(bridge, _) = &self.producer {
            return if bridge.is_global_count1120() {
                bridge.output_value().map(Some)
            } else {
                Ok(None)
            };
        }
        let WorkloadSelectedObservationProducer::SharedGamma(gamma) = &self.producer else {
            return Ok(None);
        };
        let rows = vec![GammaBinaryCountProducer::count_row(&gamma.total)?];
        Ok(Some(match &self.result_type.semantics {
            kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(rows),
            kernel_schema::RelationSemantics::Set {
                column_equivalences,
            } => RelationValue::Set {
                rows,
                column_equivalences: column_equivalences.clone(),
            },
        }))
    }

    pub fn retained_factor_set_output1121(
        &self,
        context: &kernel_schema::SemanticContext,
    ) -> Result<Option<RelationValue>, RelQueryError> {
        if self.semantic_revision != context.revision() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let WorkloadSelectedObservationProducer::Factor(bridge, _) = &self.producer else {
            return Ok(None);
        };
        if bridge.is_global_count1120() || !bridge.is_canonical_set1121() {
            return Ok(None);
        }
        bridge.output_value().map(Some)
    }

    pub fn retained_factor_set_digest1121(
        &self,
        context: &kernel_schema::SemanticContext,
    ) -> Result<Option<[u8; 32]>, RelQueryError> {
        if self.semantic_revision != context.revision() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let WorkloadSelectedObservationProducer::Factor(bridge, _) = &self.producer else {
            return Ok(None);
        };
        if bridge.is_global_count1120() || !bridge.is_canonical_set1121() {
            return Ok(None);
        }
        bridge.canonical_set_digest1121().map(Some)
    }

    #[must_use]
    pub const fn retains_state(&self) -> bool {
        matches!(
            &self.producer,
            WorkloadSelectedObservationProducer::SharedGamma(_)
                | WorkloadSelectedObservationProducer::Blocker(_)
                | WorkloadSelectedObservationProducer::Factor(..)
        )
    }

    /// The causal owner consumes the exact signed support before public
    /// RelationDelta delivery. The caller owns a private candidate plan;
    /// a failed causal transition must discard the entire candidate.
    pub fn observe_blocker_weighted1122(
        &mut self,
        commit: &CarrierCommitEffect,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<ExactDelta<Row>>, RelQueryError> {
        let WorkloadSelectedObservationProducer::Blocker(blocker) = &mut self.producer else {
            return Ok(None);
        };
        if context.revision() != self.semantic_revision {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        if self
            .bound_revision
            .is_some_and(|revision| revision != commit.source_revision())
        {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        let planned = blocker.plan_signed_rows1122(context, registry, true, |visit| {
            visit_carrier_signed_rows1120(commit, visit)
        })?;
        blocker.state.commit_patch(planned.patch);
        self.bound_revision = Some(commit.target_revision());
        Ok(Some(planned.effect))
    }

    pub fn observe(
        &mut self,
        commit: &CarrierCommitEffect,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<CarrierObservationEffect, RelQueryError> {
        if context.revision() != self.semantic_revision {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        if self
            .bound_revision
            .is_some_and(|revision| revision != commit.source_revision())
        {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        let effect = self.observe_unbound(commit, context, registry)?;
        self.bound_revision = Some(commit.target_revision());
        Ok(effect)
    }

    #[must_use]
    pub const fn supports_exact_successor(&self) -> bool {
        matches!(
            &self.producer,
            WorkloadSelectedObservationProducer::SharedGamma(_)
                | WorkloadSelectedObservationProducer::Blocker(_)
        )
    }

    /// Attempts a producer-certified successor projection without Γ-canonical
    /// reapplication. `None` is a fail-closed capability miss and requires the
    /// caller to use the generic RelationDelta path.
    pub fn exact_successor_from_effect(
        &self,
        current_output: &RelationValue,
        effect: &CarrierObservationEffect,
    ) -> Result<Option<RelationValue>, RelQueryError> {
        match &self.producer {
            WorkloadSelectedObservationProducer::SharedGamma(_) => {
                shared_gamma_exact_successor(current_output, effect).map(Some)
            }
            WorkloadSelectedObservationProducer::Blocker(_) => {
                blocker_exact_bag_successor(current_output, effect)
            }
            WorkloadSelectedObservationProducer::Linear(_)
            | WorkloadSelectedObservationProducer::KeyProduct1127(_)
            | WorkloadSelectedObservationProducer::NativeSet1173(_)
            | WorkloadSelectedObservationProducer::Factor(..) => Ok(None),
        }
    }

    fn observe_unbound(
        &mut self,
        commit: &CarrierCommitEffect,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<CarrierObservationEffect, RelQueryError> {
        if let WorkloadSelectedObservationProducer::SharedGamma(gamma) = &mut self.producer {
            return gamma.observe(commit, context, registry);
        }
        if let WorkloadSelectedObservationProducer::Blocker(blocker) = &mut self.producer {
            return blocker.observe(commit, context, registry);
        }
        if let WorkloadSelectedObservationProducer::Factor(bridge, _) = &mut self.producer {
            let delta = bridge.apply_carrier_commit(commit, context, registry)?;
            return Ok(CarrierObservationEffect {
                inserted: delta
                    .inserted
                    .into_iter()
                    .map(|row| ObservationRow::Derived(Arc::new(row)))
                    .collect(),
                removed: delta
                    .removed
                    .into_iter()
                    .map(|row| ObservationRow::Derived(Arc::new(row)))
                    .collect(),
                result_type: delta.result_type,
            });
        }
        if matches!(
            &self.producer,
            WorkloadSelectedObservationProducer::KeyProduct1127(_)
                | WorkloadSelectedObservationProducer::NativeSet1173(_)
        ) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let WorkloadSelectedObservationProducer::Linear(expression) = &self.producer else {
            unreachable!("stateful producer returned above")
        };
        let mut inserted = Vec::new();
        let mut removed = Vec::new();
        for mutation in commit.mutations() {
            match mutation {
                CarrierMutation::Create { new } => {
                    if let CarrierOwner::Relation(relation) = new.owner() {
                        inserted.extend(observe_row(
                            expression,
                            relation,
                            ObservationRow::Carrier(Arc::clone(new)),
                            context,
                            registry,
                        )?);
                    }
                }
                CarrierMutation::Update { source, old, new } => {
                    if let CarrierOwner::Relation(relation) = source.owner {
                        removed.extend(observe_row(
                            expression,
                            relation,
                            ObservationRow::Carrier(Arc::clone(old)),
                            context,
                            registry,
                        )?);
                        inserted.extend(observe_row(
                            expression,
                            relation,
                            ObservationRow::Carrier(Arc::clone(new)),
                            context,
                            registry,
                        )?);
                    }
                }
                CarrierMutation::Delete { source, old } => {
                    if let CarrierOwner::Relation(relation) = source.owner {
                        removed.extend(observe_row(
                            expression,
                            relation,
                            ObservationRow::Carrier(Arc::clone(old)),
                            context,
                            registry,
                        )?);
                    }
                }
            }
        }
        let (inserted, removed) = cancel_semantically_equivalent_changes(
            inserted,
            removed,
            &self.result_type,
            context,
            registry,
        )?;
        Ok(CarrierObservationEffect {
            inserted,
            removed,
            result_type: self.result_type.clone(),
        })
    }
}

fn linear_expression_supported(
    expression: &RelExpr,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<bool, RelQueryError> {
    match expression {
        RelExpr::Scan(_) => Ok(true),
        RelExpr::FilterEqConst { input, .. }
        | RelExpr::FilterOrderConst { input, .. }
        | RelExpr::FilterEqColumns { input, .. } => {
            linear_expression_supported(input, context, registry)
        }
        RelExpr::Project { input, .. } => {
            let input_type = input.typecheck(context, registry)?;
            let output_type = expression.typecheck(context, registry)?;
            Ok(matches!(
                input_type.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            ) && matches!(
                output_type.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            ) && linear_expression_supported(input, context, registry)?)
        }
        RelExpr::Union { left, right } => {
            let output_type = expression.typecheck(context, registry)?;
            Ok(matches!(
                output_type.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            ) && linear_expression_supported(left, context, registry)?
                && linear_expression_supported(right, context, registry)?)
        }
        RelExpr::JoinEq { .. }
        | RelExpr::Difference { .. }
        | RelExpr::AntiJoin { .. }
        | RelExpr::Distinct { .. }
        | RelExpr::Group { .. }
        | RelExpr::TopKWithTies { .. }
        | RelExpr::PromoteToBag(_) => Ok(false),
    }
}

fn observe_row(
    expression: &RelExpr,
    source_relation: SemanticId,
    row: ObservationRow,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<Vec<ObservationRow>, RelQueryError> {
    match expression {
        RelExpr::Scan(relation) => Ok(if *relation == source_relation {
            vec![row]
        } else {
            Vec::new()
        }),
        RelExpr::FilterEqConst {
            input,
            column,
            value,
            equivalence,
        } => filter_rows(
            observe_row(input, source_relation, row, context, registry)?,
            |candidate| {
                let source = candidate
                    .row()?
                    .get(*column)
                    .ok_or(RelQueryError::ColumnOutOfBounds)?;
                registry
                    .equivalent(context, *equivalence, source, value)
                    .map_err(Into::into)
            },
        ),
        RelExpr::FilterOrderConst {
            input,
            column,
            value,
            ordering,
            comparison,
        } => filter_rows(
            observe_row(input, source_relation, row, context, registry)?,
            |candidate| {
                let source = candidate
                    .row()?
                    .get(*column)
                    .ok_or(RelQueryError::ColumnOutOfBounds)?;
                let order = registry.compare(context, *ordering, source, value)?;
                Ok(match comparison {
                    OrderComparison::Less => order.is_lt(),
                    OrderComparison::LessOrEqual => order.is_le(),
                    OrderComparison::Greater => order.is_gt(),
                    OrderComparison::GreaterOrEqual => order.is_ge(),
                })
            },
        ),
        RelExpr::FilterEqColumns {
            input,
            left_column,
            right_column,
            equivalence,
        } => filter_rows(
            observe_row(input, source_relation, row, context, registry)?,
            |candidate| {
                let candidate = candidate.row()?;
                let left = candidate
                    .get(*left_column)
                    .ok_or(RelQueryError::ColumnOutOfBounds)?;
                let right = candidate
                    .get(*right_column)
                    .ok_or(RelQueryError::ColumnOutOfBounds)?;
                registry
                    .equivalent(context, *equivalence, left, right)
                    .map_err(Into::into)
            },
        ),
        RelExpr::Project { input, columns } => {
            observe_row(input, source_relation, row, context, registry)?
                .into_iter()
                .map(|candidate| {
                    let source = candidate.row()?;
                    let projected = columns
                        .iter()
                        .map(|column| {
                            source
                                .get(*column)
                                .cloned()
                                .ok_or(RelQueryError::ColumnOutOfBounds)
                        })
                        .collect::<Result<Row, _>>()?;
                    Ok(ObservationRow::Derived(Arc::new(projected)))
                })
                .collect()
        }
        RelExpr::Union { left, right } => {
            let mut output = observe_row(left, source_relation, row.clone(), context, registry)?;
            output.extend(observe_row(right, source_relation, row, context, registry)?);
            Ok(output)
        }
        RelExpr::JoinEq { .. }
        | RelExpr::Difference { .. }
        | RelExpr::AntiJoin { .. }
        | RelExpr::Distinct { .. }
        | RelExpr::Group { .. }
        | RelExpr::TopKWithTies { .. }
        | RelExpr::PromoteToBag(_) => Err(RelQueryError::InconsistentIncrementalDelta),
    }
}

fn filter_rows(
    rows: Vec<ObservationRow>,
    mut predicate: impl FnMut(&ObservationRow) -> Result<bool, RelQueryError>,
) -> Result<Vec<ObservationRow>, RelQueryError> {
    let mut output = Vec::with_capacity(rows.len());
    for row in rows {
        if predicate(&row)? {
            output.push(row);
        }
    }
    Ok(output)
}

fn cancel_semantically_equivalent_changes(
    inserted: Vec<ObservationRow>,
    removed: Vec<ObservationRow>,
    result_type: &RelType,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(Vec<ObservationRow>, Vec<ObservationRow>), RelQueryError> {
    let equivalences = crate::rel_model::relation_column_equivalences(result_type);
    let mut removable = BTreeMap::<CanonicalRowKey, Vec<usize>>::new();
    for (index, row) in removed.iter().enumerate() {
        removable
            .entry(canonical_row_key(
                row.row()?,
                equivalences,
                context,
                registry,
            )?)
            .or_default()
            .push(index);
    }
    let mut matched_removed = vec![false; removed.len()];
    let mut kept_inserted = Vec::new();
    for row in inserted {
        let key = canonical_row_key(row.row()?, equivalences, context, registry)?;
        if let Some(indices) = removable.get_mut(&key)
            && let Some(index) = indices.pop()
        {
            matched_removed[index] = true;
        } else {
            kept_inserted.push(row);
        }
    }
    let kept_removed = removed
        .into_iter()
        .enumerate()
        .filter_map(|(index, row)| (!matched_removed[index]).then_some(row))
        .collect();
    Ok((kept_inserted, kept_removed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel_model::{FiniteModel, Value};
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, EquivalenceModule};
    use kernel_types::{EntityId, RevisionId, StableRowHandle};

    fn setup() -> (
        kernel_schema::SemanticContext,
        kernel_semantics::SemanticRegistry,
        SemanticId,
        SemanticId,
        SemanticId,
    ) {
        use kernel_schema::{
            RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext,
            SemanticEnvironment, TypeExpr,
        };
        use kernel_semantics::{EquivalenceModule, SemanticRegistry};
        use kernel_types::{SchemaRevisionId, SemanticEnvId};

        let text_eq = SemanticId::new(100);
        let i64_eq = SemanticId::new(101);
        let left = SemanticId::new(200);
        let right = SemanticId::new(201);
        let mut registry = SemanticRegistry::default();
        let text_digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let i64_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(text_eq, text_digest);
        environment.pin_module(i64_eq, i64_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        for relation in [left, right] {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::Text),
                        TypeExpr::Scalar(ScalarType::I64),
                    ],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![text_eq, i64_eq],
                    },
                })
                .unwrap();
        }
        (
            SemanticContext {
                schema,
                environment,
            },
            registry,
            text_eq,
            left,
            right,
        )
    }

    fn carrier(
        relation: SemanticId,
        revision: u64,
        slot: usize,
        text: &str,
        number: i64,
    ) -> Arc<Carrier> {
        Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::Text(text.into()), Value::I64(number)]),
            RevisionId::new(revision),
            StableRowHandle {
                slot,
                generation: 0,
            },
            Arc::from([]),
        ))
    }

    fn factor_fixture() -> (
        kernel_schema::SemanticContext,
        kernel_semantics::SemanticRegistry,
        SemanticId,
        [SemanticId; 3],
        FiniteModel,
    ) {
        use kernel_schema::{
            RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext,
            SemanticEnvironment, TypeExpr,
        };
        use kernel_types::{SchemaRevisionId, SemanticEnvId};

        let eq = SemanticId::new(8_801_000);
        let mut registry = kernel_semantics::SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(8_801_000));
        environment.pin_module(eq, digest);
        let relations = [
            SemanticId::new(8_801_100),
            SemanticId::new(8_801_101),
            SemanticId::new(8_801_102),
        ];
        let mut schema = Schema::new(SchemaRevisionId::new(8_801_000));
        for relation in relations {
            schema
                .define_relation(RelationDef {
                    id: relation,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        let mut model = FiniteModel::default();
        model.relations.insert(relations[0], Vec::new());
        model
            .relations
            .insert(relations[1], vec![vec![Value::I64(0)]]);
        model
            .relations
            .insert(relations[2], vec![vec![Value::I64(0)]]);
        (
            SemanticContext {
                schema,
                environment,
            },
            registry,
            eq,
            relations,
            model,
        )
    }

    #[test]
    fn relation_row_carriers_materialize_only_at_explicit_delivery_boundary() {
        let carrier = Arc::new(Carrier::new_relation_row(
            Arc::new(vec![Value::I64(7)]),
            EntityId::new(1),
            RevisionId::new(2),
            StableRowHandle {
                slot: 3,
                generation: 0,
            },
            Arc::from([]),
        ));
        let effect = CarrierObservationEffect {
            inserted: vec![ObservationRow::Carrier(Arc::clone(&carrier))],
            removed: Vec::new(),
            result_type: RelType {
                columns: vec![kernel_schema::TypeExpr::Scalar(
                    kernel_schema::ScalarType::I64,
                )],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![],
                },
            },
        };
        assert!(!effect.is_empty());
        assert_eq!(carrier.relation_row(), Some(&vec![Value::I64(7)]));
        let delta = effect.materialize_relation_delta().expect("typed Carrier");
        assert_eq!(delta.inserted, vec![vec![Value::I64(7)]]);
    }

    #[test]
    fn carrier_observation_row_preserves_pointer_identity() {
        let relation = SemanticId::new(77);
        let carrier = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(9)]),
            RevisionId::new(2),
            StableRowHandle {
                slot: 4,
                generation: 0,
            },
            Arc::from([]),
        ));
        let observation = ObservationRow::Carrier(Arc::clone(&carrier));
        assert!(Arc::ptr_eq(
            observation.carrier().expect("carrier"),
            &carrier
        ));
    }

    #[test]
    fn scan_cancels_gamma_equivalent_physical_replacement() {
        let (context, registry, _text_eq, relation, _) = setup();
        let old = carrier(relation, 1, 0, "Alpha", 7);
        let new = carrier(relation, 2, 1, "ALPHA", 7);
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Update {
                source: kernel_semantics::SourceOccurrenceHandle::new(
                    RevisionId::new(1),
                    CarrierOwner::Relation(relation),
                    StableRowHandle {
                        slot: 0,
                        generation: 0,
                    },
                ),
                old,
                new,
            }],
        );
        let mut plan = WorkloadSelectedObservationPlan::compile_linear(
            &RelExpr::Scan(relation),
            &context,
            &registry,
        )
        .unwrap()
        .unwrap();
        assert!(
            plan.observe(&commit, &context, &registry)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn cont414_causal_identity_proof_classifies_only_unmodified_source_rows() {
        let a = SemanticId::new(41_401);
        let b = SemanticId::new(41_402);
        let union = RelExpr::Union {
            left: Box::new(RelExpr::Scan(a)),
            right: Box::new(RelExpr::Scan(b)),
        };
        let repeated = RelExpr::Union {
            left: Box::new(RelExpr::Scan(a)),
            right: Box::new(RelExpr::Scan(a)),
        };
        let anti = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(a)),
            right: Box::new(RelExpr::Scan(b)),
            left_column: 0,
            right_column: 0,
            equivalence: SemanticId::new(41_403),
        };
        let projected = RelExpr::Project {
            input: Box::new(RelExpr::Scan(a)),
            columns: vec![0],
        };
        assert_eq!(union.causal_identity_sources414(), Some(vec![a, b]));
        assert_eq!(repeated.causal_identity_sources414(), Some(vec![a, a]));
        assert_eq!(anti.causal_identity_sources414(), Some(vec![a]));
        assert!(projected.causal_identity_sources414().is_none());
        assert!(RelExpr::Scan(a).causal_identity_sources414().is_none());
    }

    #[test]
    fn cont413_projection_collision_distinguishes_physical_recompute_from_fifo_delta_replay() {
        let (context, registry, _, relation, _) = setup();
        let query = RelExpr::Project {
            input: Box::new(RelExpr::Scan(relation)),
            columns: vec![0],
        };
        let old_rows = vec![
            vec![Value::Text("Alpha".into()), Value::I64(1)],
            vec![Value::Text("Beta".into()), Value::I64(2)],
            vec![Value::Text("Alpha".into()), Value::I64(3)],
        ];
        let mut model = FiniteModel::default();
        model.relations.insert(relation, old_rows.clone());
        let old_output = query.evaluate(&model, &context, &registry).unwrap();
        let old_carrier = carrier(relation, 1, 2, "Alpha", 3);
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Delete {
                source: kernel_semantics::SourceOccurrenceHandle::new(
                    RevisionId::new(1),
                    kernel_model::CarrierOwner::Relation(relation),
                    old_carrier.occurrence(),
                ),
                old: old_carrier,
            }],
        );
        let mut plan = WorkloadSelectedObservationPlan::compile_linear(&query, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(
            !plan
                .certifies_deferred_output_order413(&query, &context, &registry,)
                .unwrap()
        );
        let delta = plan
            .observe(&commit, &context, &registry)
            .unwrap()
            .into_relation_delta()
            .unwrap();
        let chronological = delta
            .apply_to_value(old_output, &context, &registry)
            .unwrap();
        model.relations.insert(relation, old_rows[..2].to_vec());
        let recomputed = query.evaluate(&model, &context, &registry).unwrap();
        assert_eq!(
            chronological.rows(),
            &[
                vec![Value::Text("Beta".into())],
                vec![Value::Text("Alpha".into())],
            ]
        );
        assert_eq!(
            recomputed.rows(),
            &[
                vec![Value::Text("Alpha".into())],
                vec![Value::Text("Beta".into())],
            ]
        );
        assert_ne!(chronological, recomputed);
    }

    #[test]
    fn cont413_deferred_output_order_certificate_refuses_projection_collisions_and_union() {
        let (context, registry, text_eq, left, right) = setup();
        let projection = RelExpr::Project {
            input: Box::new(RelExpr::Scan(left)),
            columns: vec![0],
        };
        let plan =
            WorkloadSelectedObservationPlan::compile_linear(&projection, &context, &registry)
                .unwrap()
                .unwrap();
        assert!(
            !plan
                .certifies_deferred_output_order413(&projection, &context, &registry,)
                .unwrap()
        );

        let permutation = RelExpr::Project {
            input: Box::new(RelExpr::Scan(left)),
            columns: vec![1, 0],
        };
        let plan =
            WorkloadSelectedObservationPlan::compile_linear(&permutation, &context, &registry)
                .unwrap()
                .unwrap();
        assert!(
            plan.certifies_deferred_output_order413(&permutation, &context, &registry,)
                .unwrap()
        );

        let filtered = RelExpr::FilterEqConst {
            input: Box::new(RelExpr::Scan(left)),
            column: 0,
            value: Value::Text("alpha".into()),
            equivalence: text_eq,
        };
        let plan = WorkloadSelectedObservationPlan::compile_linear(&filtered, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(
            plan.certifies_deferred_output_order413(&filtered, &context, &registry,)
                .unwrap()
        );

        let union = RelExpr::Union {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
        };
        let plan = WorkloadSelectedObservationPlan::compile_linear(&union, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(
            !plan
                .certifies_deferred_output_order413(&union, &context, &registry,)
                .unwrap()
        );
    }

    #[test]
    fn bag_project_cancels_projection_collision_at_output_boundary() {
        let (context, registry, text_eq, relation, _) = setup();
        let old = carrier(relation, 1, 0, "Alpha", 1);
        let new = carrier(relation, 2, 1, "ALPHA", 3);
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Update {
                source: kernel_semantics::SourceOccurrenceHandle::new(
                    RevisionId::new(1),
                    CarrierOwner::Relation(relation),
                    StableRowHandle {
                        slot: 0,
                        generation: 0,
                    },
                ),
                old,
                new,
            }],
        );
        let query = RelExpr::Project {
            input: Box::new(RelExpr::FilterEqConst {
                input: Box::new(RelExpr::Scan(relation)),
                column: 0,
                value: Value::Text("alpha".into()),
                equivalence: text_eq,
            }),
            columns: vec![0],
        };
        let mut plan = WorkloadSelectedObservationPlan::compile_linear(&query, &context, &registry)
            .unwrap()
            .unwrap();
        assert!(
            plan.observe(&commit, &context, &registry)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn bag_union_composes_relation_membership_without_row_world_fallback() {
        let (context, registry, _text_eq, left, right) = setup();
        let inserted = carrier(right, 2, 0, "Beta", 9);
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Create {
                new: Arc::clone(&inserted),
            }],
        );
        let query = RelExpr::Union {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
        };
        let mut plan = WorkloadSelectedObservationPlan::compile_linear(&query, &context, &registry)
            .unwrap()
            .unwrap();
        let effect = plan.observe(&commit, &context, &registry).unwrap();
        assert_eq!(effect.inserted.len(), 1);
        assert!(Arc::ptr_eq(
            effect.inserted[0].carrier().expect("Carrier row"),
            &inserted
        ));
        assert!(effect.removed.is_empty());
    }

    #[test]
    fn commit_payload_remains_single_owned_by_carrier() {
        let relation = SemanticId::new(77);
        let carrier = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(9)]),
            RevisionId::new(2),
            StableRowHandle {
                slot: 4,
                generation: 0,
            },
            Arc::from([]),
        ));
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Create {
                new: Arc::clone(&carrier),
            }],
        );
        let CarrierMutation::Create { new } = &commit.mutations()[0] else {
            panic!("expected create");
        };
        assert!(Arc::ptr_eq(new, &carrier));
    }

    #[test]
    fn cont352_factor_bootstrap_reads_borrowed_rows_not_stale_semantic_model() {
        let (context, registry, eq, relations, model) = factor_fixture();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(relations[0])),
                    right: Box::new(RelExpr::Scan(relations[1])),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                right: Box::new(RelExpr::Scan(relations[2])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        struct Borrowed<'a> {
            model: &'a FiniteModel,
            physical_relation: SemanticId,
            fail: bool,
        }
        impl RelationReadSource for Borrowed<'_> {
            fn visit_rows(
                &self,
                relation: SemanticId,
                visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
            ) -> Result<(), RelQueryError> {
                if relation == self.physical_relation {
                    if self.fail {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    return visitor(&[Value::I64(0)]);
                }
                self.model.visit_rows(relation, visitor)
            }

            fn row_count(&self, relation: SemanticId) -> Result<usize, RelQueryError> {
                if relation == self.physical_relation {
                    if self.fail {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    return Ok(1);
                }
                self.model.row_count(relation)
            }
        }
        let physical = Borrowed {
            model: &model,
            physical_relation: relations[0],
            fail: false,
        };
        let mut root_plan = WorkloadSelectedObservationPlan::compile_workload_selected_from_source(
            &query, &physical, &context, &registry,
        )
        .unwrap()
        .expect("selected three-input Factor owner");
        let mut old_plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("mathematical comparator selects Factor");
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Create {
                new: Arc::new(Carrier::new_relation_occurrence(
                    relations[0],
                    Arc::new(vec![Value::I64(0)]),
                    RevisionId::new(2),
                    StableRowHandle {
                        slot: 1,
                        generation: 0,
                    },
                    Arc::from([]),
                )),
            }],
        );
        let actual = root_plan.observe(&commit, &context, &registry).unwrap();
        let old = old_plan.observe(&commit, &context, &registry).unwrap();
        assert_eq!(actual.removed[0].row().unwrap(), &vec![Value::I64(1)]);
        assert_eq!(actual.inserted[0].row().unwrap(), &vec![Value::I64(2)]);
        assert_eq!(old.removed[0].row().unwrap(), &vec![Value::I64(0)]);
        assert_eq!(old.inserted[0].row().unwrap(), &vec![Value::I64(1)]);

        let broken = Borrowed {
            fail: true,
            ..physical
        };
        assert!(matches!(
            WorkloadSelectedObservationPlan::compile_workload_selected_from_source(
                &query, &broken, &context, &registry,
            ),
            Err(RelQueryError::InconsistentIncrementalDelta),
        ));
    }

    #[test]
    fn workload_selected_factor_consumes_carrier_commit_without_relation_delta_ingress() {
        let (context, registry, eq, relations, model) = factor_fixture();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(relations[0])),
                    right: Box::new(RelExpr::Scan(relations[1])),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                right: Box::new(RelExpr::Scan(relations[2])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("3-way GROUP workload selects exact Carrier producer");
        let new = Arc::new(Carrier::new_relation_occurrence(
            relations[0],
            Arc::new(vec![Value::I64(0)]),
            RevisionId::new(2),
            StableRowHandle {
                slot: 0,
                generation: 0,
            },
            Arc::from([]),
        ));
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Create { new }],
        );
        let effect = plan.observe(&commit, &context, &registry).unwrap();
        assert_eq!(effect.removed.len(), 1);
        assert_eq!(effect.inserted.len(), 1);
        assert_eq!(effect.removed[0].row().unwrap(), &vec![Value::I64(0)]);
        assert_eq!(effect.inserted[0].row().unwrap(), &vec![Value::I64(1)]);

        // Replace the helper's text-shaped payload with the exact one-column i64 occurrence
        // used by this Factor fixture.
        let old = Arc::new(Carrier::new_relation_occurrence(
            relations[0],
            Arc::new(vec![Value::I64(0)]),
            RevisionId::new(2),
            StableRowHandle {
                slot: 0,
                generation: 0,
            },
            Arc::from([]),
        ));
        let delete = CarrierCommitEffect::new(
            RevisionId::new(2),
            RevisionId::new(3),
            vec![CarrierMutation::Delete {
                source: kernel_semantics::SourceOccurrenceHandle::new(
                    RevisionId::new(2),
                    CarrierOwner::Relation(relations[0]),
                    StableRowHandle {
                        slot: 0,
                        generation: 0,
                    },
                ),
                old,
            }],
        );
        let effect = plan.observe(&delete, &context, &registry).unwrap();
        assert_eq!(effect.removed[0].row().unwrap(), &vec![Value::I64(1)]);
        assert_eq!(effect.inserted[0].row().unwrap(), &vec![Value::I64(0)]);
    }

    #[test]
    fn workload_selected_factor_retains_state_across_commits_and_candidate_rollback() {
        let (context, registry, eq, relations, model) = factor_fixture();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::JoinEq {
                    left: Box::new(RelExpr::Scan(relations[0])),
                    right: Box::new(RelExpr::Scan(relations[1])),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                right: Box::new(RelExpr::Scan(relations[2])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let mut committed = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("3-way workload must retain selected Factor state");
        assert!(committed.retains_state());

        let create = |source, target, slot| {
            CarrierCommitEffect::new(
                RevisionId::new(source),
                RevisionId::new(target),
                vec![CarrierMutation::Create {
                    new: Arc::new(Carrier::new_relation_occurrence(
                        relations[0],
                        Arc::new(vec![Value::I64(0)]),
                        RevisionId::new(target),
                        StableRowHandle {
                            slot,
                            generation: 0,
                        },
                        Arc::from([]),
                    )),
                }],
            )
        };

        let first = committed
            .observe(&create(1, 2, 0), &context, &registry)
            .unwrap();
        assert_eq!(first.removed[0].row().unwrap(), &vec![Value::I64(0)]);
        assert_eq!(first.inserted[0].row().unwrap(), &vec![Value::I64(1)]);

        let mut rolled_back = committed.clone();
        let candidate = rolled_back
            .observe(&create(2, 3, 1), &context, &registry)
            .unwrap();
        assert_eq!(candidate.removed[0].row().unwrap(), &vec![Value::I64(1)]);
        assert_eq!(candidate.inserted[0].row().unwrap(), &vec![Value::I64(2)]);

        let second = committed
            .observe(&create(2, 3, 2), &context, &registry)
            .unwrap();
        assert_eq!(second.removed[0].row().unwrap(), &vec![Value::I64(1)]);
        assert_eq!(second.inserted[0].row().unwrap(), &vec![Value::I64(2)]);
    }

    #[test]
    #[ignore = "PASS652 retained-owner release benchmark; run explicitly"]
    fn benchmark_gamma_retained_owner_against_full_source_rebuild() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        let row_count = 20_000_usize;
        model.relations.insert(
            relations[0],
            (0..row_count).map(|_| vec![Value::I64(0)]).collect(),
        );
        model.relations.insert(
            relations[1],
            (0..row_count).map(|_| vec![Value::I64(0)]).collect(),
        );
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .unwrap();
        let iterations = 200_usize;

        let retained_started = std::time::Instant::now();
        for iteration in 0..iterations {
            let mut candidate = std::hint::black_box(plan.clone());
            let effect = CarrierCommitEffect::new(
                RevisionId::new((iteration + 1) as u64),
                RevisionId::new((iteration + 2) as u64),
                vec![CarrierMutation::Create {
                    new: Arc::new(Carrier::new_relation_occurrence(
                        relations[0],
                        Arc::new(vec![Value::I64(0)]),
                        RevisionId::new((iteration + 2) as u64),
                        StableRowHandle {
                            slot: row_count + iteration,
                            generation: 0,
                        },
                        Arc::from([]),
                    )),
                }],
            );
            std::hint::black_box(candidate.observe(&effect, &context, &registry).unwrap());
        }
        let retained = retained_started.elapsed();

        let rebuild_started = std::time::Instant::now();
        for _ in 0..iterations {
            std::hint::black_box(
                WorkloadSelectedObservationPlan::compile_workload_selected(
                    &query, &model, &context, &registry,
                )
                .unwrap()
                .unwrap(),
            );
        }
        let rebuild = rebuild_started.elapsed();
        eprintln!(
            "PASS652_CONT21_BENCH|rows_per_side={row_count}|iterations={iterations}|retained_us_per={:.3}|rebuild_us_per={:.3}|speedup={:.2}x",
            retained.as_secs_f64() * 1e6 / iterations as f64,
            rebuild.as_secs_f64() * 1e6 / iterations as f64,
            rebuild.as_secs_f64() / retained.as_secs_f64(),
        );
    }

    #[test]
    fn workload_selected_gamma_count_consumes_two_way_carrier_commit_without_factor() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        model
            .relations
            .insert(relations[0], vec![vec![Value::I64(0)]]);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("2-way global Count must select the Gamma sufficient statistic");
        let new = Arc::new(Carrier::new_relation_occurrence(
            relations[0],
            Arc::new(vec![Value::I64(0)]),
            RevisionId::new(2),
            StableRowHandle {
                slot: 1,
                generation: 0,
            },
            Arc::from([]),
        ));
        let effect = plan
            .observe(
                &CarrierCommitEffect::new(
                    RevisionId::new(1),
                    RevisionId::new(2),
                    vec![CarrierMutation::Create { new }],
                ),
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(effect.removed[0].row().unwrap(), &vec![Value::I64(1)]);
        assert_eq!(effect.inserted[0].row().unwrap(), &vec![Value::I64(2)]);
    }

    #[test]
    fn cont1118_retained_count_schema_rebind_without_join_materialization() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        let n = 4096;
        for relation in relations {
            model
                .relations
                .insert(relation, vec![vec![Value::I64(0)]; n]);
        }
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .unwrap();
        plan.bind_revision(RevisionId::new(1)).unwrap();
        assert_eq!(
            plan.retained_count_output1118(&context)
                .unwrap()
                .unwrap()
                .rows(),
            &[vec![Value::I64((n * n) as i64)]]
        );
        let mut target = context.clone();
        target.schema.revision = kernel_types::SchemaRevisionId::new(99);
        let mut rebound = plan
            .rebind_passthrough_schema1118(&query, &context, &target, &registry, RevisionId::new(2))
            .unwrap()
            .unwrap();
        let mut wrong = query.clone();
        if let RelExpr::Group { input, .. } = &mut wrong {
            if let RelExpr::JoinEq { right, .. } = input.as_mut() {
                *right = Box::new(RelExpr::Scan(relations[0]));
            }
        }
        assert!(
            plan.rebind_passthrough_schema1118(
                &wrong,
                &context,
                &target,
                &registry,
                RevisionId::new(2)
            )
            .unwrap()
            .is_none()
        );
        let added = Arc::new(Carrier::new_relation_occurrence(
            relations[1],
            Arc::new(vec![Value::I64(0)]),
            RevisionId::new(3),
            StableRowHandle {
                slot: n,
                generation: 0,
            },
            Arc::from([]),
        ));
        rebound
            .observe(
                &CarrierCommitEffect::new(
                    RevisionId::new(2),
                    RevisionId::new(3),
                    vec![CarrierMutation::Create { new: added }],
                ),
                &target,
                &registry,
            )
            .unwrap();
        assert_eq!(
            rebound
                .retained_count_output1118(&target)
                .unwrap()
                .unwrap()
                .rows(),
            &[vec![Value::I64((n * (n + 1)) as i64)]]
        );
        assert_eq!(
            plan.retained_count_output1118(&context)
                .unwrap()
                .unwrap()
                .rows(),
            &[vec![Value::I64((n * n) as i64)]]
        );
        assert!(rebound.retained_count_output1118(&context).is_err());
    }

    #[test]
    fn shared_gamma_exact_successor_is_capability_gated_and_structurally_bound() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        model
            .relations
            .insert(relations[0], vec![vec![Value::I64(0)]]);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("global join Count must select SharedGamma");
        assert!(plan.supports_exact_successor());
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Create {
                new: Arc::new(Carrier::new_relation_occurrence(
                    relations[0],
                    Arc::new(vec![Value::I64(0)]),
                    RevisionId::new(2),
                    StableRowHandle {
                        slot: 1,
                        generation: 0,
                    },
                    Arc::from([]),
                )),
            }],
        );
        let effect = plan.observe(&commit, &context, &registry).unwrap();
        let current = RelationValue::Set {
            rows: vec![vec![Value::I64(1)]],
            column_equivalences: vec![eq],
        };
        assert_eq!(
            plan.exact_successor_from_effect(&current, &effect).unwrap(),
            Some(RelationValue::Set {
                rows: vec![vec![Value::I64(2)]],
                column_equivalences: vec![eq],
            })
        );
        let wrong_current = RelationValue::Set {
            rows: vec![vec![Value::I64(99)]],
            column_equivalences: vec![eq],
        };
        assert_eq!(
            plan.exact_successor_from_effect(&wrong_current, &effect),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
    }

    #[test]
    fn blocker_claims_fail_closed_exact_bag_successor_capability() {
        let (context, registry, _eq, relations, mut model) = factor_fixture();
        model
            .relations
            .insert(relations[0], vec![vec![Value::I64(0)], vec![Value::I64(1)]]);
        model
            .relations
            .insert(relations[1], vec![vec![Value::I64(1)]]);
        let query = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
        };
        let plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("Difference must select blocker");
        assert!(plan.supports_exact_successor());
        let exact = CarrierObservationEffect {
            inserted: Vec::new(),
            removed: vec![ObservationRow::Derived(Arc::new(vec![Value::I64(0)]))],
            result_type: query.typecheck(&context, &registry).unwrap(),
        };
        assert_eq!(
            plan.exact_successor_from_effect(
                &RelationValue::Bag(vec![vec![Value::I64(0)]]),
                &exact,
            )
            .unwrap(),
            Some(RelationValue::Bag(Vec::new())),
        );
        let mismatched = CarrierObservationEffect {
            inserted: Vec::new(),
            removed: vec![ObservationRow::Derived(Arc::new(vec![Value::I64(99)]))],
            result_type: exact.result_type.clone(),
        };
        assert_eq!(
            plan.exact_successor_from_effect(
                &RelationValue::Bag(vec![vec![Value::I64(0)]]),
                &mismatched,
            )
            .unwrap(),
            None,
        );
    }

    #[test]
    fn blocker_exact_bag_successor_handles_duplicates_and_fails_closed_on_representation_miss() {
        let result_type = RelType {
            columns: vec![kernel_schema::TypeExpr::Scalar(
                kernel_schema::ScalarType::I64,
            )],
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences: vec![],
            },
        };
        let current = RelationValue::Bag(vec![
            vec![Value::I64(1)],
            vec![Value::I64(1)],
            vec![Value::I64(2)],
        ]);
        let effect = CarrierObservationEffect {
            inserted: vec![ObservationRow::Derived(Arc::new(vec![Value::I64(3)]))],
            removed: vec![
                ObservationRow::Derived(Arc::new(vec![Value::I64(1)])),
                ObservationRow::Derived(Arc::new(vec![Value::I64(1)])),
            ],
            result_type: result_type.clone(),
        };
        assert_eq!(
            blocker_exact_bag_successor(&current, &effect).unwrap(),
            Some(RelationValue::Bag(vec![
                vec![Value::I64(2)],
                vec![Value::I64(3)],
            ])),
        );

        let coarse_representation_miss = CarrierObservationEffect {
            inserted: Vec::new(),
            removed: vec![ObservationRow::Derived(Arc::new(vec![Value::Text(
                "alpha".into(),
            )]))],
            result_type: RelType {
                columns: vec![kernel_schema::TypeExpr::Scalar(
                    kernel_schema::ScalarType::Text,
                )],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![],
                },
            },
        };
        assert_eq!(
            blocker_exact_bag_successor(
                &RelationValue::Bag(vec![vec![Value::Text("Alpha".into())]]),
                &coarse_representation_miss,
            )
            .unwrap(),
            None,
        );
    }

    #[test]
    fn consuming_observation_delivery_moves_unique_derived_rows() {
        let row = Arc::new(vec![Value::I64(7)]);
        let effect = CarrierObservationEffect {
            inserted: vec![ObservationRow::Derived(Arc::clone(&row))],
            removed: Vec::new(),
            result_type: RelType {
                columns: vec![kernel_schema::TypeExpr::Scalar(
                    kernel_schema::ScalarType::I64,
                )],
                semantics: kernel_schema::RelationSemantics::Bag {
                    column_equivalences: vec![],
                },
            },
        };
        drop(row);
        let delta = effect.into_relation_delta().unwrap();
        assert_eq!(delta.inserted, vec![vec![Value::I64(7)]]);
    }

    #[test]
    fn workload_selected_gamma_retains_state_across_commits_and_candidate_rollback() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        model
            .relations
            .insert(relations[0], vec![vec![Value::I64(0)]]);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let mut committed = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("Gamma Count must have a retained producer");
        assert!(committed.retains_state());

        let create = |source, target, slot| {
            CarrierCommitEffect::new(
                RevisionId::new(source),
                RevisionId::new(target),
                vec![CarrierMutation::Create {
                    new: Arc::new(Carrier::new_relation_occurrence(
                        relations[0],
                        Arc::new(vec![Value::I64(0)]),
                        RevisionId::new(target),
                        StableRowHandle {
                            slot,
                            generation: 0,
                        },
                        Arc::from([]),
                    )),
                }],
            )
        };

        let first = committed
            .observe(&create(1, 2, 1), &context, &registry)
            .unwrap();
        assert_eq!(first.removed[0].row().unwrap(), &vec![Value::I64(1)]);
        assert_eq!(first.inserted[0].row().unwrap(), &vec![Value::I64(2)]);

        let mut rolled_back_candidate = committed.clone();
        let candidate = rolled_back_candidate
            .observe(&create(2, 3, 2), &context, &registry)
            .unwrap();
        assert_eq!(candidate.removed[0].row().unwrap(), &vec![Value::I64(2)]);
        assert_eq!(candidate.inserted[0].row().unwrap(), &vec![Value::I64(3)]);

        let second = committed
            .observe(&create(2, 3, 3), &context, &registry)
            .unwrap();
        assert_eq!(second.removed[0].row().unwrap(), &vec![Value::I64(2)]);
        assert_eq!(second.inserted[0].row().unwrap(), &vec![Value::I64(3)]);
    }

    #[test]
    fn workload_selected_gamma_self_join_updates_both_aliases_atomically() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        model
            .relations
            .insert(relations[0], vec![vec![Value::I64(0)]]);
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[0])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("self-join Count must select one atomic Gamma statistic");
        let new = Arc::new(Carrier::new_relation_occurrence(
            relations[0],
            Arc::new(vec![Value::I64(0)]),
            RevisionId::new(2),
            StableRowHandle {
                slot: 1,
                generation: 0,
            },
            Arc::from([]),
        ));
        let effect = plan
            .observe(
                &CarrierCommitEffect::new(
                    RevisionId::new(1),
                    RevisionId::new(2),
                    vec![CarrierMutation::Create { new }],
                ),
                &context,
                &registry,
            )
            .unwrap();
        assert_eq!(effect.removed[0].row().unwrap(), &vec![Value::I64(1)]);
        assert_eq!(effect.inserted[0].row().unwrap(), &vec![Value::I64(4)]);
    }
    #[test]
    fn cont1119_signed_migration_self_join_distinct_alias_columns() {
        use kernel_schema::{RelationDef, RelationSemantics, ScalarType, TypeExpr};
        let (mut context, registry, eq, _, mut model) = factor_fixture();
        let relation = SemanticId::new(8_801_199);
        context
            .schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq; 2],
                },
            })
            .unwrap();
        let row = |a, b| vec![Value::I64(a), Value::I64(b)];
        let query = RelExpr::Group {
            input: Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relation)),
                right: Box::new(RelExpr::Scan(relation)),
                left_column: 0,
                right_column: 1,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let mut rows = vec![row(1, 2), row(2, 1), row(2, 2), row(3, 1)];
        model.relations.insert(relation, rows.clone());
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .unwrap();
        let mut revision = RevisionId::new(1);
        plan.bind_revision(revision).unwrap();
        assert!(
            plan.certifies_migration_derivative1119(&query, &context, &registry)
                .unwrap()
        );
        for (removed, inserted) in [
            (
                vec![row(1, 2), row(2, 2)],
                vec![row(1, 1), row(3, 2), row(3, 3)],
            ),
            (
                vec![row(2, 1), row(3, 1), row(1, 1)],
                vec![row(4, 5), row(5, 4), row(4, 4)],
            ),
            (vec![row(3, 2), row(3, 3)], vec![row(4, 4), row(5, 5)]),
        ] {
            let prior = plan.clone();
            let prior_value = query.evaluate(&model, &context, &registry).unwrap();
            let next = RevisionId::new(revision.raw() + 1);
            plan = plan
                .advance_migration_rows1119(&query, revision, next, &context, &registry, |visit| {
                    for row in &removed {
                        visit(relation, false, row)?;
                    }
                    for row in &inserted {
                        visit(relation, true, row)?;
                    }
                    Ok(())
                })
                .unwrap()
                .unwrap();
            for row in &removed {
                rows.remove(rows.iter().position(|r| r == row).unwrap());
            }
            rows.extend(inserted);
            model.relations.insert(relation, rows.clone());
            assert_eq!(
                plan.retained_count_output1118(&context).unwrap().unwrap(),
                query.evaluate(&model, &context, &registry).unwrap()
            );
            assert_eq!(
                prior.retained_count_output1118(&context).unwrap().unwrap(),
                prior_value
            );
            assert_eq!(plan.bound_revision(), Some(next));
            revision = next;
        }
    }

    #[test]
    fn cont1120_antijoin_count_zero_crossing_native_mass() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        let query = RelExpr::Group {
            input: Box::new(RelExpr::AntiJoin {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            }),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let row = |v| vec![Value::I64(v)];
        let n = 4096_usize;
        model.relations.insert(relations[0], vec![row(7); n]);
        model.relations.insert(relations[1], vec![row(7)]);
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .unwrap();
        assert!(
            matches!(&plan.producer, WorkloadSelectedObservationProducer::SharedGamma(gamma) if gamma.law == GammaCountLaw1120::AntiJoin)
        );
        plan.bind_revision(RevisionId::new(1)).unwrap();
        assert!(
            plan.certifies_migration_derivative1119(&query, &context, &registry)
                .unwrap()
        );
        let mut revision = RevisionId::new(1);
        for batch in [
            vec![(relations[1], false, 7)],
            vec![(relations[1], true, 7), (relations[0], true, 8)],
            vec![
                (relations[0], false, 7),
                (relations[1], false, 7),
                (relations[1], true, 8),
            ],
            vec![(relations[1], true, 7)],
        ] {
            let old = plan.retained_count_output1118(&context).unwrap().unwrap();
            let before = query.evaluate(&model, &context, &registry).unwrap();
            assert_eq!(old, before);
            let next = RevisionId::new(revision.raw() + 1);
            let prior = plan.clone();
            plan = plan
                .advance_migration_rows1119(&query, revision, next, &context, &registry, |visit| {
                    for &(r, insert, v) in &batch {
                        visit(r, insert, &row(v))?;
                    }
                    Ok(())
                })
                .unwrap()
                .unwrap();
            for (r, insert, v) in batch {
                let rows = model.relations.get_mut(&r).unwrap();
                if insert {
                    rows.push(row(v));
                } else {
                    rows.remove(rows.iter().position(|x| x == &row(v)).unwrap());
                }
            }
            assert_eq!(
                plan.retained_count_output1118(&context).unwrap().unwrap(),
                query.evaluate(&model, &context, &registry).unwrap()
            );
            assert_eq!(
                prior.retained_count_output1118(&context).unwrap().unwrap(),
                before
            );
            revision = next;
        }
        let mut join = query.clone();
        if let RelExpr::Group { input, .. } = &mut join {
            *input = Box::new(RelExpr::JoinEq {
                left: Box::new(RelExpr::Scan(relations[0])),
                right: Box::new(RelExpr::Scan(relations[1])),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            });
        }
        assert!(
            !plan
                .certifies_migration_derivative1119(&join, &context, &registry)
                .unwrap()
        );
    }

    #[test]
    fn cont1120_single_selected_producer_is_not_seeded_twice() {
        use std::cell::Cell;
        struct CountReads<'a> {
            model: &'a FiniteModel,
            visits: Cell<usize>,
        }
        impl RelationReadSource for CountReads<'_> {
            fn visit_rows(
                &self,
                relation: SemanticId,
                visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
            ) -> Result<(), RelQueryError> {
                self.visits.set(self.visits.get() + 1);
                self.model.visit_rows(relation, visitor)
            }
            fn row_count(&self, relation: SemanticId) -> Result<usize, RelQueryError> {
                self.model.row_count(relation)
            }
        }
        let (context, registry, eq, relations, mut model) = factor_fixture();
        for relation in relations {
            model
                .relations
                .insert(relation, vec![vec![Value::I64(7)]; 8]);
        }
        let source = CountReads {
            model: &model,
            visits: Cell::new(0),
        };
        let join = |left, right| RelExpr::JoinEq {
            left: Box::new(left),
            right: Box::new(right),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let factor = RelExpr::Group {
            input: Box::new(join(
                join(RelExpr::Scan(relations[0]), RelExpr::Scan(relations[1])),
                RelExpr::Scan(relations[2]),
            )),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let plan = WorkloadSelectedObservationPlan::compile_workload_selected_from_source(
            &factor, &source, &context, &registry,
        )
        .unwrap()
        .unwrap();
        assert!(matches!(
            &plan.producer,
            WorkloadSelectedObservationProducer::Factor(..)
        ));
        assert_eq!(source.visits.get(), 3, "selected Factor owner seeded again");
        source.visits.set(0);
        let anti = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let plan = WorkloadSelectedObservationPlan::compile_workload_selected_from_source(
            &anti, &source, &context, &registry,
        )
        .unwrap()
        .unwrap();
        assert!(matches!(
            &plan.producer,
            WorkloadSelectedObservationProducer::Blocker(_)
        ));
        assert_eq!(
            source.visits.get(),
            2,
            "selected Blocker owner seeded again"
        );
        // Multirow chronology remains a distinct capability and is not waived.
        assert!(
            plan.certifies_migration_derivative1119(&anti, &context, &registry)
                .unwrap()
        );
    }

    #[test]
    fn cont1120_factor_global_count_signed_rows_without_join_expansion() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        let join = |left, right| RelExpr::JoinEq {
            left: Box::new(left),
            right: Box::new(right),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let query = RelExpr::Group {
            input: Box::new(join(
                join(RelExpr::Scan(relations[0]), RelExpr::Scan(relations[1])),
                RelExpr::Scan(relations[1]),
            )),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        let row = |v| vec![Value::I64(v)];
        let n = 4096_i64;
        model
            .relations
            .insert(relations[0], vec![row(7); n as usize]);
        model
            .relations
            .insert(relations[1], vec![row(7); n as usize]);
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .unwrap();
        assert!(matches!(
            &plan.producer,
            WorkloadSelectedObservationProducer::Factor(..)
        ));
        plan.bind_revision(RevisionId::new(1)).unwrap();
        assert!(
            plan.certifies_migration_derivative1119(&query, &context, &registry)
                .unwrap()
        );
        let count = |plan: &WorkloadSelectedObservationPlan| {
            plan.retained_count_output1118(&context)
                .unwrap()
                .unwrap()
                .rows()[0][0]
                .clone()
        };
        assert_eq!(count(&plan), Value::I64(n * n * n));
        let next = plan
            .clone()
            .advance_migration_rows1119(
                &query,
                RevisionId::new(1),
                RevisionId::new(2),
                &context,
                &registry,
                |visit| {
                    visit(relations[0], false, &row(7))?;
                    visit(relations[0], true, &row(8))?;
                    visit(relations[1], false, &row(7))?;
                    visit(relations[1], true, &row(8))?;
                    visit(relations[1], true, &row(7))?;
                    Ok(())
                },
            )
            .unwrap()
            .unwrap();
        assert_eq!(count(&next), Value::I64((n - 1) * n * n + 1));
        assert_eq!(count(&plan), Value::I64(n * n * n));
        assert_eq!(next.bound_revision(), Some(RevisionId::new(2)));
        assert!(
            next.clone()
                .advance_migration_rows1119(
                    &query,
                    RevisionId::new(1),
                    RevisionId::new(3),
                    &context,
                    &registry,
                    |_| panic!("stale callback")
                )
                .unwrap()
                .is_none()
        );
        let wrong = RelExpr::Group {
            input: Box::new(join(
                join(RelExpr::Scan(relations[0]), RelExpr::Scan(relations[1])),
                RelExpr::Scan(relations[2]),
            )),
            group_columns: vec![],
            group_equivalences: vec![],
            aggregate: crate::AggregateSpec::Count {
                result_equivalence: eq,
            },
        };
        assert!(
            !next
                .certifies_migration_derivative1119(&wrong, &context, &registry)
                .unwrap()
        );
        assert!(
            next.clone()
                .advance_migration_rows1119(
                    &wrong,
                    RevisionId::new(2),
                    RevisionId::new(3),
                    &context,
                    &registry,
                    |_| panic!("foreign callback")
                )
                .unwrap()
                .is_none()
        );
        // A failed signed transition cannot mutate the previous persistent owner.
        assert!(
            next.clone()
                .advance_migration_rows1119(
                    &query,
                    RevisionId::new(2),
                    RevisionId::new(3),
                    &context,
                    &registry,
                    |visit| {
                        visit(relations[0], true, &row(9))?;
                        visit(relations[1], false, &row(999))
                    }
                )
                .is_err()
        );
        assert_eq!(count(&next), Value::I64((n - 1) * n * n + 1));
        // Differential independent finite oracle, including an empty group.
        model
            .relations
            .insert(relations[0], vec![row(1), row(1), row(2)]);
        model
            .relations
            .insert(relations[1], vec![row(1), row(2), row(2)]);
        let mut small = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .unwrap();
        small.bind_revision(RevisionId::new(1)).unwrap();
        let mut revision = RevisionId::new(1);
        for batch in [
            vec![
                (relations[0], false, 1),
                (relations[1], false, 1),
                (relations[1], true, 2),
            ],
            vec![(relations[0], false, 2)],
            vec![(relations[0], true, 2), (relations[1], true, 1)],
        ] {
            let target = RevisionId::new(revision.raw() + 1);
            small = small
                .advance_migration_rows1119(
                    &query,
                    revision,
                    target,
                    &context,
                    &registry,
                    |visit| {
                        for &(r, insert, v) in &batch {
                            visit(r, insert, &row(v))?;
                        }
                        Ok(())
                    },
                )
                .unwrap()
                .unwrap();
            for (r, insert, v) in batch {
                let rows = model.relations.get_mut(&r).unwrap();
                if insert {
                    rows.push(row(v));
                } else {
                    rows.remove(rows.iter().position(|a| a == &row(v)).unwrap());
                }
            }
            assert_eq!(
                small.retained_count_output1118(&context).unwrap().unwrap(),
                query.evaluate(&model, &context, &registry).unwrap()
            );
            revision = target;
        }
    }

    #[test]
    fn workload_selected_difference_blocker_consumes_carrier_commit_and_preserves_rollback() {
        let (context, registry, _eq, relations, mut model) = factor_fixture();
        model
            .relations
            .insert(relations[0], vec![vec![Value::I64(0)], vec![Value::I64(1)]]);
        model
            .relations
            .insert(relations[1], vec![vec![Value::I64(1)]]);
        let query = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
        };
        let mut committed = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("forest-selected Difference blocker must have a Carrier producer");
        assert!(committed.retains_state());

        let create_right_zero = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Create {
                new: Arc::new(Carrier::new_relation_occurrence(
                    relations[1],
                    Arc::new(vec![Value::I64(0)]),
                    RevisionId::new(2),
                    StableRowHandle {
                        slot: 1,
                        generation: 0,
                    },
                    Arc::from([]),
                )),
            }],
        );
        let mut candidate = committed.clone();
        let rollback = candidate
            .observe(&create_right_zero, &context, &registry)
            .unwrap();
        assert_eq!(rollback.removed[0].row().unwrap(), &vec![Value::I64(0)]);
        assert!(rollback.inserted.is_empty());

        let committed_effect = committed
            .observe(&create_right_zero, &context, &registry)
            .unwrap();
        assert_eq!(
            committed_effect.removed[0].row().unwrap(),
            &vec![Value::I64(0)]
        );

        let delete_right_one = CarrierCommitEffect::new(
            RevisionId::new(2),
            RevisionId::new(3),
            vec![CarrierMutation::Delete {
                source: kernel_semantics::SourceOccurrenceHandle::new(
                    RevisionId::new(2),
                    CarrierOwner::Relation(relations[1]),
                    StableRowHandle {
                        slot: 0,
                        generation: 0,
                    },
                ),
                old: Arc::new(Carrier::new_relation_occurrence(
                    relations[1],
                    Arc::new(vec![Value::I64(1)]),
                    RevisionId::new(2),
                    StableRowHandle {
                        slot: 0,
                        generation: 0,
                    },
                    Arc::from([]),
                )),
            }],
        );
        let resurrected = committed
            .observe(&delete_right_one, &context, &registry)
            .unwrap();
        assert_eq!(resurrected.inserted[0].row().unwrap(), &vec![Value::I64(1)]);
        assert!(resurrected.removed.is_empty());
    }

    #[test]
    fn cont352_blocker_bootstrap_consumes_borrowed_source_and_rejects_reader_failure() {
        let (context, registry, _eq, relations, mut model) = factor_fixture();
        model
            .relations
            .insert(relations[0], vec![vec![Value::I64(0)], vec![Value::I64(1)]]);
        model
            .relations
            .insert(relations[1], vec![vec![Value::I64(1)]]);

        struct Borrowed<'a> {
            model: &'a FiniteModel,
            override_right: SemanticId,
            fail: bool,
        }
        impl RelationReadSource for Borrowed<'_> {
            fn visit_rows(
                &self,
                relation: SemanticId,
                visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
            ) -> Result<(), RelQueryError> {
                if relation == self.override_right {
                    if self.fail {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    return visitor(&[Value::I64(0)]);
                }
                self.model.visit_rows(relation, visitor)
            }

            fn row_count(&self, relation: SemanticId) -> Result<usize, RelQueryError> {
                if relation == self.override_right {
                    if self.fail {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    return Ok(1);
                }
                self.model.row_count(relation)
            }
        }

        let query = RelExpr::Difference {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
        };
        let borrowed = Borrowed {
            model: &model,
            override_right: relations[1],
            fail: false,
        };
        let mut from_root = WorkloadSelectedObservationPlan::compile_workload_selected_from_source(
            &query, &borrowed, &context, &registry,
        )
        .unwrap()
        .expect("Difference must retain its selected blocker");
        let mut from_model = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("same blocker selection for mathematical oracle");
        let commit = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Create {
                new: Arc::new(Carrier::new_relation_occurrence(
                    relations[1],
                    Arc::new(vec![Value::I64(0)]),
                    RevisionId::new(2),
                    StableRowHandle {
                        slot: 1,
                        generation: 0,
                    },
                    Arc::from([]),
                )),
            }],
        );
        let physical_effect = from_root.observe(&commit, &context, &registry).unwrap();
        let model_effect = from_model.observe(&commit, &context, &registry).unwrap();
        assert!(
            physical_effect.is_empty(),
            "physical right-class already blocks zero"
        );
        assert_eq!(
            model_effect.removed.len(),
            1,
            "old model right-class blocks one"
        );
        assert_eq!(model_effect.removed[0].row().unwrap(), &vec![Value::I64(0)]);

        let broken = Borrowed {
            fail: true,
            ..borrowed
        };
        assert!(matches!(
            WorkloadSelectedObservationPlan::compile_workload_selected_from_source(
                &query, &broken, &context, &registry,
            ),
            Err(RelQueryError::InconsistentIncrementalDelta),
        ));
    }

    #[test]
    fn workload_selected_antijoin_blocker_tracks_zero_crossing_from_carrier() {
        let (context, registry, eq, relations, mut model) = factor_fixture();
        model
            .relations
            .insert(relations[0], vec![vec![Value::I64(0)], vec![Value::I64(1)]]);
        model
            .relations
            .insert(relations[1], vec![vec![Value::I64(1)]]);
        let query = RelExpr::AntiJoin {
            left: Box::new(RelExpr::Scan(relations[0])),
            right: Box::new(RelExpr::Scan(relations[1])),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        };
        let mut plan = WorkloadSelectedObservationPlan::compile_workload_selected(
            &query, &model, &context, &registry,
        )
        .unwrap()
        .expect("forest-selected AntiJoin blocker must have a Carrier producer");
        assert!(plan.retains_state());

        let block_zero = CarrierCommitEffect::new(
            RevisionId::new(1),
            RevisionId::new(2),
            vec![CarrierMutation::Create {
                new: Arc::new(Carrier::new_relation_occurrence(
                    relations[1],
                    Arc::new(vec![Value::I64(0)]),
                    RevisionId::new(2),
                    StableRowHandle {
                        slot: 1,
                        generation: 0,
                    },
                    Arc::from([]),
                )),
            }],
        );
        let blocked = plan.observe(&block_zero, &context, &registry).unwrap();
        assert_eq!(blocked.removed[0].row().unwrap(), &vec![Value::I64(0)]);
        assert!(blocked.inserted.is_empty());

        let unblock_one = CarrierCommitEffect::new(
            RevisionId::new(2),
            RevisionId::new(3),
            vec![CarrierMutation::Delete {
                source: kernel_semantics::SourceOccurrenceHandle::new(
                    RevisionId::new(2),
                    CarrierOwner::Relation(relations[1]),
                    StableRowHandle {
                        slot: 0,
                        generation: 0,
                    },
                ),
                old: Arc::new(Carrier::new_relation_occurrence(
                    relations[1],
                    Arc::new(vec![Value::I64(1)]),
                    RevisionId::new(2),
                    StableRowHandle {
                        slot: 0,
                        generation: 0,
                    },
                    Arc::from([]),
                )),
            }],
        );
        let unblocked = plan.observe(&unblock_one, &context, &registry).unwrap();
        assert_eq!(unblocked.inserted[0].row().unwrap(), &vec![Value::I64(1)]);
        assert!(unblocked.removed.is_empty());
    }
    #[test]
    fn observation_plan_revision_binding_rejects_incompatible_lineage_before_mutation() {
        let (context, registry, _text_eq, relation, _) = setup();
        let mut plan = WorkloadSelectedObservationPlan::compile_linear(
            &RelExpr::Scan(relation),
            &context,
            &registry,
        )
        .unwrap()
        .unwrap();
        plan.bind_revision(RevisionId::new(10)).unwrap();
        let wrong = CarrierCommitEffect::new(
            RevisionId::new(9),
            RevisionId::new(11),
            Vec::<CarrierMutation>::new(),
        );
        assert_eq!(
            plan.observe(&wrong, &context, &registry),
            Err(RelQueryError::RevisionBindingMismatch)
        );
        assert_eq!(plan.bound_revision(), Some(RevisionId::new(10)));

        let correct = CarrierCommitEffect::new(
            RevisionId::new(10),
            RevisionId::new(11),
            Vec::<CarrierMutation>::new(),
        );
        assert!(
            plan.observe(&correct, &context, &registry)
                .unwrap()
                .is_empty()
        );
        assert_eq!(plan.bound_revision(), Some(RevisionId::new(11)));
    }
}
