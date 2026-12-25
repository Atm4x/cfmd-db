use super::{CanonicalRowKey, RelEvalContext, RelExpr, RelQueryError, RelationValue, Row, Value};
use crate::LinearIslandPredicate;
use crate::OccurrenceWork1105;
use crate::conditioned_projection1218::{
    merge_admitted1636, prefix_discharged1639, prefix_interval1639, prefix1218,
};
use cfmd_allocator::NativeAllocation;
use kernel_aggregate::ExactF64Sum;
use kernel_exact::ExactNatural;
use kernel_persistent::PersistentOrdMap;
use kernel_schema::RelationSemantics;
use kernel_semantics::CanonicalEqKey;
use kernel_types::SemanticId;
use std::{cell::RefCell, sync::Arc};

type Column = (usize, usize);
type Edge = (Column, Column, SemanticId);
type Adj = Vec<Vec<(usize, usize, usize, SemanticId)>>;
type Fields = Vec<(usize, usize, SemanticId)>;
type Projected<T> = Vec<(usize, T), NativeAllocation>;
type Groups = PersistentOrdMap<Arc<Projected<CanonicalEqKey>>, Message>;
type Table = PersistentOrdMap<Option<CanonicalEqKey>, Groups>;
fn budget_error() -> RelQueryError {
    RelQueryError::OccurrenceWorkBudgetExceeded1105
}
fn plus(a: usize, b: usize) -> Result<usize, RelQueryError> {
    a.checked_add(b).ok_or_else(budget_error)
}
fn times(a: usize, b: usize) -> Result<usize, RelQueryError> {
    a.checked_mul(b).ok_or_else(budget_error)
}
fn bytes<T>(n: usize) -> Result<usize, RelQueryError> {
    std::alloc::Layout::array::<T>(n)
        .map(|v| v.size())
        .map_err(|_| budget_error())
}
fn arc_bytes<T>() -> Result<usize, RelQueryError> {
    std::alloc::Layout::new::<[usize; 2]>()
        .extend(std::alloc::Layout::new::<T>())
        .map(|(v, _)| v.pad_to_align().size())
        .map_err(|_| budget_error())
}
// All retained cold tables share a single admission scope. The requested
// layout total is conservative: it retains earlier table charges until
// the final contraction result is consumed, even when children are retired.
struct ColdBytes<'a> {
    work: &'a RefCell<OccurrenceWork1105>,
    held: usize,
    key_held1648: usize,
}
impl<'a> ColdBytes<'a> {
    fn new(work: &'a RefCell<OccurrenceWork1105>) -> Self {
        Self {
            work,
            held: 0,
            key_held1648: 0,
        }
    }
    fn reserve(&mut self, n: usize) -> Result<(), RelQueryError> {
        let next = plus(self.held, n)?;
        self.work.borrow_mut().reserve_message1244(n)?;
        self.held = next;
        Ok(())
    }
    fn release(&mut self, n: usize) {
        self.held = self.held.checked_sub(n).expect("owned cold bytes");
        self.work.borrow_mut().release_message1244(n);
    }
    fn adopt_key1648(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        if let Some(next) = self.key_held1648.checked_add(bytes) {
            self.key_held1648 = next;
            Ok(())
        } else {
            self.work.borrow_mut().release_cold_extra1307(bytes);
            Err(budget_error())
        }
    }
    fn absorb(&mut self, mut other: Self) -> Result<(), RelQueryError> {
        let held = plus(self.held, other.held)?;
        let keys = plus(self.key_held1648, other.key_held1648)?;
        self.held = held;
        self.key_held1648 = keys;
        other.held = 0;
        other.key_held1648 = 0;
        Ok(())
    }
    fn charge(&self, n: usize) -> Result<(), RelQueryError> {
        self.work.borrow_mut().charge(n)
    }
}
impl Drop for ColdBytes<'_> {
    fn drop(&mut self) {
        let mut work = self.work.borrow_mut();
        work.release_message1244(self.held);
        work.release_cold_extra1307(self.key_held1648);
    }
}
struct ColdGroups<'a> {
    map: Groups,
    _owner: ColdBytes<'a>,
}
impl std::ops::Deref for ColdGroups<'_> {
    type Target = Groups;
    fn deref(&self) -> &Groups {
        &self.map
    }
}
fn insert_private<K: Ord + Clone, V: Clone>(
    map: &mut PersistentOrdMap<K, V>,
    key: K,
    value: V,
    owner: &mut ColdBytes<'_>,
) -> Result<(), RelQueryError> {
    let bound = map
        .private_insert_layout_bound1240()
        .ok_or_else(budget_error)?;
    owner.reserve(bound)?;
    let before = map.estimated_heap_bytes();
    let (next, old) = std::mem::take(map).into_insert1085(key, value);
    let retained = next.estimated_heap_bytes().saturating_sub(before);
    if old.is_some() || retained > bound {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    *map = next;
    owner.release(bound - retained);
    Ok(())
}
// Finite f64 summands have at most 2098 magnitude bits in 2^-1074 units.
fn mass_limbs(bits: usize) -> Result<usize, RelQueryError> {
    plus(bits.div_ceil(64), 2)
}
fn sum_limbs(bits: usize) -> Result<usize, RelQueryError> {
    mass_limbs(plus(bits, 2098)?)
}
fn coefficient_bytes(mass: usize, sum: usize) -> Result<usize, RelQueryError> {
    bytes::<u64>(plus(mass, sum)?)
}
fn projected_bytes<T>(n: usize) -> Result<usize, RelQueryError> {
    bytes::<(usize, T)>(n)
}
fn projected<T>() -> Projected<T> {
    Vec::new_in(NativeAllocation)
}

fn flatten<'a>(
    input: &'a RelExpr,
    eval: &RelEvalContext<'_>,
    roles: &mut Vec<&'a RelExpr>,
    edges: &mut Vec<Edge>,
    predicates: &mut Vec<(usize, LinearIslandPredicate)>,
    crossings: &mut Vec<Edge>,
) -> Result<Vec<Column>, RelQueryError> {
    if let RelExpr::JoinEq {
        left,
        right,
        left_column,
        right_column,
        equivalence,
    } = input
    {
        let mut l = flatten(left, eval, roles, edges, predicates, crossings)?;
        let r = flatten(right, eval, roles, edges, predicates, crossings)?;
        edges.push((
            *l.get(*left_column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?,
            *r.get(*right_column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?,
            *equivalence,
        ));
        l.extend(r);
        return Ok(l);
    }
    let (inner, projection, predicate) = match input {
        RelExpr::PromoteToBag(inner) => (Some(inner.as_ref()), None, None),
        RelExpr::Project {
            input: inner,
            columns,
        } if matches!(
            inner.typecheck(eval.semantic, eval.registry)?.semantics,
            RelationSemantics::Bag { .. }
        ) =>
        {
            (Some(inner.as_ref()), Some(columns.as_slice()), None)
        }
        RelExpr::FilterEqConst {
            input,
            column,
            value,
            equivalence,
        } => (
            Some(input.as_ref()),
            None,
            Some(LinearIslandPredicate::EqConst {
                source_column: *column,
                value: value.clone(),
                equivalence: *equivalence,
            }),
        ),
        RelExpr::FilterEqColumns {
            input,
            left_column,
            right_column,
            equivalence,
        } => (
            Some(input.as_ref()),
            None,
            Some(LinearIslandPredicate::EqColumns {
                left_source_column: *left_column,
                right_source_column: *right_column,
                equivalence: *equivalence,
            }),
        ),
        RelExpr::FilterOrderConst {
            input,
            column,
            value,
            ordering,
            comparison,
        } => (
            Some(input.as_ref()),
            None,
            Some(LinearIslandPredicate::OrderConst {
                source_column: *column,
                value: value.clone(),
                ordering: *ordering,
                comparison: *comparison,
            }),
        ),
        _ => (None, None, None),
    };
    if let Some(inner) = inner {
        let before = (roles.len(), edges.len(), predicates.len(), crossings.len());
        let mut cols = flatten(inner, eval, roles, edges, predicates, crossings)?;
        let accepted = if let Some(predicate) = predicate {
            let ty = inner.typecheck(eval.semantic, eval.registry)?;
            if let Some(local) = predicate.relocate_typed1229(&cols, &ty)? {
                predicates.push(local);
                true
            } else if let Some(crossing) = predicate.crossing_typed1228(&cols, &ty) {
                crossings.push(crossing);
                true
            } else {
                false
            }
        } else {
            true
        };
        if accepted {
            if let Some(projection) = projection {
                cols = projection
                    .iter()
                    .map(|&i| cols.get(i).copied().ok_or(RelQueryError::ColumnOutOfBounds))
                    .collect::<Result<_, _>>()?;
            }
            return Ok(cols);
        }
        roles.truncate(before.0);
        edges.truncate(before.1);
        predicates.truncate(before.2);
        crossings.truncate(before.3);
    }
    let id = roles.len();
    roles.push(input);
    Ok(
        (0..input.typecheck(eval.semantic, eval.registry)?.columns.len())
            .map(|c| (id, c))
            .collect(),
    )
}

#[derive(Clone)]
struct Class {
    count: usize,
    sum: ExactF64Sum,
    nonfinite: bool,
    first: usize,
    raw: Projected<Value>,
}
#[derive(Clone)]
struct Message {
    mass: ExactNatural,
    sum: ExactF64Sum,
    first: Projected<usize>,
    raw: Projected<Value>,
}

fn combine<T: Clone>(a: &Projected<T>, b: &Projected<T>) -> Projected<T> {
    // Both sorted rosters belong to disjoint source roles. Native merge
    // writes each cloned slot once; neither sorting nor reopening payloads.
    let mut result = Vec::with_capacity_in(a.len() + b.len(), NativeAllocation);
    let mut i = 0;
    let mut j = 0;
    while i < a.len() && j < b.len() {
        if a[i].0 < b[j].0 {
            result.push(a[i].clone());
            i += 1;
        } else {
            debug_assert_ne!(a[i].0, b[j].0);
            result.push(b[j].clone());
            j += 1;
        }
    }
    result.extend_from_slice(&a[i..]);
    result.extend_from_slice(&b[j..]);
    result
}
fn cold_projected_compare1637(
    left: &[(usize, CanonicalEqKey)],
    right: &[(usize, CanonicalEqKey)],
    work: &mut OccurrenceWork1105,
) -> Result<std::cmp::Ordering, RelQueryError> {
    for ((i, a), (j, b)) in left.iter().zip(right.iter()) {
        let cmp = i.cmp(j);
        if cmp.is_ne() {
            return Ok(cmp);
        }
        let cmp =
            work.compare_cold_gamma_cells1364(std::slice::from_ref(a), std::slice::from_ref(b))?;
        if cmp.is_ne() {
            return Ok(cmp);
        }
    }
    Ok(left.len().cmp(&right.len()))
}

// A fresh cold contraction retains only the winning witness per message. It
// never consumes the incremental graph, its cached masses, or the target WAL.
fn product(
    children: &[&Groups],
    key: &Projected<CanonicalEqKey>,
    mass: &ExactNatural,
    first: &Projected<usize>,
    raw: &Projected<Value>,
    class: &Class,
    measured: bool,
    track_mass: bool,
    crossings: usize,
    out: &mut Groups,
    limbs: usize,
    sum_capacity: usize,
    owner: &mut ColdBytes<'_>,
) -> Result<(), RelQueryError> {
    owner.charge(1)?;
    if let Some((child, rest)) = children.split_first() {
        let mut frame = ColdBytes::new(owner.work);
        frame.reserve(projected_bytes::<CanonicalEqKey>(key.len().min(crossings))?)?;
        let prefix = child
            .iter()
            .next()
            .map(|(k, _)| prefix1218(key, k, crossings))
            .unwrap_or_else(projected);
        let range = {
            let mut work = owner.work.borrow_mut();
            prefix_interval1639(
                child,
                &prefix,
                |k| k.as_ref(),
                |left, right| cold_projected_compare1637(left, right, &mut work),
            )?
        };
        for (k, msg) in child.iter_from_rank1103(range.start).take(range.len()) {
            owner.charge(1)?;
            let mut branch = ColdBytes::new(owner.work);
            let vectors = plus(
                projected_bytes::<CanonicalEqKey>(plus(key.len(), k.len())?)?,
                plus(
                    projected_bytes::<usize>(plus(first.len(), msg.first.len())?)?,
                    projected_bytes::<Value>(plus(raw.len(), msg.raw.len())?)?,
                )?,
            )?;
            branch.reserve(plus(vectors, bytes::<u64>(times(limbs, 3)?)?)?)?;
            let Some(joined) = merge_admitted1636(key, k, crossings, |id, a, b| {
                if prefix_discharged1639(&prefix, id) {
                    Ok(true)
                } else {
                    Ok(owner
                        .work
                        .borrow_mut()
                        .compare_cold_gamma_cells1364(
                            std::slice::from_ref(a),
                            std::slice::from_ref(b),
                        )?
                        .is_eq())
                }
            })?
            else {
                continue;
            };
            let mut m = mass.clone();
            if track_mass {
                m.multiply_assign(&msg.mass);
            }
            product(
                rest,
                &joined,
                &m,
                &combine(first, &msg.first),
                &combine(raw, &msg.raw),
                class,
                measured,
                track_mass,
                crossings,
                out,
                limbs,
                sum_capacity,
                owner,
            )?;
        }
    } else {
        let mut frame = ColdBytes::new(owner.work);
        let payload = plus(
            projected_bytes::<usize>(first.len())?,
            projected_bytes::<Value>(raw.len())?,
        )?;
        frame.reserve(plus(
            payload,
            times(coefficient_bytes(limbs, sum_capacity)?, 5)?,
        )?)?;
        let count = if track_mass {
            let mut count = mass.clone();
            count.multiply_assign(&ExactNatural::from_u128(class.count as u128));
            count
        } else {
            ExactNatural::zero()
        };
        if !out.contains_key(key) {
            owner.reserve(plus(
                plus(
                    projected_bytes::<CanonicalEqKey>(key.len())?,
                    arc_bytes::<Projected<CanonicalEqKey>>()?,
                )?,
                plus(payload, coefficient_bytes(limbs, sum_capacity)?)?,
            )?)?;
            insert_private(
                out,
                Arc::new(key.clone()),
                Message {
                    mass: ExactNatural::zero(),
                    sum: Default::default(),
                    first: first.clone(),
                    raw: raw.clone(),
                },
                owner,
            )?;
        }
        let msg = out
            .get_mut(key)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if track_mass {
            msg.mass
                .try_reserve_limbs1244(limbs)
                .map_err(|_| budget_error())?;
            if !msg.mass.checked_add_assign_reserved1240(&count) {
                return Err(budget_error());
            }
        }
        if measured {
            if class.nonfinite {
                return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());
            }
            let mut s = class.sum.clone();
            s.multiply_exact(mass);
            msg.sum
                .try_reserve_limbs1244(sum_capacity)
                .map_err(|_| budget_error())?;
            msg.sum.merge(&s);
        }
        if first < &msg.first {
            msg.first = first.clone();
            msg.raw = raw.clone();
        }
    }
    Ok(())
}

struct RankProbe1230<'a> {
    rows: &'a [Vec<Row>],
    prefix: &'a [usize],
    upper: usize,
    target: &'a Projected<CanonicalEqKey>,
}

