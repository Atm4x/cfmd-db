use std::collections::{BTreeMap, BTreeSet};

use kernel_aggregate::ExactF64Sum;
use kernel_exact::{ExactInteger, ExactNatural};
use kernel_model::{FiniteModel, Value};
use kernel_persistent::{PersistentOrdMap, PersistentOrdSet};
use kernel_schema::SemanticContext;
use kernel_semantics::{
    CanonicalEqKey, CanonicalOrderKey, CarrierCommitEffect, ResolvedPrimitiveEquivalence,
    ResolvedPrimitiveOrdering, SemanticRegistry,
};
use kernel_types::SemanticId;

use super::{
    FactorBoundaryCapability, FactorDecompositionStats, FactorDecompositionWitness, FactorInputId,
    FactorMassSeedCatalog, FactorMeasure, FactorObservable, FactorOverlayCapability,
    FactorPayloadCapability, FactorProgram, FactorStateCapability, FactorVariableId, count_i64,
    exact_f64_measure, factor_mass_seed_binding, separator_tuple,
};
use crate::{
    OrderDirection, RelExpr, RelQueryError, RelType, RelationDelta, RelationReadSource,
    RelationValue,
};

const MAX_PERSISTENT_FACTOR_WIDTH: usize = 8;
const MAX_PERSISTENT_SEPARATOR_COORDINATES: usize = 96;
const MAX_PERSISTENT_TABLE_ROWS: usize = 1 << 20;
const MAX_PERSISTENT_RETAINED_UNITS: u64 = 1 << 24;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct FactorTableKey(Box<[CanonicalEqKey]>);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct FactorPayloadValue {
    count: ExactNatural,
    sum: ExactF64Sum,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct SignedFactorPayloadValue {
    count: ExactInteger,
    sum: ExactF64Sum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PersistentFactorTable {
    scope: Box<[FactorVariableId]>,
    rows: PersistentOrdMap<FactorTableKey, FactorPayloadValue>,
    indexes:
        PersistentOrdMap<FactorVariableId, PersistentOrdMap<CanonicalEqKey, Box<[FactorTableKey]>>>,
    total: FactorPayloadValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PersistentFactorProjectionWitness {
    boundary: Box<[FactorVariableId]>,
    payloads: PersistentOrdMap<FactorTableKey, FactorPayloadValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SignedFactorTable {
    scope: Box<[FactorVariableId]>,
    rows: BTreeMap<FactorTableKey, SignedFactorPayloadValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorIngressAtom {
    input: FactorInputId,
    key: Box<[CanonicalEqKey]>,
    signed_count: i64,
    signed_measure: Option<ExactF64Sum>,
}

impl FactorIngressAtom {
    #[must_use]
    pub fn multiplicity(input: FactorInputId, key: Vec<CanonicalEqKey>, signed_count: i64) -> Self {
        Self {
            input,
            key: key.into_boxed_slice(),
            signed_count,
            signed_measure: None,
        }
    }

    pub fn measured_multiplicity(
        input: FactorInputId,
        key: Vec<CanonicalEqKey>,
        signed_count: i64,
        measure: f64,
    ) -> Result<Self, RelQueryError> {
        let mut signed_measure = ExactF64Sum::default();
        let multiplicity = signed_count.unsigned_abs();
        if signed_count < 0 {
            signed_measure
                .remove_many(measure, multiplicity)
                .map_err(RelQueryError::from)?;
        } else {
            signed_measure
                .add_many(measure, multiplicity)
                .map_err(RelQueryError::from)?;
        }
        Ok(Self {
            input,
            key: key.into_boxed_slice(),
            signed_count,
            signed_measure: Some(signed_measure),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FactorIngressEffect {
    atoms: Box<[FactorIngressAtom]>,
}

impl FactorIngressEffect {
    #[must_use]
    pub fn new(atoms: Vec<FactorIngressAtom>) -> Self {
        Self {
            atoms: atoms.into_boxed_slice(),
        }
    }

    #[must_use]
    pub fn atoms(&self) -> &[FactorIngressAtom] {
        &self.atoms
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FactorRootEffectRow {
    key: FactorTableKey,
    before: FactorPayloadValue,
    signed: SignedFactorPayloadValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorRootEffect {
    scope: Box<[FactorVariableId]>,
    rows: Box<[FactorRootEffectRow]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactorProjectionValue {
    Support,
    Count(i64),
    ExactF64SumBits(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorProjectionChange {
    pub key: Box<[CanonicalEqKey]>,
    pub before: Option<FactorProjectionValue>,
    pub after: Option<FactorProjectionValue>,
}

impl FactorRootEffect {
    fn empty(scope: Box<[FactorVariableId]>) -> Self {
        Self {
            scope,
            rows: Box::new([]),
        }
    }

    #[must_use]
    pub fn changed_coordinates(&self) -> usize {
        self.rows.len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PersistentFactorOrderedPayload {
    boundary: Box<[FactorVariableId]>,
    ordering: SemanticId,
    encoder: ResolvedPrimitiveOrdering,
    payloads: PersistentOrdMap<FactorTableKey, FactorPayloadValue>,
    buckets: PersistentOrdMap<CanonicalOrderKey, PersistentOrdSet<FactorTableKey>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersistentFactorState {
    program: FactorProgram,
    witness: FactorDecompositionWitness,
    stats: FactorDecompositionStats,
    sections: BTreeMap<FactorVariableId, ResolvedPrimitiveEquivalence>,
    nodes: Vec<PersistentFactorTable>,
    consumers: Box<[Option<usize>]>,
    factor_nodes_by_relation: BTreeMap<SemanticId, Box<[usize]>>,
    measure: Option<FactorMeasure>,
    ordered_payload: Option<PersistentFactorOrderedPayload>,
    projection_witnesses: BTreeMap<Box<[FactorVariableId]>, PersistentFactorProjectionWitness>,
    root_node: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersistentFactorPatch {
    nodes: Vec<PersistentFactorTable>,
    ordered_payload: Option<PersistentFactorOrderedPayload>,
    projection_witnesses: BTreeMap<Box<[FactorVariableId]>, PersistentFactorProjectionWitness>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PersistentFactorPlannedUpdate {
    patch: PersistentFactorPatch,
    root_effect: FactorRootEffect,
}

impl PersistentFactorTable {
    fn empty(scope: Box<[FactorVariableId]>) -> Self {
        Self {
            scope,
            rows: PersistentOrdMap::default(),
            indexes: PersistentOrdMap::default(),
            total: FactorPayloadValue::default(),
        }
    }

    fn retained_units(&self) -> u64 {
        let rows = u64::try_from(self.rows.len()).unwrap_or(u64::MAX);
        let indexed_copies = u64::try_from(self.scope.len()).unwrap_or(u64::MAX);
        rows.checked_mul(if self.scope.len() == 1 {
            1
        } else {
            indexed_copies.saturating_add(1)
        })
        .and_then(|units| units.checked_add(1))
        .unwrap_or(u64::MAX)
    }

    #[cfg(test)]
    fn full_retained_units_recount(&self) -> u64 {
        if self.scope.len() == 1 {
            return u64::try_from(self.rows.len())
                .unwrap_or(u64::MAX)
                .saturating_add(1);
        }
        let rows = u64::try_from(self.rows.len()).unwrap_or(u64::MAX);
        let routes = self
            .indexes
            .values()
            .flat_map(PersistentOrdMap::values)
            .map(|keys| u64::try_from(keys.len()).unwrap_or(u64::MAX))
            .fold(0_u64, u64::saturating_add);
        rows.saturating_add(routes).saturating_add(1)
    }

    #[cfg(test)]
    fn verify_retained_unit_invariant(&self) -> bool {
        if self.scope.len() == 1 {
            return self.indexes.is_empty()
                && self.retained_units() == self.full_retained_units_recount();
        }
        if self.retained_units() != self.full_retained_units_recount() {
            return false;
        }
        if self.indexes.len()
            != if self.rows.is_empty() {
                0
            } else {
                self.scope.len()
            }
        {
            return false;
        }
        for (position, variable) in self.scope.iter().enumerate() {
            let Some(index) = self.indexes.get(variable) else {
                if self.rows.is_empty() {
                    continue;
                }
                return false;
            };
            let mut observed = BTreeSet::new();
            for (coordinate, keys) in index {
                for key in keys {
                    if key.0.get(position) != Some(coordinate)
                        || !self.rows.contains_key(key)
                        || !observed.insert(key.clone())
                    {
                        return false;
                    }
                }
            }
            if observed.len() != self.rows.len() {
                return false;
            }
        }
        true
    }

    fn position(&self, variable: FactorVariableId) -> Option<usize> {
        self.scope.binary_search(&variable).ok()
    }

    #[allow(
        clippy::needless_pass_by_value,
        reason = "table insertion takes ownership on the fresh-row branch"
    )]
    fn add_payload(&mut self, key: FactorTableKey, payload: &FactorPayloadValue) -> Option<()> {
        if payload.count.is_zero() {
            return Some(());
        }
        let fresh = !self.rows.contains_key(&key);
        if let Some(existing) = self.rows.get_mut(&key) {
            existing.count.add_assign(&payload.count);
            existing.sum.merge(&payload.sum);
        } else {
            if self.rows.len() >= MAX_PERSISTENT_TABLE_ROWS {
                return None;
            }
            self.rows.insert(key.clone(), payload.clone());
        }
        if fresh {
            self.add_indexes(&key)?;
        }
        self.total.count.add_assign(&payload.count);
        self.total.sum.merge(&payload.sum);
        Some(())
    }

    fn apply_signed(
        &mut self,
        key: FactorTableKey,
        delta: &SignedFactorPayloadValue,
    ) -> Result<(), RelQueryError> {
        if delta.count.is_zero() && delta.sum == ExactF64Sum::default() {
            return Ok(());
        }
        let before = self.rows.get(&key).cloned().unwrap_or_default();
        let after = apply_signed_payload(&before, delta)?;
        let next_total = apply_signed_payload(&self.total, delta)?;
        let existed = self.rows.contains_key(&key);
        if after.count.is_zero() {
            if after.sum != ExactF64Sum::default() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if existed {
                self.rows.remove(&key);
                self.remove_indexes(&key)?;
            }
        } else {
            if !existed {
                if self.rows.len() >= MAX_PERSISTENT_TABLE_ROWS {
                    return Err(RelQueryError::TransitionEpochExhausted);
                }
                self.add_indexes(&key)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            }
            self.rows.insert(key, after);
        }
        self.total = next_total;
        Ok(())
    }

    fn add_indexes(&mut self, key: &FactorTableKey) -> Option<()> {
        if self.scope.len() == 1 {
            return Some(());
        }
        for (position, variable) in self.scope.iter().copied().enumerate() {
            let coordinate = key.0.get(position)?.clone();
            let mut index = self.indexes.get(&variable).cloned().unwrap_or_default();
            let mut keys = index
                .get(&coordinate)
                .map(|keys| keys.to_vec())
                .unwrap_or_default();
            match keys.binary_search(key) {
                Ok(_) => return None,
                Err(at) => keys.insert(at, key.clone()),
            }
            index.insert(coordinate, keys.into_boxed_slice());
            self.indexes.insert(variable, index);
        }
        Some(())
    }

    fn remove_indexes(&mut self, key: &FactorTableKey) -> Result<(), RelQueryError> {
        if self.scope.len() == 1 {
            return Ok(());
        }
        for (position, variable) in self.scope.iter().copied().enumerate() {
            let coordinate = key
                .0
                .get(position)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let mut index = self
                .indexes
                .get(&variable)
                .cloned()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let mut keys = index
                .get(coordinate)
                .map(|keys| keys.to_vec())
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let at = keys
                .binary_search(key)
                .map_err(|_| RelQueryError::InconsistentIncrementalDelta)?;
            keys.remove(at);
            if keys.is_empty() {
                index.remove(coordinate);
            } else {
                index.insert(coordinate.clone(), keys.into_boxed_slice());
            }
            if index.is_empty() {
                self.indexes.remove(&variable);
            } else {
                self.indexes.insert(variable, index);
            }
        }
        Ok(())
    }
}

impl SignedFactorTable {
    fn empty(scope: Box<[FactorVariableId]>) -> Self {
        Self {
            scope,
            rows: BTreeMap::new(),
        }
    }

    #[allow(
        clippy::needless_pass_by_value,
        reason = "signed delta rows are transient owned values"
    )]
    fn add_payload(&mut self, key: FactorTableKey, payload: SignedFactorPayloadValue) {
        let entry = self.rows.entry(key).or_default();
        entry.count.add_assign(&payload.count);
        entry.sum.merge(&payload.sum);
    }

    fn merge(&mut self, other: SignedFactorTable) -> Result<(), RelQueryError> {
        if self.scope != other.scope {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        for (key, payload) in other.rows {
            self.add_payload(key, payload);
        }
        self.rows
            .retain(|_, payload| !payload.count.is_zero() || payload.sum != ExactF64Sum::default());
        Ok(())
    }
}

impl PersistentFactorOrderedPayload {
    fn build(
        program: &FactorProgram,
        root: &PersistentFactorTable,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        let Some(ordered) = program.ordered_projection else {
            return Ok(None);
        };
        let encoder = registry.resolve_primitive_ordering(context, ordered.ordering)?;
        let mut state = Self {
            boundary: program.observable.boundary().into(),
            ordering: ordered.ordering,
            encoder,
            payloads: PersistentOrdMap::default(),
            buckets: PersistentOrdMap::default(),
        };
        for (key, payload) in project_payloads(root, &state.boundary)? {
            state.insert(key, payload, program)?;
        }
        Ok(Some(state))
    }

    fn retained_units(&self) -> u64 {
        u64::try_from(self.payloads.len())
            .ok()
            .and_then(|payloads| payloads.checked_mul(2))
            .unwrap_or(u64::MAX)
    }

    #[cfg(test)]
    fn verify_retained_unit_invariant(&self) -> bool {
        let memberships = self
            .buckets
            .values()
            .map(|keys| u64::try_from(keys.len()).unwrap_or(u64::MAX))
            .fold(0_u64, u64::saturating_add);
        let payloads = u64::try_from(self.payloads.len()).unwrap_or(u64::MAX);
        memberships == payloads && self.retained_units() == payloads.saturating_add(memberships)
    }

    fn insert(
        &mut self,
        key: FactorTableKey,
        payload: FactorPayloadValue,
        program: &FactorProgram,
    ) -> Result<(), RelQueryError> {
        if payload.count.is_zero() {
            return Ok(());
        }
        let value = ordered_payload_value(program, &payload)?;
        let order_key = self.encoder.canonical_key(&value)?;
        let mut bucket = self.buckets.get(&order_key).cloned().unwrap_or_default();
        bucket.insert(key.clone());
        self.buckets.insert(order_key, bucket);
        self.payloads.insert(key, payload);
        Ok(())
    }

    fn remove(
        &mut self,
        key: &FactorTableKey,
        program: &FactorProgram,
    ) -> Result<(), RelQueryError> {
        let payload = self
            .payloads
            .remove(key)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let value = ordered_payload_value(program, &payload)?;
        let order_key = self.encoder.canonical_key(&value)?;
        let mut bucket = self
            .buckets
            .get(&order_key)
            .cloned()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if !bucket.remove(key) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if bucket.is_empty() {
            self.buckets.remove(&order_key);
        } else {
            self.buckets.insert(order_key, bucket);
        }
        Ok(())
    }

    fn selected_keys(&self, direction: OrderDirection, k: usize) -> Vec<FactorTableKey> {
        if k == 0 {
            return Vec::new();
        }
        let mut selected = Vec::new();
        let mut buckets = self.buckets.iter();
        while let Some((_, keys)) = match direction {
            OrderDirection::Ascending => buckets.next(),
            OrderDirection::Descending => buckets.next_back(),
        } {
            selected.extend(keys.iter().cloned());
            if selected.len() >= k {
                break;
            }
        }
        selected
    }
}

fn ordered_payload_value(
    program: &FactorProgram,
    payload: &FactorPayloadValue,
) -> Result<Value, RelQueryError> {
    match program.observable {
        FactorObservable::Count { .. } => Ok(Value::I64(count_i64(&payload.count)?)),
        FactorObservable::ExactF64Sum { .. } => Ok(Value::F64Bits(payload.sum.finish().to_bits())),
        FactorObservable::Support { .. } => Err(RelQueryError::InconsistentIncrementalDelta),
    }
}

fn project_payloads(
    root: &PersistentFactorTable,
    projection_scope: &[FactorVariableId],
) -> Result<BTreeMap<FactorTableKey, FactorPayloadValue>, RelQueryError> {
    let mut projected = BTreeMap::<FactorTableKey, FactorPayloadValue>::new();
    for (key, payload) in &root.rows {
        let projected_key = projection_scope
            .iter()
            .map(|variable| {
                let position = root.position(*variable)?;
                key.0.get(position).cloned()
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let entry = projected
            .entry(FactorTableKey(projected_key.into_boxed_slice()))
            .or_default();
        entry.count.add_assign(&payload.count);
        entry.sum.merge(&payload.sum);
    }
    if projection_scope.is_empty() && projected.is_empty() {
        projected.insert(FactorTableKey(Box::new([])), FactorPayloadValue::default());
    }
    Ok(projected)
}

fn planned_root_keys(delta: &SignedFactorTable) -> impl Iterator<Item = &FactorTableKey> {
    delta.rows.keys()
}

fn apply_signed_payload(
    before: &FactorPayloadValue,
    delta: &SignedFactorPayloadValue,
) -> Result<FactorPayloadValue, RelQueryError> {
    let mut after = before.clone();
    if delta.count.is_negative() {
        if !after.count.checked_sub_assign(delta.count.magnitude()) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
    } else {
        after.count.add_assign(delta.count.magnitude());
    }
    after.sum.merge(&delta.sum);
    if after.count.is_zero() && after.sum != ExactF64Sum::default() {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok(after)
}

fn negate_sum(value: &ExactF64Sum) -> ExactF64Sum {
    let mut result = ExactF64Sum::default();
    result.remove_sum(value);
    result
}

fn signed_scale_sum(value: &ExactF64Sum, coefficient: &ExactInteger) -> ExactF64Sum {
    let mut result = value.clone();
    result.multiply_exact(coefficient.magnitude());
    if coefficient.is_negative() {
        result = negate_sum(&result);
    }
    result
}

fn payload_product(left: &FactorPayloadValue, right: &FactorPayloadValue) -> FactorPayloadValue {
    let count = left.count.multiplied(&right.count);
    let mut sum = left.sum.clone();
    sum.multiply_exact(&right.count);
    let mut right_sum = right.sum.clone();
    right_sum.multiply_exact(&left.count);
    sum.merge(&right_sum);
    FactorPayloadValue { count, sum }
}

fn signed_payload_product(
    left: &SignedFactorPayloadValue,
    right: &FactorPayloadValue,
) -> SignedFactorPayloadValue {
    let count = left.count.scale_by_natural(&right.count);
    let mut sum = left.sum.clone();
    sum.multiply_exact(&right.count);
    sum.merge(&signed_scale_sum(&right.sum, &left.count));
    SignedFactorPayloadValue { count, sum }
}

fn union_scope(left: &[FactorVariableId], right: &[FactorVariableId]) -> Box<[FactorVariableId]> {
    let mut scope = left.to_vec();
    scope.extend_from_slice(right);
    scope.sort_unstable();
    scope.dedup();
    scope.into_boxed_slice()
}

fn merged_key(
    left: &PersistentFactorTable,
    left_key: &FactorTableKey,
    right: &PersistentFactorTable,
    right_key: &FactorTableKey,
    scope: &[FactorVariableId],
) -> Option<FactorTableKey> {
    let mut key = Vec::with_capacity(scope.len());
    for variable in scope {
        if let Some(position) = left.position(*variable) {
            key.push(left_key.0.get(position)?.clone());
        } else {
            let position = right.position(*variable)?;
            key.push(right_key.0.get(position)?.clone());
        }
    }
    Some(FactorTableKey(key.into_boxed_slice()))
}

fn merged_signed_key(
    left: &SignedFactorTable,
    left_key: &FactorTableKey,
    right: &PersistentFactorTable,
    right_key: &FactorTableKey,
    scope: &[FactorVariableId],
) -> Option<FactorTableKey> {
    let mut key = Vec::with_capacity(scope.len());
    for variable in scope {
        if let Ok(position) = left.scope.binary_search(variable) {
            key.push(left_key.0.get(position)?.clone());
        } else {
            let position = right.position(*variable)?;
            key.push(right_key.0.get(position)?.clone());
        }
    }
    Some(FactorTableKey(key.into_boxed_slice()))
}

fn keys_compatible(
    left_scope: &[FactorVariableId],
    left_key: &FactorTableKey,
    right_scope: &[FactorVariableId],
    right_key: &FactorTableKey,
) -> bool {
    left_scope
        .iter()
        .enumerate()
        .all(|(left_position, variable)| {
            right_scope
                .binary_search(variable)
                .ok()
                .is_none_or(|right_position| {
                    left_key.0[left_position] == right_key.0[right_position]
                })
        })
}

fn join_tables(
    left: &PersistentFactorTable,
    right: &PersistentFactorTable,
) -> Option<PersistentFactorTable> {
    let scope = union_scope(&left.scope, &right.scope);
    let mut output = PersistentFactorTable::empty(scope.clone());
    let shared = left
        .scope
        .iter()
        .copied()
        .filter(|variable| right.position(*variable).is_some())
        .collect::<Vec<_>>();
    if let Some(pivot) = shared.first().copied() {
        let (probe, target, flip) = if left.rows.len() <= right.rows.len() {
            (left, right, false)
        } else {
            (right, left, true)
        };
        if probe.rows.is_empty() || target.rows.is_empty() {
            return Some(output);
        }
        let probe_position = probe.position(pivot)?;
        if target.scope.len() == 1 {
            for (probe_key, probe_payload) in &probe.rows {
                let coordinate = probe_key.0.get(probe_position)?;
                let lookup = FactorTableKey(vec![coordinate.clone()].into_boxed_slice());
                let Some((target_key, target_payload)) = target.rows.get_key_value(&lookup) else {
                    continue;
                };
                let (left_table, left_key, left_payload, right_table, right_key, right_payload) =
                    if flip {
                        (
                            target,
                            target_key,
                            target_payload,
                            probe,
                            probe_key,
                            probe_payload,
                        )
                    } else {
                        (
                            probe,
                            probe_key,
                            probe_payload,
                            target,
                            target_key,
                            target_payload,
                        )
                    };
                if !keys_compatible(&left_table.scope, left_key, &right_table.scope, right_key) {
                    continue;
                }
                let key = merged_key(left_table, left_key, right_table, right_key, &scope)?;
                output.add_payload(key, &payload_product(left_payload, right_payload))?;
            }
            return Some(output);
        }
        let target_index = target.indexes.get(&pivot)?;
        for (probe_key, probe_payload) in &probe.rows {
            let coordinate = probe_key.0.get(probe_position)?;
            let Some(target_keys) = target_index.get(coordinate) else {
                continue;
            };
            for target_key in target_keys {
                let target_payload = target.rows.get(target_key)?;
                let (left_table, left_key, left_payload, right_table, right_key, right_payload) =
                    if flip {
                        (
                            target,
                            target_key,
                            target_payload,
                            probe,
                            probe_key,
                            probe_payload,
                        )
                    } else {
                        (
                            probe,
                            probe_key,
                            probe_payload,
                            target,
                            target_key,
                            target_payload,
                        )
                    };
                if !keys_compatible(&left_table.scope, left_key, &right_table.scope, right_key) {
                    continue;
                }
                let key = merged_key(left_table, left_key, right_table, right_key, &scope)?;
                output.add_payload(key, &payload_product(left_payload, right_payload))?;
            }
        }
    } else {
        for (left_key, left_payload) in &left.rows {
            for (right_key, right_payload) in &right.rows {
                let key = merged_key(left, left_key, right, right_key, &scope)?;
                output.add_payload(key, &payload_product(left_payload, right_payload))?;
            }
        }
    }
    Some(output)
}

fn join_signed_with_table(
    left: &SignedFactorTable,
    right: &PersistentFactorTable,
) -> Option<SignedFactorTable> {
    let scope = union_scope(&left.scope, &right.scope);
    let mut output = SignedFactorTable::empty(scope.clone());
    let shared = left
        .scope
        .iter()
        .copied()
        .filter(|variable| right.position(*variable).is_some())
        .collect::<Vec<_>>();
    if let Some(pivot) = shared.first().copied() {
        if left.rows.is_empty() || right.rows.is_empty() {
            return Some(output);
        }
        let left_position = left.scope.binary_search(&pivot).ok()?;
        if right.scope.len() == 1 {
            for (left_key, left_payload) in &left.rows {
                let coordinate = left_key.0.get(left_position)?;
                let lookup = FactorTableKey(vec![coordinate.clone()].into_boxed_slice());
                let Some((right_key, right_payload)) = right.rows.get_key_value(&lookup) else {
                    continue;
                };
                if !keys_compatible(&left.scope, left_key, &right.scope, right_key) {
                    continue;
                }
                let key = merged_signed_key(left, left_key, right, right_key, &scope)?;
                output.add_payload(key, signed_payload_product(left_payload, right_payload));
            }
            return Some(output);
        }
        let right_index = right.indexes.get(&pivot)?;
        for (left_key, left_payload) in &left.rows {
            let coordinate = left_key.0.get(left_position)?;
            let Some(right_keys) = right_index.get(coordinate) else {
                continue;
            };
            for right_key in right_keys {
                if !keys_compatible(&left.scope, left_key, &right.scope, right_key) {
                    continue;
                }
                let right_payload = right.rows.get(right_key)?;
                let key = merged_signed_key(left, left_key, right, right_key, &scope)?;
                output.add_payload(key, signed_payload_product(left_payload, right_payload));
            }
        }
    } else {
        for (left_key, left_payload) in &left.rows {
            for (right_key, right_payload) in &right.rows {
                let key = merged_signed_key(left, left_key, right, right_key, &scope)?;
                output.add_payload(key, signed_payload_product(left_payload, right_payload));
            }
        }
    }
    Some(output)
}

fn eliminate_table(
    table: &PersistentFactorTable,
    variable: FactorVariableId,
) -> Option<PersistentFactorTable> {
    let position = table.position(variable)?;
    let mut scope = table.scope.to_vec();
    scope.remove(position);
    let mut output = PersistentFactorTable::empty(scope.into_boxed_slice());
    for (key, payload) in &table.rows {
        let mut next = key.0.to_vec();
        next.remove(position);
        output.add_payload(FactorTableKey(next.into_boxed_slice()), payload)?;
    }
    Some(output)
}

fn eliminate_signed(
    table: &SignedFactorTable,
    variable: FactorVariableId,
) -> Option<SignedFactorTable> {
    let position = table.scope.binary_search(&variable).ok()?;
    let mut scope = table.scope.to_vec();
    scope.remove(position);
    let mut output = SignedFactorTable::empty(scope.into_boxed_slice());
    for (key, payload) in &table.rows {
        let mut next = key.0.to_vec();
        next.remove(position);
        output.add_payload(FactorTableKey(next.into_boxed_slice()), payload.clone());
    }
    Some(output)
}

impl PersistentFactorState {
    #[allow(
        clippy::too_many_lines,
        reason = "certified persistent owner construction keeps admission, factor seeding and checked message materialization atomic"
    )]
    pub(crate) fn build_with_mass_seeds(
        program: FactorProgram,
        witness: FactorDecompositionWitness,
        stats: FactorDecompositionStats,
        source: &dyn RelationReadSource,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        mass_seeds: Option<&FactorMassSeedCatalog>,
    ) -> Result<Option<(Self, usize, usize)>, RelQueryError> {
        if stats.width > MAX_PERSISTENT_FACTOR_WIDTH
            || stats.separator_coordinates > MAX_PERSISTENT_SEPARATOR_COORDINATES
            || program.check_decomposition(&witness) != Some(stats)
        {
            return Ok(None);
        }

        let mut sections = BTreeMap::new();
        for variable in &program.variables {
            if let Some(resolved) = registry
                .resolve_primitive_equivalence(context, variable.equivalence)
                .ok()
                .flatten()
                .filter(ResolvedPrimitiveEquivalence::has_canonical_section)
            {
                sections.insert(variable.id, resolved);
            }
        }
        if program
            .observable
            .boundary()
            .iter()
            .any(|variable| !sections.contains_key(variable))
        {
            return Ok(None);
        }

        let measure = program.observable.measure();
        let mut nodes = Vec::with_capacity(program.factors.len() + witness.messages.len());
        let mut retained_seed_hits = 0_usize;
        let mut row_seed_factors = 0_usize;
        let mut factor_nodes_by_relation = BTreeMap::<SemanticId, Vec<usize>>::new();

        for (factor_index, factor) in program.factors.iter().enumerate() {
            let mut scope = factor
                .bindings
                .iter()
                .map(|binding| binding.variable)
                .collect::<Vec<_>>();
            scope.sort_unstable();
            scope.dedup();
            if scope.len() != factor.bindings.len() {
                return Ok(None);
            }
            let columns = scope
                .iter()
                .map(|variable| {
                    factor
                        .bindings
                        .iter()
                        .find(|binding| binding.variable == *variable)
                        .map(|binding| binding.column)
                })
                .collect::<Option<Vec<_>>>()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let mut table = PersistentFactorTable::empty(scope.clone().into_boxed_slice());
            let seed_binding = factor_mass_seed_binding(&program, &scope, factor);
            let seed = measure
                .is_none_or(|measure| measure.factor != factor_index)
                .then(|| {
                    seed_binding
                        .as_ref()
                        .and_then(|binding| mass_seeds.and_then(|seeds| seeds.get(binding)))
                })
                .flatten();
            if let Some(seed) = seed {
                retained_seed_hits = retained_seed_hits
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                for (key, mass) in &seed.masses {
                    table
                        .add_payload(
                            FactorTableKey(key.clone()),
                            &FactorPayloadValue {
                                count: mass.clone(),
                                sum: ExactF64Sum::default(),
                            },
                        )
                        .ok_or(RelQueryError::TransitionEpochExhausted)?;
                }
            } else {
                row_seed_factors = row_seed_factors
                    .checked_add(1)
                    .ok_or(RelQueryError::TransitionEpochExhausted)?;
                let mut unsupported = false;
                source.visit_rows(factor.relation, &mut |row| {
                    if unsupported {
                        return Ok(());
                    }
                    let tuple =
                        separator_tuple(&program, &scope, &columns, row, context, registry)?;
                    let mut payload = FactorPayloadValue {
                        count: ExactNatural::one(),
                        sum: ExactF64Sum::default(),
                    };
                    if measure.is_some_and(|measure| measure.factor == factor_index) {
                        payload
                            .sum
                            .add(exact_f64_measure(measure.unwrap(), row)?)
                            .map_err(RelQueryError::from)?;
                    }
                    if table
                        .add_payload(FactorTableKey(tuple.0), &payload)
                        .is_none()
                    {
                        unsupported = true;
                    }
                    Ok(())
                })?;
                if unsupported {
                    return Ok(None);
                }
            }
            factor_nodes_by_relation
                .entry(factor.relation)
                .or_default()
                .push(factor_index);
            nodes.push(table);
        }

        for (message_index, message) in witness.messages.iter().enumerate() {
            let Some(first) = message.inputs.first().copied() else {
                return Ok(None);
            };
            let mut table = nodes
                .get(first)
                .cloned()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            for input in message.inputs.iter().copied().skip(1) {
                let Some(joined) = join_tables(
                    &table,
                    nodes
                        .get(input)
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
                ) else {
                    return Ok(None);
                };
                table = joined;
            }
            if let Some(variable) = message.eliminated {
                let Some(eliminated) = eliminate_table(&table, variable) else {
                    return Ok(None);
                };
                table = eliminated;
            }
            if table.scope.as_ref() != message.separator.as_ref() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let expected_node = program.factors.len() + message_index;
            if nodes.len() != expected_node {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            nodes.push(table);
            if retained_units(&nodes) > MAX_PERSISTENT_RETAINED_UNITS {
                return Ok(None);
            }
        }

        let root_node = nodes
            .len()
            .checked_sub(1)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let mut consumers = vec![None; nodes.len()];
        for (message_index, message) in witness.messages.iter().enumerate() {
            for input in message.inputs.iter().copied() {
                if consumers
                    .get_mut(input)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?
                    .replace(message_index)
                    .is_some()
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        let factor_nodes_by_relation = factor_nodes_by_relation
            .into_iter()
            .map(|(relation, nodes)| (relation, nodes.into_boxed_slice()))
            .collect();
        let ordered_payload = PersistentFactorOrderedPayload::build(
            &program,
            nodes
                .get(root_node)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
            context,
            registry,
        )?;
        Ok(Some((
            Self {
                program,
                witness,
                stats,
                sections,
                nodes,
                consumers: consumers.into_boxed_slice(),
                factor_nodes_by_relation,
                measure,
                ordered_payload,
                projection_witnesses: BTreeMap::new(),
                root_node,
            },
            retained_seed_hits,
            row_seed_factors,
        )))
    }

    pub(crate) fn workload_capability(&self) -> FactorStateCapability {
        FactorStateCapability::with_overlays(
            self.nodes[self.root_node].scope.to_vec(),
            match self.measure {
                None => FactorPayloadCapability::Count,
                Some(measure) => FactorPayloadCapability::CountAndExactF64Sum(measure),
            },
            FactorBoundaryCapability::CanonicalSection,
            self.ordered_payload
                .as_ref()
                .map(|ordered| vec![FactorOverlayCapability::OrderedPayload(ordered.ordering)])
                .unwrap_or_default(),
        )
        .retaining_projections(
            self.projection_witnesses
                .keys()
                .map(|boundary| boundary.to_vec())
                .collect(),
        )
    }

    pub(crate) fn projection_witness_count(&self) -> usize {
        self.projection_witnesses.len()
    }

    pub(crate) fn within_retained_limit(&self) -> bool {
        self.retained_units() <= MAX_PERSISTENT_RETAINED_UNITS
    }

    pub(crate) fn retained_units(&self) -> u64 {
        let ordered = self
            .ordered_payload
            .as_ref()
            .map_or(0, PersistentFactorOrderedPayload::retained_units);
        let projected = self
            .projection_witnesses
            .values()
            .map(|witness| {
                u64::try_from(witness.payloads.len())
                    .unwrap_or(u64::MAX)
                    .saturating_add(1)
            })
            .fold(0_u64, u64::saturating_add);
        retained_units(&self.nodes)
            .saturating_add(ordered)
            .saturating_add(projected)
    }

    fn can_serve_shape(&self, program: &FactorProgram) -> bool {
        self.program.same_physical_topology(program)
            && program.observable.boundary().iter().all(|variable| {
                self.nodes[self.root_node]
                    .scope
                    .binary_search(variable)
                    .is_ok()
                    && self.sections.contains_key(variable)
            })
            && match program.observable.measure() {
                None => true,
                Some(measure) => self.measure == Some(measure),
            }
            && match program.ordered_projection {
                None => true,
                Some(ordered) => self.ordered_payload.as_ref().is_some_and(|state| {
                    state.ordering == ordered.ordering
                        && state.boundary.as_ref() == program.observable.boundary()
                }),
            }
    }

    fn projection_boundary_is_free(&self, boundary: &[FactorVariableId]) -> bool {
        boundary.is_empty() || self.nodes[self.root_node].scope.as_ref() == boundary
    }

    pub(crate) fn can_serve_without_projection_witness(&self, program: &FactorProgram) -> bool {
        self.can_serve_shape(program)
    }

    pub(crate) fn ensure_projection_witnesses_for(
        &mut self,
        programs: &[&FactorProgram],
    ) -> Result<(), RelQueryError> {
        let root = self
            .nodes
            .get(self.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let root_scope = root.scope.clone();
        let mut requested = BTreeSet::<Box<[FactorVariableId]>>::new();
        for program in programs {
            if !self.can_serve_shape(program) {
                continue;
            }
            let mut boundary = program.observable.boundary().to_vec();
            boundary.sort_unstable();
            boundary.dedup();
            if boundary.is_empty() || boundary.as_slice() == root_scope.as_ref() {
                continue;
            }
            requested.insert(boundary.into_boxed_slice());
        }
        for boundary in requested {
            if self.projection_witnesses.contains_key(boundary.as_ref()) {
                continue;
            }
            let mut payloads = PersistentOrdMap::default();
            for (root_key, payload) in &root.rows {
                let key = Self::project_root_key(root, &boundary, root_key)?;
                let mut next: FactorPayloadValue = payloads.get(&key).cloned().unwrap_or_default();
                next.count.add_assign(&payload.count);
                next.sum.merge(&payload.sum);
                payloads.insert(key, next);
            }
            self.projection_witnesses.insert(
                boundary.clone(),
                PersistentFactorProjectionWitness { boundary, payloads },
            );
        }
        Ok(())
    }

    fn project_root_key(
        root: &PersistentFactorTable,
        boundary: &[FactorVariableId],
        root_key: &FactorTableKey,
    ) -> Result<FactorTableKey, RelQueryError> {
        let key = boundary
            .iter()
            .map(|variable| {
                let position = root.position(*variable)?;
                root_key.0.get(position).cloned()
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        Ok(FactorTableKey(key.into_boxed_slice()))
    }

    #[cfg(test)]
    fn verify_projection_witness_invariants(&self) -> bool {
        let Some(root) = self.nodes.get(self.root_node) else {
            return false;
        };
        for witness in self.projection_witnesses.values() {
            let mut recomputed = PersistentOrdMap::default();
            for (root_key, payload) in &root.rows {
                let Ok(projected_key) = Self::project_root_key(root, &witness.boundary, root_key)
                else {
                    return false;
                };
                let mut projected: FactorPayloadValue =
                    recomputed.get(&projected_key).cloned().unwrap_or_default();
                projected.count.add_assign(&payload.count);
                projected.sum.merge(&payload.sum);
                recomputed.insert(projected_key, projected);
            }
            if recomputed != witness.payloads {
                return false;
            }
        }
        true
    }

    #[cfg(test)]
    pub(crate) fn verify_retained_unit_invariants(&self) -> bool {
        self.nodes
            .iter()
            .all(PersistentFactorTable::verify_retained_unit_invariant)
            && self
                .ordered_payload
                .as_ref()
                .is_none_or(PersistentFactorOrderedPayload::verify_retained_unit_invariant)
            && self.verify_projection_witness_invariants()
    }

    pub(crate) fn can_serve(&self, program: &FactorProgram) -> bool {
        if !self.can_serve_shape(program) {
            return false;
        }
        let mut boundary = program.observable.boundary().to_vec();
        boundary.sort_unstable();
        boundary.dedup();
        self.projection_boundary_is_free(&boundary)
            || self.projection_witnesses.contains_key(boundary.as_slice())
    }

    pub(crate) fn output_value_for(
        &self,
        program: &FactorProgram,
        result_type: &RelType,
    ) -> Result<RelationValue, RelQueryError> {
        if let Some(ordered) = program.ordered_projection {
            let overlay = self
                .ordered_payload
                .as_ref()
                .filter(|overlay| {
                    overlay.ordering == ordered.ordering
                        && overlay.boundary.as_ref() == program.observable.boundary()
                })
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            return self.ordered_output_value(program, result_type, overlay);
        }
        self.output_value_for_nodes(program, result_type, &self.nodes)
    }

    pub(crate) fn output_value(
        &self,
        result_type: &RelType,
    ) -> Result<RelationValue, RelQueryError> {
        self.output_value_for(&self.program, result_type)
    }

    fn ordered_output_value(
        &self,
        program: &FactorProgram,
        result_type: &RelType,
        overlay: &PersistentFactorOrderedPayload,
    ) -> Result<RelationValue, RelQueryError> {
        let ordered = program
            .ordered_projection
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let projection_scope = program.observable.boundary();
        let mut rows = Vec::new();
        for key in overlay.selected_keys(ordered.direction, ordered.k) {
            let payload = overlay
                .payloads
                .get(&key)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if let Some(row) =
                self.materialize_projected_row(program, projection_scope, &key, payload)?
            {
                rows.push(row);
            }
        }
        Ok(crate::rel_model::relation_value_from_rows(
            rows,
            result_type,
        ))
    }

    fn output_value_for_nodes(
        &self,
        program: &FactorProgram,
        result_type: &RelType,
        nodes: &[PersistentFactorTable],
    ) -> Result<RelationValue, RelQueryError> {
        if !self.can_serve(program) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let root = nodes
            .get(self.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let mut projection_scope = program.observable.boundary().to_vec();
        projection_scope.sort_unstable();
        projection_scope.dedup();
        if root.scope.as_ref() == projection_scope.as_slice() {
            let mut rows = Vec::with_capacity(
                root.rows
                    .len()
                    .max(usize::from(projection_scope.is_empty())),
            );
            for (key, payload) in &root.rows {
                if let Some(row) =
                    self.materialize_projected_row(program, &projection_scope, key, payload)?
                {
                    rows.push(row);
                }
            }
            if root.rows.is_empty() && projection_scope.is_empty() {
                if let Some(row) = self.materialize_projected_row(
                    program,
                    &projection_scope,
                    &FactorTableKey(Box::new([])),
                    &FactorPayloadValue::default(),
                )? {
                    rows.push(row);
                }
            }
            return Ok(crate::rel_model::relation_value_from_rows(
                rows,
                result_type,
            ));
        }
        let mut projected = BTreeMap::<FactorTableKey, FactorPayloadValue>::new();
        for (key, payload) in &root.rows {
            let projected_key = projection_scope
                .iter()
                .map(|variable| {
                    let position = root.position(*variable)?;
                    key.0.get(position).cloned()
                })
                .collect::<Option<Vec<_>>>()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let entry = projected
                .entry(FactorTableKey(projected_key.into_boxed_slice()))
                .or_default();
            entry.count.add_assign(&payload.count);
            entry.sum.merge(&payload.sum);
        }
        if projection_scope.is_empty() && projected.is_empty() {
            projected.insert(FactorTableKey(Box::new([])), FactorPayloadValue::default());
        }
        let mut rows = Vec::with_capacity(projected.len());
        for (key, payload) in projected {
            if payload.count.is_zero()
                && (!projection_scope.is_empty()
                    || matches!(program.observable, FactorObservable::Support { .. }))
            {
                continue;
            }
            let payload_columns = usize::from(!matches!(
                program.observable,
                FactorObservable::Support { .. }
            ));
            let mut row = Vec::with_capacity(program.observable.boundary().len() + payload_columns);
            for variable in program.observable.boundary() {
                let position = projection_scope
                    .binary_search(variable)
                    .map_err(|_| RelQueryError::InconsistentIncrementalDelta)?;
                let canonical = key
                    .0
                    .get(position)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let value = self
                    .sections
                    .get(variable)
                    .and_then(|section| section.canonical_section(canonical))
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                row.push(value);
            }
            match program.observable {
                FactorObservable::Count { .. } => row.push(Value::I64(count_i64(&payload.count)?)),
                FactorObservable::ExactF64Sum { .. } => {
                    row.push(Value::F64Bits(payload.sum.finish().to_bits()));
                }
                FactorObservable::Support { .. } => {}
            }
            rows.push(row);
        }
        Ok(crate::rel_model::relation_value_from_rows(
            rows,
            result_type,
        ))
    }

    pub(crate) fn plan_update(
        &self,
        deltas: &BTreeMap<SemanticId, RelationDelta>,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<PersistentFactorPlannedUpdate>, RelQueryError> {
        let mut atoms = Vec::new();
        for (relation, delta) in deltas {
            let Some(factor_nodes) = self.factor_nodes_by_relation.get(relation) else {
                continue;
            };
            let expected_type = RelExpr::Scan(*relation).typecheck(context, registry)?;
            if delta.result_type != expected_type {
                return Err(RelQueryError::TypeMismatch);
            }
            crate::relation_state::MaterializedSetSupportState::validate_rows(
                &delta.removed,
                &expected_type,
                context,
                registry,
            )?;
            crate::relation_state::MaterializedSetSupportState::validate_rows(
                &delta.inserted,
                &expected_type,
                context,
                registry,
            )?;
            for factor_node in factor_nodes.iter().copied() {
                for row in &delta.removed {
                    atoms.push(self.factor_ingress_atom_from_row(
                        factor_node,
                        row,
                        true,
                        context,
                        registry,
                    )?);
                }
                for row in &delta.inserted {
                    atoms.push(self.factor_ingress_atom_from_row(
                        factor_node,
                        row,
                        false,
                        context,
                        registry,
                    )?);
                }
            }
        }
        self.plan_ingress_effect(&FactorIngressEffect::new(atoms))
    }

    fn factor_ingress_atom_from_row(
        &self,
        factor_node: usize,
        row: &[Value],
        removal: bool,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<FactorIngressAtom, RelQueryError> {
        let factor = self
            .program
            .factors
            .get(factor_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let table = self
            .nodes
            .get(factor_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let columns = table
            .scope
            .iter()
            .map(|variable| {
                factor
                    .bindings
                    .iter()
                    .find(|binding| binding.variable == *variable)
                    .map(|binding| binding.column)
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let tuple = separator_tuple(
            &self.program,
            &table.scope,
            &columns,
            row,
            context,
            registry,
        )?;
        let signed_count = if removal { -1 } else { 1 };
        if self
            .measure
            .is_some_and(|measure| measure.factor == factor_node)
        {
            FactorIngressAtom::measured_multiplicity(
                FactorInputId(factor_node),
                tuple.0.into_vec(),
                signed_count,
                exact_f64_measure(self.measure.unwrap(), row)?,
            )
        } else {
            Ok(FactorIngressAtom::multiplicity(
                FactorInputId(factor_node),
                tuple.0.into_vec(),
                signed_count,
            ))
        }
    }

    fn plan_ingress_effect(
        &self,
        effect: &FactorIngressEffect,
    ) -> Result<Option<PersistentFactorPlannedUpdate>, RelQueryError> {
        self.plan_ingress_atoms1120(effect.atoms())
    }

    fn plan_ingress_atoms1120(
        &self,
        atoms: &[FactorIngressAtom],
    ) -> Result<Option<PersistentFactorPlannedUpdate>, RelQueryError> {
        let mut next = self.clone();
        let root_scope = self
            .nodes
            .get(self.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
            .scope
            .clone();
        let mut root_delta = SignedFactorTable::empty(root_scope);
        let mut touched = false;

        for atom in atoms {
            let factor_node = atom.input.0;
            if factor_node >= self.program.factors.len() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let table = next
                .nodes
                .get(factor_node)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if atom.key.len() != table.scope.len() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let is_measure_input = next
                .measure
                .is_some_and(|measure| measure.factor == factor_node);
            if is_measure_input != atom.signed_measure.is_some() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let delta = SignedFactorPayloadValue {
                count: ExactInteger::from_i64(atom.signed_count),
                sum: atom.signed_measure.clone().unwrap_or_default(),
            };
            if delta.count.is_zero() && delta.sum == ExactF64Sum::default() {
                continue;
            }
            root_delta.merge(next.apply_signed_factor_delta(
                factor_node,
                FactorTableKey(atom.key.clone()),
                delta,
            )?)?;
            touched = true;
        }

        if !touched {
            return Ok(None);
        }
        if next.retained_units() > MAX_PERSISTENT_RETAINED_UNITS {
            return Err(RelQueryError::TransitionEpochExhausted);
        }
        Self::refresh_projection_witnesses(&mut next, &root_delta)?;
        Self::refresh_ordered_payload(&mut next, &root_delta)?;
        if next.retained_units() > MAX_PERSISTENT_RETAINED_UNITS {
            return Err(RelQueryError::TransitionEpochExhausted);
        }
        let root_effect = self.build_root_effect(&next, root_delta)?;
        Ok(Some(PersistentFactorPlannedUpdate {
            patch: PersistentFactorPatch {
                nodes: next.nodes,
                ordered_payload: next.ordered_payload,
                projection_witnesses: next.projection_witnesses,
            },
            root_effect,
        }))
    }

    fn refresh_projection_witnesses(
        next: &mut Self,
        root_delta: &SignedFactorTable,
    ) -> Result<(), RelQueryError> {
        if next.projection_witnesses.is_empty() || root_delta.rows.is_empty() {
            return Ok(());
        }
        let root = next
            .nodes
            .get(next.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let boundaries = next
            .projection_witnesses
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        for boundary in boundaries {
            let mut projected_delta = BTreeMap::<FactorTableKey, SignedFactorPayloadValue>::new();
            for (root_key, signed) in &root_delta.rows {
                let key = Self::project_root_key(root, &boundary, root_key)?;
                let entry = projected_delta.entry(key).or_default();
                entry.count.add_assign(&signed.count);
                entry.sum.merge(&signed.sum);
            }
            let witness = next
                .projection_witnesses
                .get_mut(boundary.as_ref())
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            for (key, signed) in projected_delta {
                if signed.count.is_zero() && signed.sum == ExactF64Sum::default() {
                    continue;
                }
                let before = witness.payloads.get(&key).cloned().unwrap_or_default();
                let after = apply_signed_payload(&before, &signed)?;
                if after == FactorPayloadValue::default() {
                    witness.payloads.remove(&key);
                } else {
                    witness.payloads.insert(key, after);
                }
            }
        }
        Ok(())
    }

    fn refresh_ordered_payload(
        next: &mut Self,
        root_delta: &SignedFactorTable,
    ) -> Result<(), RelQueryError> {
        let Some(mut ordered) = next.ordered_payload.take() else {
            return Ok(());
        };
        let root = next
            .nodes
            .get(next.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let mut changed = BTreeSet::new();
        for root_key in planned_root_keys(root_delta) {
            let projected_key = ordered
                .boundary
                .iter()
                .map(|variable| {
                    let position = root.position(*variable)?;
                    root_key.0.get(position).cloned()
                })
                .collect::<Option<Vec<_>>>()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            changed.insert(FactorTableKey(projected_key.into_boxed_slice()));
        }
        for key in changed {
            if ordered.payloads.contains_key(&key) {
                ordered.remove(&key, &next.program)?;
            }
            let after = Self::projected_payload_from_root(root, &ordered.boundary, &key)?;
            if !after.count.is_zero() {
                ordered.insert(key, after, &next.program)?;
            }
        }
        next.ordered_payload = Some(ordered);
        Ok(())
    }

    fn build_root_effect(
        &self,
        next: &Self,
        root_delta: SignedFactorTable,
    ) -> Result<FactorRootEffect, RelQueryError> {
        let before_root = self
            .nodes
            .get(self.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let after_root = next
            .nodes
            .get(next.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if root_delta.scope.as_ref() != before_root.scope.as_ref()
            || before_root.scope.as_ref() != after_root.scope.as_ref()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut rows = Vec::with_capacity(root_delta.rows.len());
        for (key, signed) in root_delta.rows {
            let before = before_root.rows.get(&key).cloned().unwrap_or_default();
            let derived_after = apply_signed_payload(&before, &signed)?;
            let matches_candidate = after_root.rows.get(&key).map_or_else(
                || derived_after == FactorPayloadValue::default(),
                |after| *after == derived_after,
            );
            if !matches_candidate {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            rows.push(FactorRootEffectRow {
                key,
                before,
                signed,
            });
        }
        Ok(FactorRootEffect {
            scope: before_root.scope.clone(),
            rows: rows.into_boxed_slice(),
        })
    }

    fn apply_signed_factor_delta(
        &mut self,
        factor_node: usize,
        key: FactorTableKey,
        delta: SignedFactorPayloadValue,
    ) -> Result<SignedFactorTable, RelQueryError> {
        self.nodes
            .get_mut(factor_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
            .apply_signed(key.clone(), &delta)?;
        let mut delta_table = SignedFactorTable::empty(self.nodes[factor_node].scope.clone());
        delta_table.add_payload(key, delta);
        self.propagate_delta(factor_node, delta_table)
    }

    fn plan_canonical_count_updates(
        &self,
        updates: &[(SemanticId, CanonicalEqKey, i64)],
    ) -> Result<Option<PersistentFactorPlannedUpdate>, RelQueryError> {
        if !matches!(self.program.observable, FactorObservable::Count { .. })
            || self.measure.is_some()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut atoms = Vec::new();
        for (relation, canonical, signed_count) in updates {
            if *signed_count == 0 {
                continue;
            }
            let factor_nodes = self
                .factor_nodes_by_relation
                .get(relation)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            for factor_node in factor_nodes.iter().copied() {
                let factor = self
                    .program
                    .factors
                    .get(factor_node)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let table = self
                    .nodes
                    .get(factor_node)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                if table.scope.len() != 1
                    || factor.bindings.len() != 1
                    || factor.bindings[0].column != 0
                    || factor.bindings[0].variable != table.scope[0]
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                atoms.push(FactorIngressAtom::multiplicity(
                    FactorInputId(factor_node),
                    vec![canonical.clone()],
                    *signed_count,
                ));
            }
        }
        self.plan_ingress_effect(&FactorIngressEffect::new(atoms))
    }

    fn propagate_delta(
        &mut self,
        from: usize,
        delta: SignedFactorTable,
    ) -> Result<SignedFactorTable, RelQueryError> {
        let Some(message_index) = self.consumers.get(from).copied().flatten() else {
            if from != self.root_node {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            return Ok(delta);
        };
        let message = self
            .witness
            .messages
            .get(message_index)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
            .clone();
        let mut propagated = delta;
        for input in message.inputs.iter().copied() {
            if input == from {
                continue;
            }
            propagated = join_signed_with_table(
                &propagated,
                self.nodes
                    .get(input)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
            )
            .ok_or(RelQueryError::TransitionEpochExhausted)?;
            if propagated.rows.is_empty() {
                break;
            }
        }
        if let Some(variable) = message.eliminated {
            propagated = eliminate_signed(&propagated, variable)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        }
        if propagated.scope.as_ref() != message.separator.as_ref() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let node = self.program.factors.len() + message_index;
        for (key, payload) in &propagated.rows {
            self.nodes
                .get_mut(node)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?
                .apply_signed(key.clone(), payload)?;
        }
        self.propagate_delta(node, propagated)
    }

    pub(crate) fn project_update(
        &self,
        planned: &PersistentFactorPlannedUpdate,
        program: &FactorProgram,
        result_type: &RelType,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<RelationDelta, RelQueryError> {
        if !self.can_serve(program) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if program.ordered_projection.is_some() {
            let before_overlay = self
                .ordered_payload
                .as_ref()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let after_overlay = planned
                .patch
                .ordered_payload
                .as_ref()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let before = self.ordered_output_value(program, result_type, before_overlay)?;
            let after = self.ordered_output_value(program, result_type, after_overlay)?;
            return RelationDelta::between_values(
                &before,
                &after,
                result_type.clone(),
                context,
                registry,
            );
        }
        let root = self
            .nodes
            .get(self.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let mut projection_scope = program.observable.boundary().to_vec();
        projection_scope.sort_unstable();
        projection_scope.dedup();
        if planned.root_effect.scope.as_ref() != root.scope.as_ref()
            || !projection_scope
                .iter()
                .all(|variable| root.scope.binary_search(variable).is_ok())
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        let mut projected_delta = BTreeMap::<FactorTableKey, SignedFactorPayloadValue>::new();
        for change in &planned.root_effect.rows {
            let projected_key = projection_scope
                .iter()
                .map(|variable| {
                    let position = root.position(*variable)?;
                    change.key.0.get(position).cloned()
                })
                .collect::<Option<Vec<_>>>()
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let entry = projected_delta
                .entry(FactorTableKey(projected_key.into_boxed_slice()))
                .or_default();
            entry.count.add_assign(&change.signed.count);
            entry.sum.merge(&change.signed.sum);
        }
        projected_delta
            .retain(|_, payload| !payload.count.is_zero() || payload.sum != ExactF64Sum::default());

        let mut before_rows = Vec::with_capacity(projected_delta.len());
        let mut after_rows = Vec::with_capacity(projected_delta.len());
        for (key, signed) in &projected_delta {
            let before_payload = self.projected_payload(&projection_scope, key)?;
            let after_payload = apply_signed_payload(&before_payload, signed)?;
            if let Some(row) =
                self.materialize_projected_row(program, &projection_scope, key, &before_payload)?
            {
                before_rows.push(row);
            }
            if let Some(row) =
                self.materialize_projected_row(program, &projection_scope, key, &after_payload)?
            {
                after_rows.push(row);
            }
        }

        let before = crate::rel_model::relation_value_from_rows(before_rows, result_type);
        let after = crate::rel_model::relation_value_from_rows(after_rows, result_type);
        RelationDelta::between_values(&before, &after, result_type.clone(), context, registry)
    }

    fn projection_changes_for(
        &self,
        effect: &FactorRootEffect,
        program: &FactorProgram,
    ) -> Result<Vec<FactorProjectionChange>, RelQueryError> {
        let root = self
            .nodes
            .get(self.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let mut boundary = program.observable.boundary().to_vec();
        boundary.sort_unstable();
        boundary.dedup();
        if root.scope.as_ref() != boundary.as_slice()
            || effect.scope.as_ref() != root.scope.as_ref()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut changes = Vec::with_capacity(effect.rows.len());
        for row in &effect.rows {
            let after_payload = apply_signed_payload(&row.before, &row.signed)?;
            let before = Self::projection_value(program, effect.scope.is_empty(), &row.before)?;
            let after = Self::projection_value(program, effect.scope.is_empty(), &after_payload)?;
            if before != after {
                changes.push(FactorProjectionChange {
                    key: row.key.0.clone(),
                    before,
                    after,
                });
            }
        }
        Ok(changes)
    }

    fn projection_value(
        program: &FactorProgram,
        boundary_empty: bool,
        payload: &FactorPayloadValue,
    ) -> Result<Option<FactorProjectionValue>, RelQueryError> {
        let visible = !payload.count.is_zero()
            || (boundary_empty && !matches!(program.observable, FactorObservable::Support { .. }));
        if !visible {
            return Ok(None);
        }
        Ok(Some(match program.observable {
            FactorObservable::Support { .. } => FactorProjectionValue::Support,
            FactorObservable::Count { .. } => {
                FactorProjectionValue::Count(count_i64(&payload.count)?)
            }
            FactorObservable::ExactF64Sum { .. } => {
                FactorProjectionValue::ExactF64SumBits(payload.sum.finish().to_bits())
            }
        }))
    }

    fn projected_payload(
        &self,
        projection_scope: &[FactorVariableId],
        key: &FactorTableKey,
    ) -> Result<FactorPayloadValue, RelQueryError> {
        let root = self
            .nodes
            .get(self.root_node)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if projection_scope.is_empty() {
            return Ok(root.total.clone());
        }
        if root.scope.as_ref() == projection_scope {
            return Ok(root.rows.get(key).cloned().unwrap_or_default());
        }
        let witness = self
            .projection_witnesses
            .get(projection_scope)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if witness.boundary.as_ref() != projection_scope {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(witness.payloads.get(key).cloned().unwrap_or_default())
    }

    fn projected_payload_from_root(
        root: &PersistentFactorTable,
        projection_scope: &[FactorVariableId],
        key: &FactorTableKey,
    ) -> Result<FactorPayloadValue, RelQueryError> {
        if projection_scope.is_empty() {
            return Ok(root.total.clone());
        }
        if projection_scope.len() != key.0.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if root.scope.as_ref() == projection_scope {
            return Ok(root.rows.get(key).cloned().unwrap_or_default());
        }

        let mut smallest_bucket: Option<&[FactorTableKey]> = None;
        for (position, variable) in projection_scope.iter().copied().enumerate() {
            let coordinate = key
                .0
                .get(position)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let Some(bucket) = root
                .indexes
                .get(&variable)
                .and_then(|index| index.get(coordinate))
            else {
                return Ok(FactorPayloadValue::default());
            };
            if smallest_bucket.is_none_or(|current| bucket.len() < current.len()) {
                smallest_bucket = Some(bucket);
            }
        }

        let mut projected = FactorPayloadValue::default();
        for root_key in smallest_bucket.unwrap_or_default() {
            let matches = projection_scope.iter().copied().enumerate().all(
                |(projection_position, variable)| {
                    root.position(variable).is_some_and(|root_position| {
                        root_key.0.get(root_position) == key.0.get(projection_position)
                    })
                },
            );
            if !matches {
                continue;
            }
            let payload = root
                .rows
                .get(root_key)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            projected.count.add_assign(&payload.count);
            projected.sum.merge(&payload.sum);
        }
        Ok(projected)
    }

    fn materialize_projected_row(
        &self,
        program: &FactorProgram,
        projection_scope: &[FactorVariableId],
        key: &FactorTableKey,
        payload: &FactorPayloadValue,
    ) -> Result<Option<Vec<Value>>, RelQueryError> {
        if payload.count.is_zero()
            && (!projection_scope.is_empty()
                || matches!(program.observable, FactorObservable::Support { .. }))
        {
            return Ok(None);
        }
        let payload_columns = usize::from(!matches!(
            program.observable,
            FactorObservable::Support { .. }
        ));
        let mut row = Vec::with_capacity(program.observable.boundary().len() + payload_columns);
        for variable in program.observable.boundary() {
            let position = projection_scope
                .binary_search(variable)
                .map_err(|_| RelQueryError::InconsistentIncrementalDelta)?;
            let canonical = key
                .0
                .get(position)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let value = self
                .sections
                .get(variable)
                .and_then(|section| section.canonical_section(canonical))
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            row.push(value);
        }
        match program.observable {
            FactorObservable::Count { .. } => row.push(Value::I64(count_i64(&payload.count)?)),
            FactorObservable::ExactF64Sum { .. } => {
                row.push(Value::F64Bits(payload.sum.finish().to_bits()));
            }
            FactorObservable::Support { .. } => {}
        }
        Ok(Some(row))
    }

    pub(crate) fn project_owner_update(
        &self,
        planned: &PersistentFactorPlannedUpdate,
        result_type: &RelType,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<RelationDelta, RelQueryError> {
        self.project_update(planned, &self.program, result_type, context, registry)
    }

    pub(crate) fn planned_patch(planned: PersistentFactorPlannedUpdate) -> PersistentFactorPatch {
        planned.patch
    }

    pub(crate) fn commit_patch(&mut self, patch: PersistentFactorPatch) {
        self.nodes = patch.nodes;
        self.ordered_payload = patch.ordered_payload;
        self.projection_witnesses = patch.projection_witnesses;
        #[cfg(test)]
        assert!(self.verify_retained_unit_invariants());
    }

    #[cfg(test)]
    pub(crate) fn build(
        program: FactorProgram,
        model: &FiniteModel,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<Self>, RelQueryError> {
        let Some(witness) = program.plan_decomposition() else {
            return Ok(None);
        };
        let Some(stats) = program.check_decomposition(&witness) else {
            return Ok(None);
        };
        Self::build_with_mass_seeds(program, witness, stats, model, context, registry, None)
            .map(|state| state.map(|(state, _, _)| state))
    }

    #[cfg(test)]
    pub(crate) fn total(&self) -> ExactNatural {
        self.nodes[self.root_node]
            .rows
            .values()
            .fold(ExactNatural::zero(), |mut total, payload| {
                total.add_assign(&payload.count);
                total
            })
    }

    #[cfg(test)]
    pub(crate) fn planned_root_delta_rows(planned: &PersistentFactorPlannedUpdate) -> usize {
        planned.root_effect.rows.len()
    }

    #[cfg(test)]
    pub(crate) fn apply_delta(
        &mut self,
        relation: SemanticId,
        delta: &RelationDelta,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Option<()> {
        let deltas = BTreeMap::from([(relation, delta.clone())]);
        let planned = self.plan_update(&deltas, context, registry).ok()??;
        self.commit_patch(planned.patch);
        Some(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierFactorBridge {
    state: PersistentFactorState,
    result_type: RelType,
}

impl CarrierFactorBridge {
    pub(crate) fn from_selected_state1120(
        state: &PersistentFactorState,
        program: &FactorProgram,
        result_type: RelType,
    ) -> Option<Self> {
        (state.program == *program).then(|| Self {
            state: state.clone(),
            result_type,
        })
    }

    pub fn build(
        program: FactorProgram,
        source: &dyn RelationReadSource,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        result_type: RelType,
    ) -> Result<Option<Self>, RelQueryError> {
        let Some(witness) = program.plan_decomposition() else {
            return Ok(None);
        };
        let Some(stats) = program.check_decomposition(&witness) else {
            return Ok(None);
        };
        Ok(PersistentFactorState::build_with_mass_seeds(
            program, witness, stats, source, context, registry, None,
        )?
        .map(|(state, _, _)| Self { state, result_type }))
    }

    pub fn apply_ingress_effect(
        &mut self,
        effect: &FactorIngressEffect,
    ) -> Result<FactorRootEffect, RelQueryError> {
        let planned = self.state.plan_ingress_effect(effect)?;
        let Some(PersistentFactorPlannedUpdate { patch, root_effect }) = planned else {
            return Ok(FactorRootEffect::empty(
                self.state.nodes[self.state.root_node].scope.clone(),
            ));
        };
        self.state.commit_patch(patch);
        Ok(root_effect)
    }

    /// Applies one certified Carrier transition directly to the selected Factor owner and
    /// returns the exact consumer relation delta. Carrier payloads are only borrowed while
    /// canonical Factor ingress atoms are compiled; no `RelationDelta<Value>` input world is
    /// constructed.
    pub fn apply_carrier_commit(
        &mut self,
        commit: &CarrierCommitEffect,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<RelationDelta, RelQueryError> {
        let Some(planned) = self.plan_signed_rows1120(context, registry, |visit| {
            crate::carrier_observation::visit_carrier_signed_rows1120(commit, visit)
        })?
        else {
            return Ok(RelationDelta {
                inserted: Vec::new(),
                removed: Vec::new(),
                result_type: self.result_type.clone(),
            });
        };
        let effect = self.state.project_update(
            &planned,
            &self.state.program,
            &self.result_type,
            context,
            registry,
        )?;
        self.state.commit_patch(planned.patch);
        Ok(effect)
    }

    fn plan_signed_rows1120(
        &self,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        visit: impl FnOnce(
            &mut dyn FnMut(SemanticId, bool, &[Value]) -> Result<(), RelQueryError>,
        ) -> Result<(), RelQueryError>,
    ) -> Result<Option<PersistentFactorPlannedUpdate>, RelQueryError> {
        let _phase = cfmd_allocator::AllocationPhase::start("factor1120_signed_ingress");
        let mut atoms = Vec::new_in(cfmd_allocator::NativeAllocation);
        visit(&mut |relation, insert, row| {
            if let Some(factor_nodes) = self.state.factor_nodes_by_relation.get(&relation) {
                for factor_node in factor_nodes.iter().copied() {
                    atoms.push(self.state.factor_ingress_atom_from_row(
                        factor_node,
                        row,
                        !insert,
                        context,
                        registry,
                    )?);
                }
            }
            Ok(())
        })?;
        self.state.plan_ingress_atoms1120(&atoms)
    }

    /// A global count has a single order-independent output and an empty
    /// separator at the root. Never expand the intermediate join to read it.
    pub(crate) fn is_global_count1120(&self) -> bool {
        matches!(&self.state.program.observable, FactorObservable::Count { boundary, .. } if boundary.is_empty())
            && self.state.program.ordered_projection.is_none()
            && self.state.nodes[self.state.root_node].scope.is_empty()
    }

    /// Set output is extensional; explicit TopK order belongs to its overlay.
    /// No Bag chronology is inferred from this quotient boundary.
    pub(crate) fn is_canonical_set1121(&self) -> bool {
        let program = &self.state.program;
        let boundary = program.observable.boundary();
        let scope = &self.state.nodes[self.state.root_node].scope;
        matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        ) && scope.len() == boundary.len()
            && scope.iter().all(|variable| {
                boundary.contains(variable) && self.state.sections.contains_key(variable)
            })
            && (program.ordered_projection.is_none() || !scope.is_empty())
            && program.ordered_projection.is_some() == self.state.ordered_payload.is_some()
    }

    pub(crate) fn validate_canonical_root1121(&self) -> Result<(), RelQueryError> {
        if !self.is_canonical_set1121() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if matches!(
            self.state.program.observable,
            FactorObservable::Count { .. }
        ) {
            let root = &self.state.nodes[self.state.root_node];
            for payload in root.rows.values() {
                count_i64(&payload.count)?;
            }
        }
        Ok(())
    }

    /// Stream sufficient-statistic coordinates, including groups outside TopK.
    pub(crate) fn canonical_set_digest1121(&self) -> Result<[u8; 32], RelQueryError> {
        use sha2::{Digest, Sha256};
        if !self.is_canonical_set1121() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let root = &self.state.nodes[self.state.root_node];
        let mut hash = Sha256::new();
        hash.update(b"CFMD/factor-set-root/1121/v1");
        hash.update((root.rows.len() as u64).to_le_bytes());
        let mut bytes = Vec::new_in(cfmd_allocator::NativeAllocation);
        for (key, payload) in &root.rows {
            bytes.clear();
            kernel_semantics::encode_canonical_eq_key_tuple_into1060(&key.0, &mut bytes);
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(&bytes);
            match PersistentFactorState::projection_value(
                &self.state.program,
                root.scope.is_empty(),
                payload,
            )? {
                Some(FactorProjectionValue::Support) => hash.update([1]),
                Some(FactorProjectionValue::Count(value)) => {
                    hash.update([2]);
                    hash.update(value.to_le_bytes());
                }
                Some(FactorProjectionValue::ExactF64SumBits(value)) => {
                    hash.update([3]);
                    hash.update(value.to_le_bytes());
                }
                None => return Err(RelQueryError::InconsistentIncrementalDelta),
            }
        }
        Ok(hash.finalize().into())
    }

    pub(crate) fn apply_signed_rows1120(
        &mut self,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        visit: impl FnOnce(
            &mut dyn FnMut(SemanticId, bool, &[Value]) -> Result<(), RelQueryError>,
        ) -> Result<(), RelQueryError>,
    ) -> Result<FactorRootEffect, RelQueryError> {
        let Some(planned) = self.plan_signed_rows1120(context, registry, visit)? else {
            return Ok(FactorRootEffect::empty(
                self.state.nodes[self.state.root_node].scope.clone(),
            ));
        };
        // A keyed Count's total can exceed i64 even when every group is valid.
        if self.is_global_count1120() {
            count_i64(&planned.patch.nodes[self.state.root_node].total.count)?;
        } else if self.is_canonical_set1121() {
            for row in &planned.root_effect.rows {
                let after = apply_signed_payload(&row.before, &row.signed)?;
                PersistentFactorState::projection_value(
                    &self.state.program,
                    planned.root_effect.scope.is_empty(),
                    &after,
                )?;
            }
        }
        self.state.commit_patch(planned.patch);
        Ok(planned.root_effect)
    }

    pub fn apply_signed_canonical_updates(
        &mut self,
        updates: &[(SemanticId, CanonicalEqKey, i64)],
    ) -> Result<(), RelQueryError> {
        let _ = self.apply_signed_canonical_updates_tracked(updates)?;
        Ok(())
    }

    fn can_extract_group_count(&self) -> bool {
        let root = &self.state.nodes[self.state.root_node];
        debug_assert_eq!(
            root.scope.as_ref(),
            self.state.program.observable.boundary(),
            "checked Factor decomposition must eliminate every non-boundary variable"
        );
        matches!(
            self.state.program.observable,
            FactorObservable::Count { .. }
        ) && !root.scope.is_empty()
            && self.state.ordered_payload.is_none()
    }

    pub fn build_group_count(
        program: FactorProgram,
        model: &FiniteModel,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        result_type: RelType,
    ) -> Result<Option<Self>, RelQueryError> {
        Ok(Self::build(program, model, context, registry, result_type)?
            .filter(Self::can_extract_group_count))
    }

    pub fn apply_signed_canonical_updates_tracked(
        &mut self,
        updates: &[(SemanticId, CanonicalEqKey, i64)],
    ) -> Result<FactorRootEffect, RelQueryError> {
        if !self.can_extract_group_count() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let planned = self.state.plan_canonical_count_updates(updates)?;
        let Some(PersistentFactorPlannedUpdate { patch, root_effect }) = planned else {
            return Ok(FactorRootEffect::empty(
                self.state.nodes[self.state.root_node].scope.clone(),
            ));
        };
        self.state.commit_patch(patch);
        Ok(root_effect)
    }

    pub fn projection_changes(
        &self,
        effect: &FactorRootEffect,
    ) -> Result<Vec<FactorProjectionChange>, RelQueryError> {
        self.state
            .projection_changes_for(effect, &self.state.program)
    }

    /// Returns whether this retained owner can serve `consumer` without building
    /// a second Factor state.
    #[must_use]
    pub fn can_serve(&self, consumer: &FactorProgram) -> bool {
        self.state.can_serve(consumer)
    }

    /// Projects one already-planned owner root effect into a certified consumer
    /// program selected by the workload compiler.
    pub fn projection_changes_for(
        &self,
        effect: &FactorRootEffect,
        consumer: &FactorProgram,
    ) -> Result<Vec<FactorProjectionChange>, RelQueryError> {
        if !self.state.can_serve(consumer) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.state.projection_changes_for(effect, consumer)
    }

    pub fn point_group_count(&self, key: &[CanonicalEqKey]) -> Result<Option<i64>, RelQueryError> {
        if !self.can_extract_group_count()
            || key.len() != self.state.program.observable.boundary().len()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let key = FactorTableKey(key.to_vec().into_boxed_slice());
        self.state.nodes[self.state.root_node]
            .rows
            .get(&key)
            .map(|payload| count_i64(&payload.count))
            .transpose()
    }

    pub fn output_value(&self) -> Result<RelationValue, RelQueryError> {
        self.state.output_value(&self.result_type)
    }

    #[must_use]
    pub fn retained_units(&self) -> u64 {
        self.state.retained_units()
    }
}

fn retained_units(nodes: &[PersistentFactorTable]) -> u64 {
    nodes
        .iter()
        .map(PersistentFactorTable::retained_units)
        .fold(0_u64, u64::saturating_add)
}