fn class_at1649<'a>(
    classes: &'a mut PersistentOrdMap<CanonicalRowKey, Class>,
    keys: &CanonicalRowKey,
    owner: &mut ColdBytes<'_>,
) -> Result<Option<&'a mut Class>, RelQueryError> {
    let meter = owner.work;
    classes.try_get_mut_admitted1298(
        keys,
        |left, right| {
            meter
                .borrow_mut()
                .compare_cold_gamma_cells1364(left.as_slice(), right.as_slice())
        },
        |copies| owner.reserve(copies.ok_or_else(budget_error)?),
    )
}
fn store_class1649(
    classes: &mut PersistentOrdMap<CanonicalRowKey, Class>,
    keys: CanonicalRowKey,
    class: Class,
    owner: &mut ColdBytes<'_>,
) -> Result<(), RelQueryError> {
    let meter = owner.work;
    let base = classes.estimated_heap_bytes();
    let growth = classes
        .private_insert_layout_bound1240()
        .ok_or_else(budget_error)?;
    let mut reserved = 0;
    let old = classes.try_insert_admitted1298(
        keys,
        class,
        |left, right| {
            meter
                .borrow_mut()
                .compare_cold_gamma_cells1364(left.as_slice(), right.as_slice())
        },
        |copies| {
            reserved = plus(copies.ok_or_else(budget_error)?, growth)?;
            owner.reserve(reserved)
        },
    )?;
    if old.is_some() {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    let resident = classes
        .estimated_heap_bytes()
        .checked_sub(base)
        .ok_or_else(budget_error)?;
    owner.release(reserved.checked_sub(resident).ok_or_else(budget_error)?);
    Ok(())
}
fn fold(
    role: usize,
    parent: Option<(usize, usize, SemanticId)>,
    roles: &[&RelExpr],
    adj: &Adj,
    fields: &[Fields],
    predicates: &[Vec<LinearIslandPredicate>],
    constraints: &[Fields],
    crossings: usize,
    measure: Option<Column>,
    track_mass: bool,
    eval: &RelEvalContext<'_>,
    probe: Option<&RankProbe1230<'_>>,
    owner: &mut ColdBytes<'_>,
) -> Result<(Table, usize), RelQueryError> {
    let mut frame = ColdBytes::new(owner.work);
    frame.reserve(bytes::<(usize, SemanticId, Table)>(adj[role].len())?)?;
    let mut children = Vec::with_capacity(adj[role].len());
    let mut child_bits = 0usize;
    for &(child, column, other, eq) in &adj[role] {
        if parent.is_some_and(|(p, _, _)| p == child) {
            continue;
        }
        let (table, bits) = fold(
            child,
            Some((role, other, eq)),
            roles,
            adj,
            fields,
            predicates,
            constraints,
            crossings,
            measure,
            track_mass,
            eval,
            probe,
            owner,
        )?;
        child_bits = plus(child_bits, bits)?;
        children.push((column, eq, table));
    }
    let local_measure = measure.filter(|(r, _)| *r == role).map(|(_, c)| c);
    let local_sum = if local_measure.is_some() {
        sum_limbs(usize::BITS as usize)?
    } else {
        0
    };
    let key_count = plus(
        plus(usize::from(parent.is_some()), children.len())?,
        plus(constraints[role].len(), fields[role].len())?,
    )?;
    let mut classes = PersistentOrdMap::<CanonicalRowKey, Class>::default();
    let mut seen = 0usize;
    let mut visit = |row: &[Value], current: usize| -> Result<(), RelQueryError> {
        owner.charge(1)?;
        seen = plus(seen, 1)?;
        for predicate in &predicates[role] {
            owner.charge(1)?;
            if owner.work.borrow().native_cold_scan1265() {
                if !owner.work.borrow_mut().admit_native_cold_predicate1653(
                    predicate,
                    row,
                    eval.semantic,
                    eval.registry,
                )? {
                    return Ok(());
                }
                continue;
            }
            let (a, b) = match predicate {
                LinearIslandPredicate::EqConst {
                    source_column,
                    value,
                    ..
                }
                | LinearIslandPredicate::OrderConst {
                    source_column,
                    value,
                    ..
                } => (
                    row.get(*source_column)
                        .ok_or(RelQueryError::ColumnOutOfBounds)?,
                    value,
                ),
                LinearIslandPredicate::EqColumns {
                    left_source_column,
                    right_source_column,
                    ..
                } => (
                    row.get(*left_source_column)
                        .ok_or(RelQueryError::ColumnOutOfBounds)?,
                    row.get(*right_source_column)
                        .ok_or(RelQueryError::ColumnOutOfBounds)?,
                ),
            };
            let mut tmp = ColdBytes::new(owner.work);
            let key_bound = |v: &Value| owner.work.borrow_mut().key_backing_bound1243(v);
            let sort_bound = |v: &Value| {
                kernel_semantics::canonical_normalization_scratch_bound1242(v)
                    .ok_or_else(budget_error)
            };
            tmp.reserve(plus(
                plus(key_bound(a)?, key_bound(b)?)?,
                sort_bound(a)?.max(sort_bound(b)?),
            )?)?;
            if !predicate.accepts1218(row, eval.semantic, eval.registry)? {
                return Ok(());
            }
        }
        let columns = parent
            .iter()
            .map(|&(_, c, eq)| (c, eq))
            .chain(children.iter().map(|(c, eq, _)| (*c, *eq)))
            .chain(
                constraints[role]
                    .iter()
                    .chain(&fields[role])
                    .map(|&(_, c, eq)| (c, eq)),
            );
        let mut key_owner = ColdBytes::new(owner.work);
        key_owner.reserve(
            CanonicalRowKey::requested_layout_bytes(key_count).ok_or_else(budget_error)?,
        )?;
        let mut keys = CanonicalRowKey::with_capacity(key_count);
        for (col, eq) in columns {
            owner.charge(1)?;
            let value = row.get(col).ok_or(RelQueryError::ColumnOutOfBounds)?;
            let is_native = owner.work.borrow().native_cold_scan1265();
            if is_native {
                let (canonical, backing) = owner.work.borrow_mut().cold_eager_eq_key1423(
                    eval.semantic,
                    eval.registry,
                    eq,
                    value,
                )?;
                key_owner.adopt_key1648(backing)?;
                keys.push(canonical);
            } else {
                let backing = if matches!(value, Value::Text(_))
                    && eval
                        .registry
                        .resolve_primitive_equivalence(eval.semantic, eq)?
                        .is_some_and(|resolved| {
                            resolved.contract() == kernel_semantics::EquivalenceModule::TextExact
                        }) {
                    0
                } else {
                    owner.work.borrow_mut().key_backing_bound1243(value)?
                };
                key_owner.reserve(backing)?;
                let mut tmp = ColdBytes::new(owner.work);
                tmp.reserve(
                    kernel_semantics::canonical_normalization_scratch_bound1242(value)
                        .ok_or_else(budget_error)?,
                )?;
                keys.push(
                    eval.registry
                        .canonical_equivalence_key(eval.semantic, eq, value)?,
                );
            }
        }
        // A Rank census is for one fixed closed output key. Restrict its
        // local roles before contraction; the independent fresh fold still
        // checks all separators and crossings, and retains no raw witness.
        if let Some(probe) = probe {
            let offset = usize::from(parent.is_some()) + children.len() + constraints[role].len();
            for (i, (pos, _, _)) in fields[role].iter().enumerate() {
                let Some((coordinate, value)) = probe.target.get(*pos) else {
                    return Ok(());
                };
                if *coordinate != crossings + *pos
                    || !owner
                        .work
                        .borrow_mut()
                        .compare_cold_gamma_cells1364(
                            std::slice::from_ref(value),
                            std::slice::from_ref(&keys[offset + i]),
                        )?
                        .is_eq()
                {
                    return Ok(());
                }
            }
        }
        // A private class is sought by its exact typed cells only once.
        // On absence initialize the complete class before its one publication.
        let update = |class: &mut Class, owner: &mut ColdBytes<'_>| -> Result<(), RelQueryError> {
            class.count = class
                .count
                .checked_add(1)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if let Some(c) = local_measure {
                let Some(Value::F64Bits(bits)) = row.get(c) else {
                    return Err(RelQueryError::TypeMismatch);
                };
                let v = f64::from_bits(*bits);
                if v.is_finite() {
                    let mut tmp = ColdBytes::new(owner.work);
                    tmp.reserve(bytes::<u64>(times(local_sum, 5)?)?)?;
                    class
                        .sum
                        .try_reserve_limbs1244(local_sum)
                        .map_err(|_| budget_error())?;
                    class.sum.add(v)?;
                } else {
                    class.nonfinite = true;
                }
            }
            Ok(())
        };
        if let Some(class) = class_at1649(&mut classes, &keys, owner)? {
            update(class, owner)?;
        } else {
            let raw_count = if probe.is_none() {
                fields[role].len()
            } else {
                0
            };
            owner.reserve(plus(
                projected_bytes::<Value>(raw_count)?,
                bytes::<u64>(local_sum)?,
            )?)?;
            let mut raw = Vec::with_capacity_in(raw_count, NativeAllocation);
            if probe.is_none() {
                for &(position, col, _) in &fields[role] {
                    raw.push((
                        position,
                        row.get(col)
                            .cloned()
                            .ok_or(RelQueryError::ColumnOutOfBounds)?,
                    ));
                }
            }
            let mut class = Class {
                count: 0,
                sum: Default::default(),
                nonfinite: false,
                first: current,
                raw,
            };
            update(&mut class, owner)?;
            store_class1649(&mut classes, keys, class, owner)?;
            owner.absorb(key_owner)?;
        }
        Ok(())
    };
    if let Some(probe) = probe {
        let rows = &probe.rows[role];
        if let Some(&at) = probe.prefix.get(role) {
            visit(
                rows.get(at)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
                at,
            )?;
        } else {
            let end = if role == probe.prefix.len() {
                probe.upper.saturating_add(1).min(rows.len())
            } else {
                rows.len()
            };
            for (at, row) in rows[..end].iter().enumerate() {
                visit(row, at)?;
            }
        }
    } else if let RelExpr::Scan(rel) = roles[role] {
        let mut at = 0usize;
        eval.source.visit_rows(*rel, &mut |row| {
            visit(row, at)?;
            at = at
                .checked_add(1)
                .ok_or(RelQueryError::DerivedIdentityExhausted)?;
            Ok(())
        })?;
    } else {
        for (at, row) in roles[role]
            .evaluate_unchecked(eval)?
            .into_rows()
            .iter()
            .enumerate()
        {
            visit(row, at)?;
        }
    }
    let bits = plus(child_bits, seen.max(1).ilog2() as usize + 1)?;
    let limbs = mass_limbs(bits)?;
    let sum_capacity = if local_measure.is_some() {
        sum_limbs(bits)?
    } else {
        0
    };
    let mut out = Table::default();
    let offset = usize::from(parent.is_some());
    for (keys, class) in classes.iter() {
        owner.charge(1)?;
        let mut tmp = ColdBytes::new(owner.work);
        tmp.reserve(plus(
            bytes::<&Groups>(children.len())?,
            plus(
                projected_bytes::<CanonicalEqKey>(plus(
                    constraints[role].len(),
                    fields[role].len(),
                )?)?,
                plus(
                    projected_bytes::<usize>(usize::from(probe.is_none()))?,
                    bytes::<u64>(1)?,
                )?,
            )?,
        )?)?;
        let mut buckets = Vec::with_capacity_in(children.len(), NativeAllocation);
        for (i, (_, _, table)) in children.iter().enumerate() {
            if let Some(bucket) = table.get(&Some(keys[offset + i].clone())) {
                buckets.push(bucket);
            } else {
                break;
            }
        }
        if buckets.len() != children.len() {
            continue;
        }
        let separator = parent.map(|_| keys[0].clone());
        let mut group = Vec::with_capacity_in(
            plus(constraints[role].len(), fields[role].len())?,
            NativeAllocation,
        );
        for (i, &(id, _, _)) in constraints[role].iter().enumerate() {
            group.push((id, keys[offset + children.len() + i].clone()));
        }
        for (i, &(pos, _, _)) in fields[role].iter().enumerate() {
            group.push((
                crossings + pos,
                keys[offset + children.len() + constraints[role].len() + i].clone(),
            ));
        }
        let mut first = Vec::with_capacity_in(usize::from(probe.is_none()), NativeAllocation);
        if probe.is_none() {
            first.push((role, class.first));
        }
        if !out.contains_key(&separator) {
            insert_private(&mut out, separator.clone(), Groups::default(), owner)?;
        }
        product(
            &buckets,
            &group,
            &ExactNatural::one(),
            &first,
            &class.raw,
            class,
            local_measure.is_some(),
            track_mass,
            crossings,
            out.get_mut(&separator)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
            limbs,
            sum_capacity,
            owner,
        )?;
    }
    Ok((out, bits))
}

struct ColdTree1230<'a> {
    roles: Vec<&'a RelExpr>,
    adj: Adj,
    fields: Vec<Fields>,
    predicates: Vec<Vec<LinearIslandPredicate>>,
    constraints: Vec<Fields>,
    crossings: usize,
    measured: Option<Column>,
    root: usize,
}
impl<'a> ColdTree1230<'a> {
    fn prepare(
        input: &'a RelExpr,
        columns: &[usize],
        equivalences: &[SemanticId],
        measure: Option<usize>,
        eval: &RelEvalContext<'_>,
    ) -> Result<Option<Self>, RelQueryError> {
        let mut roles = Vec::new();
        let mut edges = Vec::new();
        let mut local = Vec::new();
        let mut crossings = Vec::new();
        let cols = flatten(
            input,
            eval,
            &mut roles,
            &mut edges,
            &mut local,
            &mut crossings,
        )?;
        if roles.len() < 2 {
            return Ok(None);
        }
        let mut predicates = vec![Vec::new(); roles.len()];
        for (role, predicate) in local {
            predicates[role].push(predicate);
        }
        let mut constraints = vec![Vec::new(); roles.len()];
        for (id, ((a, l), (b, r), eq)) in crossings.iter().copied().enumerate() {
            constraints[a].push((id, l, eq));
            constraints[b].push((id, r, eq));
        }
        let measured = measure
            .map(|i| cols.get(i).copied().ok_or(RelQueryError::ColumnOutOfBounds))
            .transpose()?;
        let mut fields = vec![Vec::new(); roles.len()];
        for (pos, (&i, &eq)) in columns.iter().zip(equivalences).enumerate() {
            let &(r, c) = cols.get(i).ok_or(RelQueryError::ColumnOutOfBounds)?;
            fields[r].push((pos, c, eq));
        }
        let mut adj = vec![Vec::new(); roles.len()];
        for ((a, ac), (b, bc), eq) in edges {
            adj[a].push((b, ac, bc, eq));
            adj[b].push((a, bc, ac, eq));
        }
        let root = measured.map_or_else(
            || fields.iter().position(|f| !f.is_empty()).unwrap_or(0),
            |(r, _)| r,
        );
        Ok(Some(Self {
            roles,
            adj,
            fields,
            predicates,
            constraints,
            crossings: crossings.len(),
            measured,
            root,
        }))
    }
    fn contract<'w>(
        &self,
        track_mass: bool,
        eval: &RelEvalContext<'w>,
        probe: Option<&RankProbe1230<'_>>,
    ) -> Result<ColdGroups<'w>, RelQueryError> {
        let mut owner = ColdBytes::new(eval.work1244);
        let (table, _) = fold(
            self.root,
            None,
            &self.roles,
            &self.adj,
            &self.fields,
            &self.predicates,
            &self.constraints,
            self.crossings,
            self.measured,
            track_mass,
            eval,
            probe,
            &mut owner,
        )?;
        let (_, groups) = table.into_remove1085(&None);
        let groups = groups.unwrap_or_default();
        if groups
            .keys()
            .any(|key| key.iter().any(|(id, _)| *id < self.crossings))
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(ColdGroups {
            map: groups,
            _owner: owner,
        })
    }
}
fn contract1220<'w>(
    input: &RelExpr,
    columns: &[usize],
    equivalences: &[SemanticId],
    measure: Option<usize>,
    track_mass: bool,
    eval: &RelEvalContext<'w>,
) -> Result<Option<ColdGroups<'w>>, RelQueryError> {
    let _phase = cfmd_allocator::AllocationPhase::start("query1216_cold_projected_tree");
    let Some(spec) = ColdTree1230::prepare(input, columns, equivalences, measure, eval)? else {
        return Ok(None);
    };
    Ok(Some(spec.contract(track_mass, eval, None)?))
}

fn cold_debt1231<'w>(
    input: &RelExpr,
    eqs: &[SemanticId],
    eval: &RelEvalContext<'w>,
) -> Result<Debt1221<'w>, RelQueryError> {
    match evaluate_debt1220(input, eqs, eval)? {
        Some(v) => Ok(v),
        None => collect_debt1221(input, eqs, eval),
    }
}
fn cold_rank_suffix1231(
    input: &RelExpr,
    eqs: &[SemanticId],
    debt: &Debt1221,
    eval: &RelEvalContext<'_>,
    emit_cap: Option<usize>,
) -> Result<Vec<Row>, RelQueryError> {
    if let Some(value) = evaluate_rank_difference1230(input, eqs, debt, eval, emit_cap)? {
        return Ok(value.into_rows());
    }
    let mut debt = debt.copy1246()?;
    let mut result = Vec::new();
    for row in input.evaluate_unchecked(eval)?.into_rows() {
        if debt.consume_row1246(&row, eqs, eval)? {
            continue;
        }
        require_cold_emit_extent1277(result.len(), 1, emit_cap)?;
        result.push(row);
    }
    Ok(result)
}
fn require_cold_emit_extent1277(
    current: usize,
    additional: usize,
    limit: Option<usize>,
) -> Result<(), RelQueryError> {
    let needed = plus(current, additional)?;
    if limit.is_some_and(|cap| needed > cap) {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok(())
}
struct ColdSupport1246<'w> {
    map: PersistentOrdMap<CanonicalEqKey, ()>,
    _owner: ColdBytes<'w>,
}
impl ColdSupport1246<'_> {
    fn contains(&self, key: &CanonicalEqKey) -> bool {
        self.map.contains_key(key)
    }
}
fn anti_support1232<'w>(
    right: &RelExpr,
    column: usize,
    eq: SemanticId,
    eval: &RelEvalContext<'w>,
) -> Result<ColdSupport1246<'w>, RelQueryError> {
    let (value, actual) = RelExpr::eval_anti_support1220(right, column, eq, eval)?;
    let mut map = PersistentOrdMap::default();
    let mut owner = ColdBytes::new(eval.work1244);
    for row in value.into_rows() {
        let mut key_owner = ColdBytes::new(eval.work1244);
        let key = cold_atom1246(
            row.get(actual).ok_or(RelQueryError::ColumnOutOfBounds)?,
            eq,
            eval,
            &mut key_owner,
        )?;
        if !map.contains_key(&key) {
            insert_private(&mut map, key, (), &mut owner)?;
            owner.absorb(key_owner)?;
        }
    }
    Ok(ColdSupport1246 { map, _owner: owner })
}
// Cold rank probes reconstruct order from source ordinals, not the hot
// derivation graph or its preimage postings. Union prefixes distinguish its
// branches, while Difference/Anti/Project preserve the selected input order.
// The merge may retain a winning/pivot order and probe another stream. Keep
// each actual callback's row and ordinal layout charged until its last use
// or explicit transfer into the final output owner.
struct ColdRankRow1279<'w> {
    row: Row,
    owner: ColdBytes<'w>,
}

fn cold_rank_at1233<'w>(
    input: &RelExpr,
    eqs: &[SemanticId],
    key: &CanonicalRowKey,
    mut rank: ExactNatural,
    eval: &RelEvalContext<'w>,
) -> Result<(Vec<usize>, ColdRankRow1279<'w>), RelQueryError> {
    let invalid = || RelQueryError::InconsistentIncrementalDelta;
    match input {
        RelExpr::Union { left, right } => {
            let mass = cold_debt1231(left, eqs, eval)?;
            let n = mass.get(key).cloned().unwrap_or_default();
            let (side, child) = if rank < n {
                (0, left)
            } else {
                if !rank.checked_sub_assign(&n) {
                    return Err(invalid());
                }
                (1, right)
            };
            let (order, mut probe) = cold_rank_at1233(child, eqs, key, rank, eval)?;
            let previous = bytes::<usize>(order.len())?;
            let width = plus(order.len(), 1)?;
            probe.owner.reserve(bytes::<usize>(width)?)?;
            let mut path = Vec::with_capacity(width);
            path.push(side);
            path.extend(order);
            probe.owner.release(previous);
            return Ok((path, probe));
        }
        RelExpr::Difference { left, right } => {
            if let Some(debt) = cold_debt1231(right, eqs, eval)?.get(key) {
                rank.add_assign(debt);
            }
            return cold_rank_at1233(left, eqs, key, rank, eval);
        }
        RelExpr::AntiJoin {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } if eqs.get(*left_column) == Some(equivalence) => {
            if anti_support1232(right, *right_column, *equivalence, eval)?
                .contains(key.get(*left_column).ok_or_else(invalid)?)
            {
                return Err(invalid());
            }
            return cold_rank_at1233(left, eqs, key, rank, eval);
        }
        _ => {}
    }
    if let Some(spec) =
        ColdTree1230::prepare(input, &(0..eqs.len()).collect::<Vec<_>>(), eqs, None, eval)?
    {
        let mut frame = ColdBytes::new(eval.work1244);
        let width = spec.roles.len();
        frame.reserve(plus(
            bytes::<Vec<Row>>(width)?,
            bytes::<usize>(times(width, 2)?)?,
        )?)?;
        frame.reserve(projected_bytes::<CanonicalEqKey>(key.len())?)?;
        let mut rows = Vec::with_capacity(width);
        for role in &spec.roles {
            rows.push(role.evaluate_unchecked(eval)?.into_rows());
        }
        let sizes = rows.iter().map(Vec::len).collect::<Vec<_>>();
        let mut group = Vec::with_capacity_in(key.len(), NativeAllocation);
        group.extend(
            key.iter()
                .cloned()
                .enumerate()
                .map(|(i, k)| (spec.crossings + i, k)),
        );
        let ordinals =
            crate::conditioned_projection1218::select_rank1230(&sizes, rank, |prefix, upper| {
                let groups = spec.contract(
                    true,
                    eval,
                    Some(&RankProbe1230 {
                        rows: &rows,
                        prefix,
                        upper,
                        target: &group,
                    }),
                )?;
                Ok(groups
                    .get(&group)
                    .map_or_else(ExactNatural::zero, |m| m.mass.clone()))
            })?;
        let mut owner = ColdBytes::new(eval.work1244);
        owner.reserve(plus(bytes::<Value>(eqs.len())?, bytes::<usize>(width)?)?)?;
        let mut raw = vec![Value::Unit; eqs.len()];
        for (role, fields) in spec.fields.iter().enumerate() {
            for &(pos, col, _) in fields {
                raw[pos] = rows[role][ordinals[role]][col].clone();
            }
        }
        return Ok((
            ordinals.into_iter().collect(),
            ColdRankRow1279 { row: raw, owner },
        ));
    }
    if let RelExpr::Project { input, columns } = input {
        let ty = input.typecheck(eval.semantic, eval.registry)?;
        if let RelationSemantics::Bag {
            column_equivalences,
        } = ty.semantics
        {
            if let Some(masses) = evaluate_debt1220(input, &column_equivalences, eval)? {
                let mut frame = ColdBytes::new(eval.work1244);
                frame.reserve(plus(
                    bytes::<&CanonicalRowKey>(masses.map.len())?,
                    bytes::<&ExactNatural>(masses.map.len())?,
                )?)?;
                let mut keys = Vec::with_capacity(masses.map.len());
                let mut counts = Vec::with_capacity(masses.map.len());
                for (raw, mass) in masses.iter() {
                    frame.charge(1)?;
                    if columns.len() == key.len()
                        && columns
                            .iter()
                            .zip(key.iter())
                            .all(|(&c, v)| raw.get(c) == Some(v))
                    {
                        keys.push(raw);
                        counts.push(mass);
                    }
                }
                let layout = crate::conditioned_projection1218::RankMergeLayout1235::new(&counts)?;
                frame.reserve(layout.bytes)?;
                let (order, mut probe) =
                    crate::conditioned_projection1218::select_merged_rank_with_layout1235(
                        &counts,
                        rank,
                        layout,
                        |i, r| {
                            cold_rank_at1233(input, &column_equivalences, keys[i], r.clone(), eval)
                        },
                    )?;
                let previous = bytes::<Value>(probe.row.len())?;
                probe.owner.reserve(bytes::<Value>(columns.len())?)?;
                probe.row = project_row1246(&probe.row, columns)?;
                probe.owner.release(previous);
                return Ok((order, probe));
            }
        }
    }
    if let RelExpr::PromoteToBag(child) = input {
        if matches!(
            child.typecheck(eval.semantic, eval.registry)?.semantics,
            RelationSemantics::Bag { .. }
        ) {
            return cold_rank_at1233(child, eqs, key, rank, eval);
        }
    }
    let mut at = rank
        .to_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(invalid)?;
    for (i, row) in input
        .evaluate_unchecked(eval)?
        .into_rows()
        .into_iter()
        .enumerate()
    {
        if &crate::canonical_row_key(&row, eqs, eval.semantic, eval.registry)? == key {
            if at == 0 {
                let mut owner = ColdBytes::new(eval.work1244);
                owner.reserve(plus(bytes::<Value>(row.len())?, bytes::<usize>(1)?)?)?;
                return Ok((vec![i], ColdRankRow1279 { row, owner }));
            }
            at -= 1;
        }
    }
    Err(invalid())
}
fn project_rank_key1233(
    key: &CanonicalRowKey,
    columns: &[usize],
) -> Result<CanonicalRowKey, RelQueryError> {
    CanonicalRowKey::try_from_iter(
        columns
            .iter()
            .map(|&c| key.get(c).cloned().ok_or(RelQueryError::ColumnOutOfBounds)),
    )
}
fn project_row1246(row: &Row, columns: &[usize]) -> Result<Row, RelQueryError> {
    let mut result = Vec::with_capacity(columns.len());
    for &c in columns {
        result.push(
            row.get(c)
                .cloned()
                .ok_or(RelQueryError::ColumnOutOfBounds)?,
        );
    }
    Ok(result)
}
fn reserve_output_vec1246<T>(
    result: &mut Vec<T>,
    additional: usize,
    owner: &mut ColdBytes<'_>,
) -> Result<(), RelQueryError> {
    let needed = plus(result.len(), additional)?;
    if needed > result.capacity() {
        owner.reserve(bytes::<T>(needed)?)?;
        result
            .try_reserve_exact(additional)
            .map_err(|_| RelQueryError::DerivedIdentityExhausted)?;
    }
    Ok(())
}
fn cold_project_rank_suffix1233(
    input: &RelExpr,
    columns: &[usize],
    debt: &Debt1221,
    eval: &RelEvalContext<'_>,
    emit_cap: Option<usize>,
) -> Result<Option<RelationValue>, RelQueryError> {
    let ty = input.typecheck(eval.semantic, eval.registry)?;
    let RelationSemantics::Bag {
        column_equivalences,
    } = ty.semantics
    else {
        return Ok(None);
    };
    let Some(masses) = evaluate_debt1220(input, &column_equivalences, eval)? else {
        return Ok(None);
    };
    // One exact-length sorted preimage roster, borrowing the original cold
    // keys and coefficients. No second per-class tree or coefficient clone.
    let mut owner = ColdBytes::new(eval.work1244);
    owner.reserve(bytes::<(CanonicalRowKey, &CanonicalRowKey, &ExactNatural)>(
        masses.map.len(),
    )?)?;
    let mut groups = Vec::with_capacity(masses.map.len());
    for (key, mass) in masses.iter() {
        owner.charge(1)?;
        owner.reserve(
            CanonicalRowKey::requested_layout_bytes(columns.len()).ok_or_else(budget_error)?,
        )?;
        groups.push((project_rank_key1233(key, columns)?, key, mass));
    }
    groups.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    let mut output = ColdBytes::new(eval.work1244);
    let mut result = Vec::new();
    for group in groups.chunk_by(|a, b| a.0 == b.0) {
        let key = &group[0].0;
        let mut frame = ColdBytes::new(eval.work1244);
        frame.reserve(bytes::<&ExactNatural>(group.len())?)?;
        let counts = group.iter().map(|(_, _, m)| *m).collect::<Vec<_>>();
        let carry = if counts.len() <= 1 {
            0
        } else {
            (usize::BITS - (counts.len() - 1).leading_zeros()) as usize
        };
        let total_bits = plus(counts.iter().map(|m| m.bit_len()).max().unwrap_or(0), carry)?;
        let old = debt.get(key);
        let limbs = mass_limbs(total_bits.max(old.map_or(0, ExactNatural::bit_len)))?;
        frame.reserve(bytes::<u64>(times(limbs, 3)?)?)?;
        frame.reserve(bytes::<u64>(1)?)?;
        let mut total = ExactNatural::try_with_limb_capacity(limbs).map_err(|_| budget_error())?;
        let mut rank = ExactNatural::try_with_limb_capacity(limbs).map_err(|_| budget_error())?;
        if let Some(old) = old {
            rank.clone_from(old);
        }
        for mass in &counts {
            if !total.checked_add_assign_reserved1240(mass) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        if !total.checked_sub_assign(&rank) || total.is_zero() {
            continue;
        }
        let count = total
            .to_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or(RelQueryError::DerivedIdentityExhausted)?;
        require_cold_emit_extent1277(result.len(), count, emit_cap)?;
        reserve_output_vec1246(&mut result, count, &mut output)?;
        output.reserve(bytes::<Value>(times(count, columns.len())?)?)?;
        let layout = crate::conditioned_projection1218::RankMergeLayout1235::new(&counts)?;
        frame.reserve(layout.bytes)?;
        let one = ExactNatural::one();
        for _ in 0..count {
            let (order, probe) =
                crate::conditioned_projection1218::select_merged_rank_with_layout1235(
                    &counts,
                    rank.clone(),
                    layout,
                    |i, r| {
                        cold_rank_at1233(input, &column_equivalences, group[i].1, r.clone(), eval)
                    },
                )?;
            let projected = project_row1246(&probe.row, columns)?;
            let ColdRankRow1279 { row, mut owner } = probe;
            let previous = bytes::<Value>(row.len())?;
            drop(row);
            owner.release(previous);
            output.absorb(owner)?;
            result.push((order, projected));
            if !rank.checked_add_assign_reserved1240(&one) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
    }
    result.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    output.reserve(bytes::<Row>(result.len())?)?;
    Ok(Some(RelationValue::Bag(
        result.into_iter().map(|(_, r)| r).collect(),
    )))
}
pub(super) fn evaluate_rank_difference1230(
    input: &RelExpr,
    eqs: &[SemanticId],
    debt: &Debt1221,
    eval: &RelEvalContext<'_>,
    emit_cap: Option<usize>,
) -> Result<Option<RelationValue>, RelQueryError> {
    match input {
        RelExpr::AntiJoin {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } if eqs.get(*left_column) == Some(equivalence) => {
            let Some(left_mass) = evaluate_debt1220(left, eqs, eval)? else {
                return Ok(None);
            };
            let support = anti_support1232(right, *right_column, *equivalence, eval)?;
            let mut total = debt.copy1246()?;
            for (key, mass) in left_mass.iter() {
                if support.contains(
                    key.get(*left_column)
                        .ok_or(RelQueryError::ColumnOutOfBounds)?,
                ) {
                    total.replace1246(key.clone(), mass)?;
                }
            }
            return Ok(Some(RelationValue::Bag(cold_rank_suffix1231(
                left, eqs, &total, eval, emit_cap,
            )?)));
        }
        RelExpr::Union { left, right } => {
            let left_mass = cold_debt1231(left, eqs, eval)?;
            let mut right_debt = debt.copy1246()?;
            right_debt.retain1246(|key, value| {
                if let Some(mass) = left_mass.get(key) {
                    if !value.checked_sub_assign(mass) {
                        return false;
                    }
                }
                !value.is_zero()
            })?;
            let mut rows = cold_rank_suffix1231(left, eqs, debt, eval, emit_cap)?;
            let remaining = emit_cap
                .map(|n| {
                    n.checked_sub(rows.len())
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)
                })
                .transpose()?;
            rows.extend(cold_rank_suffix1231(
                right,
                eqs,
                &right_debt,
                eval,
                remaining,
            )?);
            return Ok(Some(RelationValue::Bag(rows)));
        }
        RelExpr::Difference { left, right } => {
            let mut total = cold_debt1231(right, eqs, eval)?;
            for (key, value) in debt.iter() {
                total.add1246(key.clone(), value)?;
            }
            return Ok(Some(RelationValue::Bag(cold_rank_suffix1231(
                left, eqs, &total, eval, emit_cap,
            )?)));
        }
        _ => {}
    }
    let Some(spec) =
        ColdTree1230::prepare(input, &(0..eqs.len()).collect::<Vec<_>>(), eqs, None, eval)?
    else {
        if let RelExpr::Project { input, columns } = input {
            return cold_project_rank_suffix1233(input, columns, debt, eval, emit_cap);
        }
        return Ok(None);
    };
    let mut rows = Vec::with_capacity(spec.roles.len());
    for role in &spec.roles {
        rows.push(role.evaluate_unchecked(eval)?.into_rows());
    }
    let sizes = rows.iter().map(Vec::len).collect::<Vec<_>>();
    let groups = spec.contract(true, eval, None)?;
    let mut output = ColdBytes::new(eval.work1244);
    let mut result = Vec::new();
    for (group, msg) in groups.iter() {
        let key = group
            .iter()
            .map(|(_, v)| v.clone())
            .collect::<CanonicalRowKey>();
        let mut rank = debt.get(&key).cloned().unwrap_or_default();
        let mut count = msg.mass.clone();
        if !count.checked_sub_assign(&rank) || count.is_zero() {
            continue;
        }
        let n = count
            .to_u64()
            .and_then(|v| usize::try_from(v).ok())
            .ok_or(RelQueryError::DerivedIdentityExhausted)?;
        require_cold_emit_extent1277(result.len(), n, emit_cap)?;
        reserve_output_vec1246(&mut result, n, &mut output)?;
        output.reserve(plus(
            bytes::<Value>(times(n, eqs.len())?)?,
            bytes::<usize>(times(n, sizes.len())?)?,
        )?)?;
        for _ in 0..n {
            let ordinals = crate::conditioned_projection1218::select_rank1230(
                &sizes,
                rank.clone(),
                |prefix, upper| {
                    let groups = spec.contract(
                        true,
                        eval,
                        Some(&RankProbe1230 {
                            rows: &rows,
                            prefix,
                            upper,
                            target: &group,
                        }),
                    )?;
                    Ok(groups
                        .get(group.as_ref())
                        .map_or_else(ExactNatural::zero, |m| m.mass.clone()))
                },
            )?;
            let mut raw = vec![Value::Unit; eqs.len()];
            for (role, fields) in spec.fields.iter().enumerate() {
                for &(pos, col, _) in fields {
                    raw[pos] = rows[role][ordinals[role]][col].clone();
                }
            }
            result.push((ordinals, raw));
            rank.add_assign(&ExactNatural::one());
        }
    }
    result.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    output.reserve(bytes::<Row>(result.len())?)?;
    Ok(Some(RelationValue::Bag(
        result.into_iter().map(|(_, r)| r).collect(),
    )))
}

// Cold debt tables are private, independently recomputed owners. No hot
// coefficient or preimage root is consumed. Their reservation follows the
// map, including the backing inherited from a child contraction.
pub(super) struct Debt1221<'w> {
    map: PersistentOrdMap<CanonicalRowKey, ExactNatural>,
    owner: ColdBytes<'w>,
}
fn cold_atom1246(
    value: &Value,
    eq: SemanticId,
    eval: &RelEvalContext<'_>,
    owner: &mut ColdBytes<'_>,
) -> Result<CanonicalEqKey, RelQueryError> {
    owner.charge(1)?;
    let backing = if matches!(value, Value::Text(_))
        && eval
            .registry
            .resolve_primitive_equivalence(eval.semantic, eq)?
            .is_some_and(|resolved| {
                resolved.contract() == kernel_semantics::EquivalenceModule::TextExact
            }) {
        0
    } else {
        owner.work.borrow_mut().key_backing_bound1243(value)?
    };
    owner.reserve(backing)?;
    let mut frame = ColdBytes::new(owner.work);
    frame.reserve(
        kernel_semantics::canonical_normalization_scratch_bound1242(value)
            .ok_or_else(budget_error)?,
    )?;
    Ok(eval
        .registry
        .canonical_equivalence_key(eval.semantic, eq, value)?)
}
fn cold_key1246<'w>(
    row: &[Value],
    eqs: &[SemanticId],
    eval: &RelEvalContext<'w>,
) -> Result<(CanonicalRowKey, ColdBytes<'w>), RelQueryError> {
    if row.len() != eqs.len() {
        return Err(RelQueryError::EquivalenceArityMismatch);
    }
    let mut owner = ColdBytes::new(eval.work1244);
    owner.reserve(CanonicalRowKey::requested_layout_bytes(eqs.len()).ok_or_else(budget_error)?)?;
    let mut key = CanonicalRowKey::with_capacity(eqs.len());
    for (value, &eq) in row.iter().zip(eqs) {
        key.push(cold_atom1246(value, eq, eval, &mut owner)?);
    }
    Ok((key, owner))
}
impl<'w> Debt1221<'w> {
    fn new(work: &'w RefCell<OccurrenceWork1105>) -> Self {
        Self {
            map: Default::default(),
            owner: ColdBytes::new(work),
        }
    }
    fn iter(&self) -> impl Iterator<Item = (&CanonicalRowKey, &ExactNatural)> {
        self.map.iter()
    }
    fn get(&self, key: &CanonicalRowKey) -> Option<&ExactNatural> {
        self.map.get(key)
    }
    fn replace1246(
        &mut self,
        key: CanonicalRowKey,
        mass: &ExactNatural,
    ) -> Result<(), RelQueryError> {
        self.owner.charge(1)?;
        self.owner
            .reserve(bytes::<u64>(mass.bit_len().div_ceil(64))?)?;
        if let Some(old) = self.map.get_mut(&key) {
            *old = mass.clone();
        } else {
            insert_private(&mut self.map, key, mass.clone(), &mut self.owner)?;
        }
        Ok(())
    }
    fn add1246(&mut self, key: CanonicalRowKey, mass: &ExactNatural) -> Result<(), RelQueryError> {
        self.owner.charge(1)?;
        if let Some(old) = self.map.get_mut(&key) {
            let needed = plus(
                old.bit_len().div_ceil(64).max(mass.bit_len().div_ceil(64)),
                1,
            )?;
            if needed > old.limb_capacity() {
                self.owner.reserve(bytes::<u64>(needed)?)?;
                old.try_reserve_limbs1244(needed)
                    .map_err(|_| budget_error())?;
            }
            if !old.checked_add_assign_reserved1240(mass) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        } else {
            self.owner
                .reserve(bytes::<u64>(mass.bit_len().div_ceil(64))?)?;
            insert_private(&mut self.map, key, mass.clone(), &mut self.owner)?;
        }
        Ok(())
    }
    fn remove1246(&mut self, key: &CanonicalRowKey) -> Result<(), RelQueryError> {
        let bound = times(
            self.map
                .private_insert_layout_bound1240()
                .ok_or_else(budget_error)?,
            2,
        )?;
        self.owner.reserve(bound)?;
        let before = self.map.estimated_heap_bytes();
        let (next, old) = std::mem::take(&mut self.map).into_remove1085(key);
        let retained = next.estimated_heap_bytes().saturating_sub(before);
        if old.is_none() || retained > bound {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.map = next;
        self.owner.release(bound - retained);
        Ok(())
    }
    fn retain1246(
        &mut self,
        mut keep: impl FnMut(&CanonicalRowKey, &mut ExactNatural) -> bool,
    ) -> Result<(), RelQueryError> {
        let mut frame = ColdBytes::new(self.owner.work);
        frame.reserve(bytes::<CanonicalRowKey>(self.map.len())?)?;
        let mut keys = Vec::with_capacity(self.map.len());
        keys.extend(self.map.keys().cloned());
        for key in keys {
            self.owner.charge(1)?;
            if !keep(
                &key,
                self.map
                    .get_mut(&key)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
            ) {
                self.remove1246(&key)?;
            }
        }
        Ok(())
    }
    fn copy1246(&self) -> Result<Self, RelQueryError> {
        let mut result = Self::new(self.owner.work);
        for (key, mass) in self.iter() {
            result.replace1246(key.clone(), mass)?;
        }
        Ok(result)
    }
    pub(super) fn consume_row1246(
        &mut self,
        row: &[Value],
        eqs: &[SemanticId],
        eval: &RelEvalContext<'w>,
    ) -> Result<bool, RelQueryError> {
        let (key, mut frame) = cold_key1246(row, eqs, eval)?;
        frame.reserve(bytes::<u64>(1)?)?;
        Ok(self
            .map
            .get_mut(&key)
            .is_some_and(|mass| mass.checked_sub_assign(&ExactNatural::one())))
    }
}
fn collect_debt1221<'w>(
    input: &RelExpr,
    eqs: &[SemanticId],
    eval: &RelEvalContext<'w>,
) -> Result<Debt1221<'w>, RelQueryError> {
    let mut debt = Debt1221::new(eval.work1244);
    let mut frame = ColdBytes::new(eval.work1244);
    frame.reserve(bytes::<u64>(1)?)?;
    let one = ExactNatural::one();
    let mut visit = |row: &[Value]| -> Result<(), RelQueryError> {
        let (key, key_owner) = cold_key1246(row, eqs, eval)?;
        let new = !debt.map.contains_key(&key);
        debt.add1246(key, &one)?;
        if new {
            debt.owner.absorb(key_owner)?;
        }
        Ok(())
    };
    if let RelExpr::Scan(rel) = input {
        eval.source.visit_rows(*rel, &mut visit)?;
    } else {
        for row in input.evaluate_unchecked(eval)?.into_rows() {
            visit(&row)?;
        }
    }
    Ok(debt)
}
pub(super) fn evaluate_debt1220<'w>(
    input: &RelExpr,
    eqs: &[SemanticId],
    eval: &RelEvalContext<'w>,
) -> Result<Option<Debt1221<'w>>, RelQueryError> {
    if let Some(groups) = contract1220(
        input,
        &(0..eqs.len()).collect::<Vec<_>>(),
        eqs,
        None,
        true,
        eval,
    )? {
        let mut result = Debt1221::new(eval.work1244);
        for (key, msg) in groups.iter() {
            result.owner.reserve(
                CanonicalRowKey::requested_layout_bytes(key.len()).ok_or_else(budget_error)?,
            )?;
            result.replace1246(key.iter().map(|(_, v)| v.clone()).collect(), &msg.mass)?;
        }
        let ColdGroups { map, _owner } = groups;
        drop(map);
        result.owner.absorb(_owner)?;
        return Ok(Some(result));
    }
    match input {
        RelExpr::AntiJoin {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } if eqs.get(*left_column) == Some(equivalence) => {
            let Some(mut left_mass) = evaluate_debt1220(left, eqs, eval)? else {
                return Ok(None);
            };
            let support = anti_support1232(right, *right_column, *equivalence, eval)?;
            left_mass.retain1246(|key, _| !support.contains(&key[*left_column]))?;
            Ok(Some(left_mass))
        }
        RelExpr::Union { left, right } | RelExpr::Difference { left, right } => {
            let l = evaluate_debt1220(left, eqs, eval)?;
            let r = evaluate_debt1220(right, eqs, eval)?;
            if l.is_none() && r.is_none() {
                return Ok(None);
            }
            let mut l = match l {
                Some(v) => v,
                None => collect_debt1221(left, eqs, eval)?,
            };
            let r = match r {
                Some(v) => v,
                None => collect_debt1221(right, eqs, eval)?,
            };
            if matches!(input, RelExpr::Union { .. }) {
                for (key, mass) in r.iter() {
                    l.add1246(key.clone(), mass)?;
                }
                let Debt1221 { map, owner } = r;
                drop(map);
                l.owner.absorb(owner)?;
            } else {
                for (key, mass) in r.iter() {
                    l.owner.charge(1)?;
                    if let Some(value) = l.map.get_mut(key) {
                        if !value.checked_sub_assign(mass) || value.is_zero() {
                            l.remove1246(key)?;
                        }
                    }
                }
            }
            Ok(Some(l))
        }
        RelExpr::Project { input, columns } => {
            let ty = input.typecheck(eval.semantic, eval.registry)?;
            let RelationSemantics::Bag {
                column_equivalences,
            } = ty.semantics
            else {
                return Ok(None);
            };
            let Some(debt) = evaluate_debt1220(input, &column_equivalences, eval)? else {
                return Ok(None);
            };
            let mut result = Debt1221::new(eval.work1244);
            for (key, mass) in debt.iter() {
                result.owner.reserve(
                    CanonicalRowKey::requested_layout_bytes(columns.len())
                        .ok_or_else(budget_error)?,
                )?;
                let projected = project_rank_key1233(key, columns)?;
                result.add1246(projected, mass)?;
            }
            let Debt1221 { map, owner } = debt;
            drop(map);
            result.owner.absorb(owner)?;
            Ok(Some(result))
        }
        RelExpr::PromoteToBag(input) => {
            if matches!(
                input.typecheck(eval.semantic, eval.registry)?.semantics,
                RelationSemantics::Bag { .. }
            ) {
                evaluate_debt1220(input, eqs, eval)
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

pub(super) fn evaluate(
    input: &RelExpr,
    columns: &[usize],
    equivalences: &[SemanticId],
    measure: Option<usize>,
    result_equivalence: Option<SemanticId>,
    eval: &RelEvalContext<'_>,
) -> Result<Option<RelationValue>, RelQueryError> {
    let Some(bucket) = contract1220(
        input,
        columns,
        equivalences,
        measure,
        result_equivalence.is_some(),
        eval,
    )?
    else {
        return Ok(None);
    };
    let mut tmp = ColdBytes::new(eval.work1244);
    tmp.reserve(bytes::<&Message>(bucket.len())?)?;
    let mut groups = Vec::with_capacity_in(bucket.len(), NativeAllocation);
    groups.extend(bucket.values());
    groups.sort_unstable_by(|a, b| a.first.cmp(&b.first));
    let width = plus(columns.len(), usize::from(result_equivalence.is_some()))?;
    let count = if columns.is_empty() && result_equivalence.is_some() {
        groups.len().max(1)
    } else {
        groups.len()
    };
    tmp.reserve(plus(
        bytes::<Row>(count)?,
        bytes::<Value>(times(count, width)?)?,
    )?)?;
    let mut rows = Vec::with_capacity(count);
    for message in groups {
        let mut row = Vec::with_capacity(width);
        row.extend(message.raw.iter().map(|(_, v)| v.clone()));
        if result_equivalence.is_some() {
            row.push(if measure.is_some() {
                Value::F64Bits(message.sum.finish().to_bits())
            } else {
                let count = message
                    .mass
                    .to_u64()
                    .and_then(|n| i64::try_from(n).ok())
                    .ok_or(kernel_aggregate::AggregateError::CountOverflow)?;
                Value::I64(count)
            });
        }
        rows.push(row);
    }
    if columns.is_empty() && result_equivalence.is_some() && rows.is_empty() {
        rows.push(vec![if measure.is_some() {
            Value::F64Bits(ExactF64Sum::default().finish().to_bits())
        } else {
            Value::I64(0)
        }]);
    }
    tmp.reserve(bytes::<SemanticId>(width)?)?;
    let mut column_equivalences = Vec::with_capacity(width);
    column_equivalences.extend_from_slice(equivalences);
    if let Some(eq) = result_equivalence {
        column_equivalences.push(eq);
    }
    Ok(Some(RelationValue::Set {
        rows,
        column_equivalences,
    }))
}
