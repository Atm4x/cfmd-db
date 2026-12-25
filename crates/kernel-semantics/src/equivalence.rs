use std::collections::{BTreeMap, BTreeSet};

use kernel_model::{PayloadBox, PayloadText, PayloadVec, Value};
use kernel_schema::{
    ModuleDigest, ScalarType, SemanticContext, StructuralEquivalenceDef, TypeExpr,
};
use kernel_types::SemanticId;

use crate::canonical_key::{CanonicalBagAtom, CanonicalEqKey, CanonicalMapAtom};
use crate::error::SemanticError;
use crate::module_digest::typed_entity_digest;
use crate::registry::SemanticRegistry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EquivalenceDomain {
    Unit,
    Bool,
    I64,
    F64,
    Text,
    LiveEntityRef(SemanticId),
    HistoricalEntityId(SemanticId),
    Product(BTreeMap<SemanticId, Self>),
    Option(Box<Self>),
    Sum(BTreeMap<SemanticId, Self>),
    Set(Box<Self>),
    Bag(Box<Self>),
    Seq(Box<Self>),
    Map { key: Box<Self>, value: Box<Self> },
    Mu(Box<Self>),
    Var(usize),
}

#[must_use]
pub fn domain_for_type(ty: &TypeExpr) -> Option<EquivalenceDomain> {
    ty.validate().ok()?;
    domain_for_type_inner(ty, &mut Vec::new())
}

fn domain_for_type_inner(
    ty: &TypeExpr,
    binders: &mut Vec<kernel_schema::TypeVar>,
) -> Option<EquivalenceDomain> {
    match ty {
        TypeExpr::Scalar(ScalarType::Unit) => Some(EquivalenceDomain::Unit),
        TypeExpr::Scalar(ScalarType::Bool) => Some(EquivalenceDomain::Bool),
        TypeExpr::Scalar(ScalarType::I64) => Some(EquivalenceDomain::I64),
        TypeExpr::Scalar(ScalarType::F64) => Some(EquivalenceDomain::F64),
        TypeExpr::Scalar(ScalarType::Text) => Some(EquivalenceDomain::Text),
        TypeExpr::Scalar(ScalarType::LiveEntityRef(entity_type)) => {
            Some(EquivalenceDomain::LiveEntityRef(*entity_type))
        }
        TypeExpr::Scalar(ScalarType::HistoricalEntityId(entity_type)) => {
            Some(EquivalenceDomain::HistoricalEntityId(*entity_type))
        }
        TypeExpr::Product(fields) => fields
            .iter()
            .map(|(field, ty)| domain_for_type_inner(ty, binders).map(|domain| (*field, domain)))
            .collect::<Option<BTreeMap<_, _>>>()
            .map(EquivalenceDomain::Product),
        TypeExpr::Option(inner) => domain_for_type_inner(inner, binders)
            .map(Box::new)
            .map(EquivalenceDomain::Option),
        TypeExpr::Sum(variants) => variants
            .iter()
            .map(|(tag, ty)| domain_for_type_inner(ty, binders).map(|domain| (*tag, domain)))
            .collect::<Option<BTreeMap<_, _>>>()
            .map(EquivalenceDomain::Sum),
        TypeExpr::Set { element, .. } => domain_for_type_inner(element, binders)
            .map(Box::new)
            .map(EquivalenceDomain::Set),
        TypeExpr::Bag { element, .. } => domain_for_type_inner(element, binders)
            .map(Box::new)
            .map(EquivalenceDomain::Bag),
        TypeExpr::Seq(element) => domain_for_type_inner(element, binders)
            .map(Box::new)
            .map(EquivalenceDomain::Seq),
        TypeExpr::Map { key, value, .. } => Some(EquivalenceDomain::Map {
            key: Box::new(domain_for_type_inner(key, binders)?),
            value: Box::new(domain_for_type_inner(value, binders)?),
        }),
        TypeExpr::Mu { binder, body } => {
            binders.push(*binder);
            let body = domain_for_type_inner(body, binders)?;
            binders.pop();
            Some(EquivalenceDomain::Mu(Box::new(body)))
        }
        TypeExpr::Var(var) => binders
            .iter()
            .rev()
            .position(|binder| binder == var)
            .map(EquivalenceDomain::Var),
    }
}

/// Logical traversal of the canonical equality authority, independent of heap capacity.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CanonicalEquivalenceTraversal1150 {
    pub domain_visits: usize,
    pub binder_lookup_visits: usize,
    pub key_dispatches: usize,
    pub comparison_calls1261: usize,
    pub comparison_atoms1274: usize,
    pub comparison_bytes1274: usize,
    remaining_atoms1274: Option<usize>,
    remaining_bytes1274: Option<usize>,
    pub recursive: bool,
    remaining1261: Option<usize>,
}
pub(crate) enum CanonicalVisit1261 {
    Domain,
    Binder,
    Key,
    Compare,
}
impl CanonicalEquivalenceTraversal1150 {
    fn bounded1261(limit: usize) -> Self {
        Self {
            remaining1261: Some(limit),
            ..Self::default()
        }
    }
    pub(crate) fn bounded_typed1293(limit: usize, atoms: usize, bytes: usize) -> Self {
        Self {
            remaining_atoms1274: Some(atoms),
            remaining_bytes1274: Some(bytes),
            ..Self::bounded1261(limit)
        }
    }
    pub(crate) fn visit1261(&mut self, phase: CanonicalVisit1261) -> Result<(), SemanticError> {
        if let Some(remaining) = &mut self.remaining1261 {
            *remaining = remaining
                .checked_sub(1)
                .ok_or(SemanticError::CanonicalWorkBudgetExceeded1261)?;
        }
        let count = match phase {
            CanonicalVisit1261::Domain => &mut self.domain_visits,
            CanonicalVisit1261::Binder => &mut self.binder_lookup_visits,
            CanonicalVisit1261::Key => &mut self.key_dispatches,
            CanonicalVisit1261::Compare => &mut self.comparison_calls1261,
        };
        *count = count.saturating_add(1);
        Ok(())
    }
    pub fn validation_units1261(&self) -> usize {
        self.domain_visits.saturating_add(self.binder_lookup_visits)
    }
    pub(crate) fn compare1261<T: crate::canonical_key::MeasuredCanonicalOrd1274>(
        &mut self,
        left: &T,
        right: &T,
    ) -> Result<std::cmp::Ordering, SemanticError> {
        use crate::CanonicalCompareEvent1274::{Atom, TextReadBytes};
        self.visit1261(CanonicalVisit1261::Compare)?;
        left.try_cmp1274(right, &mut |event| {
            let (remaining, count, request) = match event {
                Atom => (
                    &mut self.remaining_atoms1274,
                    &mut self.comparison_atoms1274,
                    1,
                ),
                TextReadBytes(n) => (
                    &mut self.remaining_bytes1274,
                    &mut self.comparison_bytes1274,
                    n,
                ),
            };
            if let Some(left) = remaining {
                *left = left
                    .checked_sub(request)
                    .ok_or(SemanticError::CanonicalWorkBudgetExceeded1261)?;
            }
            *count = count
                .checked_add(request)
                .ok_or(SemanticError::CanonicalWorkBudgetExceeded1261)?;
            Ok(())
        })
    }
    pub fn key_units1261(&self) -> usize {
        self.key_dispatches
            .saturating_add(self.comparison_calls1261)
    }

    #[must_use]
    pub fn recursive_units(self) -> usize {
        if !self.recursive {
            return 0;
        }
        self.domain_visits
            .saturating_add(self.binder_lookup_visits)
            .saturating_add(self.key_dispatches)
    }
}

/// Certificate for one standalone lexical entrypoint, not every child of a
/// certified schema graph. Holds the exact immutable context and registry
/// validation epoch. No caller can manufacture a free-Var certificate.
#[derive(Debug, Clone)]
pub struct VerifiedEquivalenceEntry1261 {
    context: std::sync::Arc<SemanticContext>,
    epoch: crate::RegistryValidationEpoch,
    equivalence: SemanticId,
}
impl VerifiedEquivalenceEntry1261 {
    pub fn canonical_key(
        &self,
        registry: &SemanticRegistry,
        value: &Value,
        limit: usize,
    ) -> Result<(CanonicalEqKey, usize), SemanticError> {
        let (key, work) = self.canonical_key_typed1274(registry, value, limit)?;
        Ok((key, work.key_units1261()))
    }

    pub fn canonical_key_typed1274(
        &self,
        registry: &SemanticRegistry,
        value: &Value,
        limit: usize,
    ) -> Result<(CanonicalEqKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        self.canonical_key_typed_authority1304(
            registry,
            value,
            limit,
            &crate::canonical_key::CanonicalPayloadAuthority1304::ordinary(),
        )
    }
    pub fn canonical_key_typed_observed1304(
        &self,
        registry: &SemanticRegistry,
        value: &Value,
        limit: usize,
        observer: std::sync::Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>,
        mut admit: impl FnMut(usize, usize) -> Result<(), SemanticError>,
    ) -> Result<(CanonicalEqKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        let payload =
            crate::canonical_key::CanonicalPayloadAuthority1304::observed(observer, &mut admit);
        self.canonical_key_typed_authority1304(registry, value, limit, &payload)
    }
    fn canonical_key_typed_authority1304(
        &self,
        registry: &SemanticRegistry,
        value: &Value,
        limit: usize,
        payload: &crate::canonical_key::CanonicalPayloadAuthority1304<'_>,
    ) -> Result<(CanonicalEqKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        if !registry.shares_validation_epoch(&self.epoch) {
            return Err(SemanticError::ImplementationContractMismatch);
        }
        let shape = crate::semantic_value_work_estimate(value);
        let overflow = || SemanticError::CanonicalWorkBudgetExceeded1261;
        // A comparison inspects at most the nodes/text of one input value,
        // with an additional finite-entry and Bag/Map pair dispatcher. A
        // repeated comparator call is already included in the old limit.
        let (atoms, bytes) = (
            shape
                .value_nodes
                .checked_mul(3)
                .and_then(|n| n.checked_mul(limit))
                .ok_or_else(overflow)?,
            shape
                .payload_bytes
                .checked_mul(2)
                .and_then(|n| n.checked_mul(limit))
                .ok_or_else(overflow)?,
        );
        let mut work = CanonicalEquivalenceTraversal1150::bounded1261(limit);
        work.remaining_atoms1274 = Some(atoms);
        work.remaining_bytes1274 = Some(bytes);
        let key = registry.canonical_equivalence_key_owned1304::<true>(
            &self.context,
            self.equivalence,
            value,
            &mut work,
            payload,
        )?;
        Ok((key, work))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EquivalenceModule {
    UnitExact,
    BoolExact,
    I64Exact,
    F64Bitwise,
    TextExact,
    TextAsciiCaseInsensitive,
    LiveEntityIdExact(SemanticId),
    HistoricalEntityIdExact(SemanticId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedPrimitiveEquivalence {
    equivalence: SemanticId,
    module_digest: ModuleDigest,
    contract: EquivalenceModule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanonicalEquivalenceDependency {
    pub semantic_id: SemanticId,
    pub module_digest: ModuleDigest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalStructuralEquivalenceDependency {
    pub semantic_id: SemanticId,
    pub definition: StructuralEquivalenceDef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledEquivalence {
    equivalence: SemanticId,
    domain: EquivalenceDomain,
    root: usize,
    nodes: Vec<CompiledEquivalenceNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CompiledEquivalenceNode {
    equivalence: SemanticId,
    kind: CompiledEquivalenceKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CompiledEquivalenceKind {
    Primitive(ResolvedPrimitiveEquivalence),
    Mu { body: usize },
    Var { binder: usize },
    Product(Vec<(SemanticId, usize)>),
    Option { inner: usize },
    Sum(BTreeMap<SemanticId, usize>),
    Set { element: usize },
    Bag { element: usize },
    Seq { element: usize },
    Map { key: usize, value: usize },
}

#[derive(Debug, Clone, Copy)]
pub enum CompiledEquivalenceNodeRef<'a> {
    Primitive(ResolvedPrimitiveEquivalence),
    Mu { body: usize },
    Var { binder: usize },
    Product(&'a [(SemanticId, usize)]),
    Option { inner: usize },
    Sum(&'a BTreeMap<SemanticId, usize>),
    Set { element: usize },
    Bag { element: usize },
    Seq { element: usize },
    Map { key: usize, value: usize },
}

struct EquivalenceCompileState<'a> {
    context: &'a SemanticContext,
    nodes: &'a mut Vec<CompiledEquivalenceNode>,
    stack: &'a mut BTreeSet<SemanticId>,
    binders: &'a mut Vec<(SemanticId, usize, usize)>,
}

fn compare_text_equivalence1288<E>(
    contract: EquivalenceModule,
    left: &str,
    right: &str,
    mut admit: impl FnMut(usize) -> Result<(), E>,
) -> Result<Option<bool>, E> {
    if !matches!(
        contract,
        EquivalenceModule::TextExact | EquivalenceModule::TextAsciiCaseInsensitive
    ) {
        return Ok(None);
    }
    if left.len() != right.len() {
        return Ok(Some(false));
    }
    if std::ptr::eq(left, right) {
        return Ok(Some(true));
    }
    admit(left.len().saturating_mul(2))?;
    Ok(Some(if contract == EquivalenceModule::TextExact {
        left == right
    } else {
        left.eq_ignore_ascii_case(right)
    }))
}

pub enum CanonicalBorrowMatchEvent1399<'a> {
    Atom,
    TextReadBytes(usize),
    EnterFinite(&'a Value),
    ExitFinite,
}

impl CompiledEquivalence {
    fn from_compiled_nodes(
        equivalence: SemanticId,
        domain: EquivalenceDomain,
        root: usize,
        nodes: Vec<CompiledEquivalenceNode>,
    ) -> Self {
        Self {
            equivalence,
            domain,
            root,
            nodes,
        }
    }

    #[must_use]
    pub const fn equivalence(&self) -> SemanticId {
        self.equivalence
    }

    #[must_use]
    pub const fn domain(&self) -> &EquivalenceDomain {
        &self.domain
    }

    #[must_use]
    pub const fn root_node(&self) -> usize {
        self.root
    }

    #[must_use]
    pub fn node(&self, index: usize) -> Option<(SemanticId, CompiledEquivalenceNodeRef<'_>)> {
        let node = self.nodes.get(index)?;
        let kind = match &node.kind {
            CompiledEquivalenceKind::Primitive(resolved) => {
                CompiledEquivalenceNodeRef::Primitive(*resolved)
            }
            CompiledEquivalenceKind::Mu { body } => CompiledEquivalenceNodeRef::Mu { body: *body },
            CompiledEquivalenceKind::Var { binder } => {
                CompiledEquivalenceNodeRef::Var { binder: *binder }
            }
            CompiledEquivalenceKind::Product(fields) => CompiledEquivalenceNodeRef::Product(fields),
            CompiledEquivalenceKind::Option { inner } => {
                CompiledEquivalenceNodeRef::Option { inner: *inner }
            }
            CompiledEquivalenceKind::Sum(variants) => CompiledEquivalenceNodeRef::Sum(variants),
            CompiledEquivalenceKind::Set { element } => {
                CompiledEquivalenceNodeRef::Set { element: *element }
            }
            CompiledEquivalenceKind::Bag { element } => {
                CompiledEquivalenceNodeRef::Bag { element: *element }
            }
            CompiledEquivalenceKind::Seq { element } => {
                CompiledEquivalenceNodeRef::Seq { element: *element }
            }
            CompiledEquivalenceKind::Map { key, value } => CompiledEquivalenceNodeRef::Map {
                key: *key,
                value: *value,
            },
        };
        Some((node.equivalence, kind))
    }

    pub fn canonical_key(&self, value: &Value) -> Result<CanonicalEqKey, SemanticError> {
        self.canonical_key_at::<false>(self.root, value, &mut |_| Ok(()))
    }

    pub fn equivalent(&self, left: &Value, right: &Value) -> Result<bool, SemanticError> {
        Ok(self.canonical_key(left)? == self.canonical_key(right)?)
    }

    /// Compares a value to an existing canonical key without materializing
    /// ordered structural keys. Unordered collections still require their
    /// canonical finite measure. A mismatch may short-circuit traversal.
    pub fn matches_canonical_key(
        &self,
        value: &Value,
        key: &CanonicalEqKey,
    ) -> Result<bool, SemanticError> {
        self.matches_key_at::<false>(self.root, value, key, &mut |_| Ok(()))
    }

    pub fn matches_canonical_key_observed1399(
        &self,
        value: &Value,
        key: &CanonicalEqKey,
        mut meter: impl FnMut(CanonicalBorrowMatchEvent1399<'_>) -> Result<(), SemanticError>,
    ) -> Result<bool, SemanticError> {
        self.matches_key_at::<true>(self.root, value, key, &mut meter)
    }

    fn matches_key_at<const METERED: bool>(
        &self,
        index: usize,
        value: &Value,
        key: &CanonicalEqKey,
        meter: &mut impl FnMut(CanonicalBorrowMatchEvent1399<'_>) -> Result<(), SemanticError>,
    ) -> Result<bool, SemanticError> {
        use CanonicalBorrowMatchEvent1399::{Atom, EnterFinite, ExitFinite, TextReadBytes};
        meter(Atom)?;
        let node = &self.nodes[index];
        use CompiledEquivalenceKind as Kind;
        match (&node.kind, value) {
            (Kind::Primitive(resolved), Value::Text(value))
                if resolved.contract() == EquivalenceModule::TextAsciiCaseInsensitive =>
            {
                let CanonicalEqKey::TextAsciiCaseInsensitive(expected) = key else {
                    return Ok(false);
                };
                if value.len() != expected.len() {
                    return Ok(false);
                }
                let bytes = value
                    .len()
                    .checked_mul(2)
                    .ok_or(SemanticError::CanonicalWorkBudgetExceeded1261)?;
                meter(TextReadBytes(bytes))?;
                Ok(value
                    .bytes()
                    .map(|byte| byte.to_ascii_lowercase())
                    .eq(expected.bytes()))
            }
            (Kind::Primitive(resolved), _) => {
                let actual = resolved.canonical_key(value)?;
                Ok(actual
                    .try_compare_typed1274(key, &mut |event| match event {
                        crate::CanonicalCompareEvent1274::Atom => meter(Atom),
                        crate::CanonicalCompareEvent1274::TextReadBytes(n) => {
                            meter(TextReadBytes(n))
                        }
                    })?
                    .is_eq())
            }
            (Kind::Mu { body }, _) => self.matches_key_at::<METERED>(*body, value, key, meter),
            (Kind::Var { binder }, _) => self.matches_key_at::<METERED>(*binder, value, key, meter),
            (Kind::Product(fields), Value::Product(values)) => {
                if fields.len() != values.len() {
                    return Err(SemanticError::TypeMismatch(node.equivalence));
                }
                let CanonicalEqKey::Product(expected) = key else {
                    return Ok(false);
                };
                if expected.len() != fields.len() {
                    return Ok(false);
                }
                for ((field, child), (expected_field, expected_key)) in
                    fields.iter().zip(expected.iter())
                {
                    let value = values
                        .get(field)
                        .ok_or(SemanticError::TypeMismatch(node.equivalence))?;
                    if field != expected_field
                        || !self.matches_key_at::<METERED>(*child, value, expected_key, meter)?
                    {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Kind::Option { inner }, Value::Option(value)) => match (value.as_deref(), key) {
                (None, CanonicalEqKey::OptionNone) => Ok(true),
                (Some(value), CanonicalEqKey::OptionSome(expected)) => {
                    self.matches_key_at::<METERED>(*inner, value, expected, meter)
                }
                _ => Ok(false),
            },
            (Kind::Sum(variants), Value::Variant { tag, value }) => {
                let child = variants
                    .get(tag)
                    .ok_or(SemanticError::TypeMismatch(node.equivalence))?;
                match key {
                    CanonicalEqKey::Variant {
                        tag: expected_tag,
                        value: expected,
                    } if tag == expected_tag => {
                        self.matches_key_at::<METERED>(*child, value, expected, meter)
                    }
                    _ => Ok(false),
                }
            }
            (Kind::Seq { element }, Value::Seq(values)) => {
                let CanonicalEqKey::Seq(expected) = key else {
                    return Ok(false);
                };
                if values.len() != expected.len() {
                    return Ok(false);
                }
                for (value, expected) in values.iter().zip(expected.iter()) {
                    if !self.matches_key_at::<METERED>(*element, value, expected, meter)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Kind::Set { .. }, Value::Set { .. })
            | (Kind::Bag { .. }, Value::Bag { .. })
            | (Kind::Map { .. }, Value::Map { .. }) => {
                meter(EnterFinite(value))?;
                let result = (|| {
                    let actual = self.canonical_key_at::<METERED>(index, value, meter)?;
                    Ok(actual
                        .try_compare_typed1274(key, &mut |event| match event {
                            crate::CanonicalCompareEvent1274::Atom => meter(Atom),
                            crate::CanonicalCompareEvent1274::TextReadBytes(n) => {
                                meter(TextReadBytes(n))
                            }
                        })?
                        .is_eq())
                })();
                meter(ExitFinite)?;
                result
            }
            _ => Err(SemanticError::TypeMismatch(node.equivalence)),
        }
    }

    fn canonical_key_at<const METERED: bool>(
        &self,
        node_index: usize,
        value: &Value,
        meter: &mut impl FnMut(CanonicalBorrowMatchEvent1399<'_>) -> Result<(), SemanticError>,
    ) -> Result<CanonicalEqKey, SemanticError> {
        use CanonicalBorrowMatchEvent1399::{Atom, TextReadBytes};
        if METERED {
            meter(Atom)?;
        }
        let node = &self.nodes[node_index];
        match (&node.kind, value) {
            (CompiledEquivalenceKind::Primitive(resolved), Value::Text(text))
                if METERED
                    && resolved.contract() == EquivalenceModule::TextAsciiCaseInsensitive =>
            {
                text.ascii_lowercase_admitted1302(None, |reads, _reserved_before_enter| {
                    meter(TextReadBytes(reads))
                })
                .map(CanonicalEqKey::TextAsciiCaseInsensitive)
                .map_err(|error| match error {
                    cfmd_allocator::ObservedPayloadBuildError1301::Element(err) => err,
                    _ => SemanticError::CanonicalWorkBudgetExceeded1261,
                })
            }
            (CompiledEquivalenceKind::Primitive(resolved), _) => resolved.canonical_key(value),
            (CompiledEquivalenceKind::Mu { body }, _) => {
                self.canonical_key_at::<METERED>(*body, value, meter)
            }
            (CompiledEquivalenceKind::Var { binder }, _) => {
                self.canonical_key_at::<METERED>(*binder, value, meter)
            }
            (CompiledEquivalenceKind::Product(fields), Value::Product(values)) => {
                if fields.len() != values.len() {
                    return Err(SemanticError::TypeMismatch(node.equivalence));
                }
                PayloadVec::try_from_iter(fields.iter().map(|(field, child)| {
                    let value = values
                        .get(field)
                        .ok_or(SemanticError::TypeMismatch(node.equivalence))?;
                    Ok((
                        *field,
                        self.canonical_key_at::<METERED>(*child, value, meter)?,
                    ))
                }))
                .map(CanonicalEqKey::Product)
            }
            (CompiledEquivalenceKind::Option { inner }, Value::Option(value)) => value
                .as_deref()
                .map_or(Ok(CanonicalEqKey::OptionNone), |value| {
                    self.canonical_key_at::<METERED>(*inner, value, meter)
                        .map(PayloadBox::new)
                        .map(CanonicalEqKey::OptionSome)
                }),
            (CompiledEquivalenceKind::Sum(variants), Value::Variant { tag, value }) => {
                let child = variants
                    .get(tag)
                    .ok_or(SemanticError::TypeMismatch(node.equivalence))?;
                Ok(CanonicalEqKey::Variant {
                    tag: *tag,
                    value: PayloadBox::new(self.canonical_key_at::<METERED>(*child, value, meter)?),
                })
            }
            (CompiledEquivalenceKind::Seq { element }, Value::Seq(values)) => {
                PayloadVec::try_from_iter(
                    values
                        .iter()
                        .map(|value| self.canonical_key_at::<METERED>(*element, value, meter)),
                )
                .map(CanonicalEqKey::Seq)
            }
            (CompiledEquivalenceKind::Set { element }, Value::Set { elements, .. }) => {
                if METERED {
                    use crate::canonical_key::MeasuredCanonicalOrd1274;
                    return crate::canonical_key::checked_finite_measure1261(
                        elements.iter(),
                        meter,
                        |meter, value| self.canonical_key_at::<true>(*element, value, meter),
                        |meter, a, b| {
                            a.try_cmp1274(b, &mut |event| match event {
                                crate::CanonicalCompareEvent1274::Atom => meter(Atom),
                                crate::CanonicalCompareEvent1274::TextReadBytes(n) => {
                                    meter(TextReadBytes(n))
                                }
                            })
                        },
                    )
                    .map(CanonicalEqKey::Set);
                }
                let atoms = elements
                    .iter()
                    .map(|value| self.canonical_key_at::<METERED>(*element, value, meter));
                crate::canonical_key::try_finite_measure_from_atoms(atoms).map(CanonicalEqKey::Set)
            }
            (CompiledEquivalenceKind::Bag { element }, Value::Bag { entries, .. }) => {
                if METERED {
                    use crate::canonical_key::MeasuredCanonicalOrd1274;
                    return crate::canonical_key::checked_finite_measure1261(
                        entries.iter(),
                        meter,
                        |meter, (value, count)| {
                            Ok(CanonicalBagAtom {
                                value: self.canonical_key_at::<true>(*element, value, meter)?,
                                stored_count: *count,
                            })
                        },
                        |meter, a, b| {
                            a.try_cmp1274(b, &mut |event| match event {
                                crate::CanonicalCompareEvent1274::Atom => meter(Atom),
                                crate::CanonicalCompareEvent1274::TextReadBytes(n) => {
                                    meter(TextReadBytes(n))
                                }
                            })
                        },
                    )
                    .map(CanonicalEqKey::Bag);
                }
                let atoms = entries.iter().map(|(value, count)| {
                    Ok(CanonicalBagAtom {
                        value: self.canonical_key_at::<METERED>(*element, value, meter)?,
                        stored_count: *count,
                    })
                });
                crate::canonical_key::try_finite_measure_from_atoms(atoms).map(CanonicalEqKey::Bag)
            }
            (CompiledEquivalenceKind::Map { key, value }, Value::Map { entries, .. }) => {
                if METERED {
                    use crate::canonical_key::MeasuredCanonicalOrd1274;
                    return crate::canonical_key::checked_finite_measure1261(
                        entries.iter(),
                        meter,
                        |meter, (entry_key, entry_value)| {
                            Ok(CanonicalMapAtom {
                                key: self.canonical_key_at::<true>(*key, entry_key, meter)?,
                                value: self.canonical_key_at::<true>(*value, entry_value, meter)?,
                            })
                        },
                        |meter, a, b| {
                            a.try_cmp1274(b, &mut |event| match event {
                                crate::CanonicalCompareEvent1274::Atom => meter(Atom),
                                crate::CanonicalCompareEvent1274::TextReadBytes(n) => {
                                    meter(TextReadBytes(n))
                                }
                            })
                        },
                    )
                    .map(CanonicalEqKey::Map);
                }
                let atoms = entries.iter().map(|(entry_key, entry_value)| {
                    Ok(CanonicalMapAtom {
                        key: self.canonical_key_at::<METERED>(*key, entry_key, meter)?,
                        value: self.canonical_key_at::<METERED>(*value, entry_value, meter)?,
                    })
                });
                crate::canonical_key::try_finite_measure_from_atoms(atoms).map(CanonicalEqKey::Map)
            }
            _ => Err(SemanticError::TypeMismatch(node.equivalence)),
        }
    }
}

impl ResolvedPrimitiveEquivalence {
    pub(super) const fn new(
        equivalence: SemanticId,
        module_digest: ModuleDigest,
        contract: EquivalenceModule,
    ) -> Self {
        Self {
            equivalence,
            module_digest,
            contract,
        }
    }

    #[must_use]
    pub const fn equivalence(&self) -> SemanticId {
        self.equivalence
    }

    #[must_use]
    pub const fn module_digest(&self) -> ModuleDigest {
        self.module_digest
    }

    #[must_use]
    pub const fn contract(&self) -> EquivalenceModule {
        self.contract
    }

    /// Whether the canonical quotient key has a deterministic semantic section
    /// back into the value domain for this primitive equivalence.
    ///
    /// This is stronger than merely having a canonical key. In particular,
    /// case-insensitive text deliberately has no section here: lower-casing a
    /// key would manufacture a host representative that need not have occurred
    /// in the source relation.
    #[must_use]
    pub const fn has_canonical_section(&self) -> bool {
        !matches!(self.contract, EquivalenceModule::TextAsciiCaseInsensitive)
    }

    /// Materializes the deterministic section of one canonical quotient key.
    /// Returns `None` when this equivalence intentionally has no such section or
    /// when the key belongs to a different equivalence domain.
    #[must_use]
    pub fn canonical_section(&self, key: &CanonicalEqKey) -> Option<Value> {
        match (self.contract, key) {
            (EquivalenceModule::UnitExact, CanonicalEqKey::Unit) => Some(Value::Unit),
            (EquivalenceModule::BoolExact, CanonicalEqKey::Bool(value)) => {
                Some(Value::Bool(*value))
            }
            (EquivalenceModule::I64Exact, CanonicalEqKey::I64(value)) => Some(Value::I64(*value)),
            (EquivalenceModule::F64Bitwise, CanonicalEqKey::F64Bits(value)) => {
                Some(Value::F64Bits(*value))
            }
            (EquivalenceModule::TextExact, CanonicalEqKey::TextExact(value)) => {
                Some(Value::Text(value.clone()))
            }
            (
                EquivalenceModule::LiveEntityIdExact(entity_type),
                CanonicalEqKey::LiveEntityId {
                    entity_type: actual,
                    id,
                },
            ) if actual == &entity_type => Some(Value::LiveEntityRef {
                entity_type,
                id: *id,
            }),
            (
                EquivalenceModule::HistoricalEntityIdExact(entity_type),
                CanonicalEqKey::HistoricalEntityId {
                    entity_type: actual,
                    id,
                },
            ) if actual == &entity_type => Some(Value::HistoricalEntityId {
                entity_type,
                id: *id,
            }),
            _ => None,
        }
    }

    pub fn compare_borrowed_text1288<E>(
        &self,
        left: &str,
        right: &str,
        admit: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Option<bool>, E> {
        compare_text_equivalence1288(self.contract, left, right, admit)
    }

    pub fn equivalent(&self, left: &Value, right: &Value) -> Result<bool, SemanticError> {
        self.contract.equivalent(left, right, self.equivalence)
    }

    pub fn canonical_key(&self, value: &Value) -> Result<CanonicalEqKey, SemanticError> {
        let key = match (self.contract, value) {
            (EquivalenceModule::UnitExact, Value::Unit) => CanonicalEqKey::Unit,
            (EquivalenceModule::BoolExact, Value::Bool(value)) => CanonicalEqKey::Bool(*value),
            (EquivalenceModule::I64Exact, Value::I64(value)) => CanonicalEqKey::I64(*value),
            (EquivalenceModule::F64Bitwise, Value::F64Bits(value)) => {
                CanonicalEqKey::F64Bits(*value)
            }
            (EquivalenceModule::TextExact, Value::Text(value)) => {
                CanonicalEqKey::TextExact(value.clone())
            }
            (EquivalenceModule::TextAsciiCaseInsensitive, Value::Text(value)) => {
                CanonicalEqKey::TextAsciiCaseInsensitive(value.ascii_lowercase())
            }
            (
                EquivalenceModule::LiveEntityIdExact(entity_type),
                Value::LiveEntityRef {
                    entity_type: actual,
                    id,
                },
            ) if actual == &entity_type => CanonicalEqKey::LiveEntityId {
                entity_type,
                id: *id,
            },
            (
                EquivalenceModule::HistoricalEntityIdExact(entity_type),
                Value::HistoricalEntityId {
                    entity_type: actual,
                    id,
                },
            ) if actual == &entity_type => CanonicalEqKey::HistoricalEntityId {
                entity_type,
                id: *id,
            },
            _ => return Err(SemanticError::TypeMismatch(self.equivalence)),
        };
        Ok(key)
    }

    pub fn bind_right(&self, right: &Value) -> Result<BoundPrimitivePredicate, SemanticError> {
        let predicate = match (self.contract, right) {
            (EquivalenceModule::UnitExact, Value::Unit) => BoundPrimitivePredicate::Unit,
            (EquivalenceModule::BoolExact, Value::Bool(value)) => {
                BoundPrimitivePredicate::Bool(*value)
            }
            (EquivalenceModule::I64Exact, Value::I64(value)) => {
                BoundPrimitivePredicate::I64(*value)
            }
            (EquivalenceModule::F64Bitwise, Value::F64Bits(value)) => {
                BoundPrimitivePredicate::F64Bits(*value)
            }
            (EquivalenceModule::TextExact, Value::Text(value)) => {
                BoundPrimitivePredicate::TextExact(value.clone())
            }
            (EquivalenceModule::TextAsciiCaseInsensitive, Value::Text(value)) => {
                BoundPrimitivePredicate::TextAsciiCaseInsensitive(value.clone())
            }
            (
                EquivalenceModule::LiveEntityIdExact(entity_type),
                Value::LiveEntityRef {
                    entity_type: actual,
                    id,
                },
            ) if actual == &entity_type => BoundPrimitivePredicate::LiveEntityId {
                entity_type,
                id: *id,
            },
            (
                EquivalenceModule::HistoricalEntityIdExact(entity_type),
                Value::HistoricalEntityId {
                    entity_type: actual,
                    id,
                },
            ) if actual == &entity_type => BoundPrimitivePredicate::HistoricalEntityId {
                entity_type,
                id: *id,
            },
            _ => return Err(SemanticError::TypeMismatch(self.equivalence)),
        };
        Ok(predicate)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoundPrimitivePredicate {
    Unit,
    Bool(bool),
    I64(i64),
    F64Bits(u64),
    TextExact(PayloadText),
    TextAsciiCaseInsensitive(PayloadText),
    LiveEntityId {
        entity_type: SemanticId,
        id: kernel_types::EntityId,
    },
    HistoricalEntityId {
        entity_type: SemanticId,
        id: kernel_types::EntityId,
    },
}

impl BoundPrimitivePredicate {
    #[must_use]
    pub fn matches(&self, candidate: &Value) -> bool {
        match (self, candidate) {
            (Self::Unit, Value::Unit) => true,
            (Self::Bool(expected), Value::Bool(candidate)) => expected == candidate,
            (Self::I64(expected), Value::I64(candidate)) => expected == candidate,
            (Self::F64Bits(expected), Value::F64Bits(candidate)) => expected == candidate,
            (Self::TextExact(expected), Value::Text(candidate)) => expected == candidate,
            (Self::TextAsciiCaseInsensitive(expected), Value::Text(candidate)) => {
                expected.eq_ignore_ascii_case(candidate)
            }
            (
                Self::LiveEntityId {
                    entity_type: expected_type,
                    id: expected,
                },
                Value::LiveEntityRef {
                    entity_type: candidate_type,
                    id: candidate,
                },
            )
            | (
                Self::HistoricalEntityId {
                    entity_type: expected_type,
                    id: expected,
                },
                Value::HistoricalEntityId {
                    entity_type: candidate_type,
                    id: candidate,
                },
            ) => expected_type == candidate_type && expected == candidate,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct EquivalenceImplementation {
    pub(super) contract: EquivalenceModule,
    pub(super) implementation_revision: u64,
}

impl EquivalenceModule {
    #[must_use]
    pub(super) fn implementation_digest(self, implementation_revision: u64) -> ModuleDigest {
        EquivalenceImplementation {
            contract: self,
            implementation_revision,
        }
        .digest()
    }

    #[must_use]
    pub const fn domain(self) -> EquivalenceDomain {
        match self {
            Self::UnitExact => EquivalenceDomain::Unit,
            Self::BoolExact => EquivalenceDomain::Bool,
            Self::I64Exact => EquivalenceDomain::I64,
            Self::F64Bitwise => EquivalenceDomain::F64,
            Self::TextExact | Self::TextAsciiCaseInsensitive => EquivalenceDomain::Text,
            Self::LiveEntityIdExact(entity_type) => EquivalenceDomain::LiveEntityRef(entity_type),
            Self::HistoricalEntityIdExact(entity_type) => {
                EquivalenceDomain::HistoricalEntityId(entity_type)
            }
        }
    }

    #[must_use]
    pub fn digest(self) -> ModuleDigest {
        match self {
            Self::I64Exact => ModuleDigest([1; 32]),
            Self::TextExact => ModuleDigest([2; 32]),
            Self::TextAsciiCaseInsensitive => ModuleDigest([3; 32]),
            Self::LiveEntityIdExact(entity_type) => typed_entity_digest(4, entity_type),
            Self::HistoricalEntityIdExact(entity_type) => typed_entity_digest(8, entity_type),
            Self::UnitExact => ModuleDigest([5; 32]),
            Self::BoolExact => ModuleDigest([6; 32]),
            Self::F64Bitwise => ModuleDigest([7; 32]),
        }
    }

    pub(super) fn equivalent(
        self,
        left: &Value,
        right: &Value,
        equivalence: SemanticId,
    ) -> Result<bool, SemanticError> {
        match (self, left, right) {
            (Self::UnitExact, Value::Unit, Value::Unit) => Ok(true),
            (Self::BoolExact, Value::Bool(left), Value::Bool(right)) => Ok(left == right),
            (Self::I64Exact, Value::I64(left), Value::I64(right)) => Ok(left == right),
            (Self::F64Bitwise, Value::F64Bits(left), Value::F64Bits(right)) => Ok(left == right),
            (
                Self::TextExact | Self::TextAsciiCaseInsensitive,
                Value::Text(left),
                Value::Text(right),
            ) => Ok(compare_text_equivalence1288(self, left, right, |_| {
                Ok::<(), std::convert::Infallible>(())
            })
            .unwrap()
            .unwrap()),
            (
                Self::LiveEntityIdExact(expected),
                Value::LiveEntityRef {
                    entity_type: left_type,
                    id: left,
                },
                Value::LiveEntityRef {
                    entity_type: right_type,
                    id: right,
                },
            ) if left_type == &expected && right_type == &expected => Ok(left == right),
            (
                Self::HistoricalEntityIdExact(expected),
                Value::HistoricalEntityId {
                    entity_type: left_type,
                    id: left,
                },
                Value::HistoricalEntityId {
                    entity_type: right_type,
                    id: right,
                },
            ) if left_type == &expected && right_type == &expected => Ok(left == right),
            _ => Err(SemanticError::TypeMismatch(equivalence)),
        }
    }
}

impl EquivalenceImplementation {
    #[must_use]
    pub(super) fn digest(self) -> ModuleDigest {
        let mut digest = self.contract.digest().0;
        let revision = self.implementation_revision.to_le_bytes();
        for (index, byte) in revision.into_iter().enumerate() {
            digest[24 + index] ^= byte;
        }
        ModuleDigest(digest)
    }
}

fn canonical_dependency_children(definition: &StructuralEquivalenceDef) -> Vec<SemanticId> {
    match definition {
        StructuralEquivalenceDef::Var { binder } => vec![*binder],
        _ => structural_equivalence_children(definition),
    }
}

fn structural_equivalence_children(definition: &StructuralEquivalenceDef) -> Vec<SemanticId> {
    match definition {
        StructuralEquivalenceDef::Mu { body } => vec![*body],
        StructuralEquivalenceDef::Var { .. } => Vec::new(),
        StructuralEquivalenceDef::Product { fields } => fields.values().copied().collect(),
        StructuralEquivalenceDef::Option { inner } => vec![*inner],
        StructuralEquivalenceDef::Sum { variants } => variants.values().copied().collect(),
        StructuralEquivalenceDef::Set { element }
        | StructuralEquivalenceDef::Bag { element }
        | StructuralEquivalenceDef::Seq { element } => vec![*element],
        StructuralEquivalenceDef::Map { key, value } => vec![*key, *value],
    }
}

impl SemanticRegistry {
    pub(super) fn validate_structural_equivalence_graph(
        &self,
        context: &SemanticContext,
    ) -> Result<(), SemanticError> {
        let definitions: BTreeMap<_, _> = context.schema.structural_equivalences().collect();
        let mut referenced = BTreeSet::new();
        for definition in definitions.values() {
            referenced.extend(structural_equivalence_children(definition));
        }
        let roots: Vec<_> = definitions
            .keys()
            .copied()
            .filter(|id| !referenced.contains(id))
            .collect();
        let mut reachable = BTreeSet::new();
        let mut pending = roots.clone();
        while let Some(id) = pending.pop() {
            if !reachable.insert(id) {
                continue;
            }
            if let Some(definition) = definitions.get(&id) {
                pending.extend(canonical_dependency_children(definition));
            }
        }
        if let Some(unrooted) = definitions.keys().find(|id| !reachable.contains(id)) {
            return Err(SemanticError::CyclicStructuralEquivalence(*unrooted));
        }
        for root in roots {
            self.equivalence_domain(context, root)?;
        }
        Ok(())
    }

    pub fn resolve_primitive_equivalence(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
    ) -> Result<Option<ResolvedPrimitiveEquivalence>, SemanticError> {
        if context.schema.structural_equivalence(equivalence).is_some() {
            return Ok(None);
        }
        let digest = context
            .environment
            .module(equivalence)
            .ok_or(SemanticError::WrongModuleKind(equivalence))?;
        let implementation = match self.equivalence_implementation(digest) {
            Some(implementation) => implementation,
            None if self.module_available(digest) => {
                return Err(SemanticError::WrongModuleKind(equivalence));
            }
            None => return Err(SemanticError::ModuleUnavailable(digest)),
        };
        Ok(Some(ResolvedPrimitiveEquivalence::new(
            equivalence,
            digest,
            implementation.contract,
        )))
    }

    pub fn compile_equivalence(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
    ) -> Result<CompiledEquivalence, SemanticError> {
        let domain = self.equivalence_domain(context, equivalence)?;
        let mut nodes = Vec::new();
        let mut stack = BTreeSet::new();
        let mut binders = Vec::new();
        let root = self.compile_equivalence_node(
            equivalence,
            &mut EquivalenceCompileState {
                context,
                nodes: &mut nodes,
                stack: &mut stack,
                binders: &mut binders,
            },
            0,
        )?;
        Ok(CompiledEquivalence::from_compiled_nodes(
            equivalence,
            domain,
            root,
            nodes,
        ))
    }

    fn compile_equivalence_node(
        &self,
        equivalence: SemanticId,
        state: &mut EquivalenceCompileState<'_>,
        constructor_depth: usize,
    ) -> Result<usize, SemanticError> {
        let Some(definition) = state.context.schema.structural_equivalence(equivalence) else {
            return self.compile_primitive_equivalence_node(equivalence, state);
        };
        if let StructuralEquivalenceDef::Var { binder } = definition {
            return Self::compile_variable_equivalence_node(
                equivalence,
                *binder,
                state,
                constructor_depth,
            );
        }
        if !state.stack.insert(equivalence) {
            return Err(SemanticError::CyclicStructuralEquivalence(equivalence));
        }
        let index = state.nodes.len();
        state.nodes.push(CompiledEquivalenceNode {
            equivalence,
            kind: CompiledEquivalenceKind::Mu { body: usize::MAX },
        });
        let kind = self.compile_structural_equivalence_kind(
            equivalence,
            definition,
            index,
            state,
            constructor_depth,
        )?;
        state.nodes[index].kind = kind;
        state.stack.remove(&equivalence);
        Ok(index)
    }

    fn compile_primitive_equivalence_node(
        &self,
        equivalence: SemanticId,
        state: &mut EquivalenceCompileState<'_>,
    ) -> Result<usize, SemanticError> {
        let resolved = self
            .resolve_primitive_equivalence(state.context, equivalence)?
            .ok_or(SemanticError::WrongModuleKind(equivalence))?;
        let index = state.nodes.len();
        state.nodes.push(CompiledEquivalenceNode {
            equivalence,
            kind: CompiledEquivalenceKind::Primitive(resolved),
        });
        Ok(index)
    }

    fn compile_variable_equivalence_node(
        equivalence: SemanticId,
        binder: SemanticId,
        state: &mut EquivalenceCompileState<'_>,
        constructor_depth: usize,
    ) -> Result<usize, SemanticError> {
        let Some((_, binder_node, binder_depth)) = state
            .binders
            .iter()
            .rev()
            .find(|(candidate, _, _)| candidate == &binder)
        else {
            return Err(SemanticError::FreeStructuralRecursion(binder));
        };
        if constructor_depth <= *binder_depth {
            return Err(SemanticError::UnguardedStructuralRecursion(binder));
        }
        let index = state.nodes.len();
        state.nodes.push(CompiledEquivalenceNode {
            equivalence,
            kind: CompiledEquivalenceKind::Var {
                binder: *binder_node,
            },
        });
        Ok(index)
    }

    fn compile_structural_equivalence_kind(
        &self,
        equivalence: SemanticId,
        definition: &StructuralEquivalenceDef,
        index: usize,
        state: &mut EquivalenceCompileState<'_>,
        constructor_depth: usize,
    ) -> Result<CompiledEquivalenceKind, SemanticError> {
        match definition {
            StructuralEquivalenceDef::Mu { body } => {
                state.binders.push((equivalence, index, constructor_depth));
                let body = self.compile_equivalence_node(*body, state, constructor_depth)?;
                state.binders.pop();
                Ok(CompiledEquivalenceKind::Mu { body })
            }
            StructuralEquivalenceDef::Var { .. } => unreachable!(),
            StructuralEquivalenceDef::Product { fields } => self
                .compile_named_children(fields, state, constructor_depth)
                .map(CompiledEquivalenceKind::Product),
            StructuralEquivalenceDef::Option { inner } => self
                .compile_equivalence_node(*inner, state, constructor_depth + 1)
                .map(|inner| CompiledEquivalenceKind::Option { inner }),
            StructuralEquivalenceDef::Sum { variants } => self
                .compile_tagged_children(variants, state, constructor_depth)
                .map(CompiledEquivalenceKind::Sum),
            StructuralEquivalenceDef::Set { element } => self
                .compile_equivalence_node(*element, state, constructor_depth + 1)
                .map(|element| CompiledEquivalenceKind::Set { element }),
            StructuralEquivalenceDef::Bag { element } => self
                .compile_equivalence_node(*element, state, constructor_depth + 1)
                .map(|element| CompiledEquivalenceKind::Bag { element }),
            StructuralEquivalenceDef::Seq { element } => self
                .compile_equivalence_node(*element, state, constructor_depth + 1)
                .map(|element| CompiledEquivalenceKind::Seq { element }),
            StructuralEquivalenceDef::Map { key, value } => {
                let key = self.compile_equivalence_node(*key, state, constructor_depth + 1)?;
                let value = self.compile_equivalence_node(*value, state, constructor_depth + 1)?;
                Ok(CompiledEquivalenceKind::Map { key, value })
            }
        }
    }

    fn compile_named_children(
        &self,
        children: &BTreeMap<SemanticId, SemanticId>,
        state: &mut EquivalenceCompileState<'_>,
        constructor_depth: usize,
    ) -> Result<Vec<(SemanticId, usize)>, SemanticError> {
        children
            .iter()
            .map(|(name, child)| {
                self.compile_equivalence_node(*child, state, constructor_depth + 1)
                    .map(|node| (*name, node))
            })
            .collect()
    }

    fn compile_tagged_children(
        &self,
        children: &BTreeMap<SemanticId, SemanticId>,
        state: &mut EquivalenceCompileState<'_>,
        constructor_depth: usize,
    ) -> Result<BTreeMap<SemanticId, usize>, SemanticError> {
        children
            .iter()
            .map(|(tag, child)| {
                self.compile_equivalence_node(*child, state, constructor_depth + 1)
                    .map(|node| (*tag, node))
            })
            .collect()
    }

    /// Admit the same standalone domain validation the ordinary canonical
    /// path performs. The certificate skips only this exact, immutable
    /// validation on later calls. The actual key dispatcher is unchanged.
    pub fn verify_equivalence_entry1261(
        &self,
        context: std::sync::Arc<SemanticContext>,
        equivalence: SemanticId,
        limit: usize,
    ) -> Result<(VerifiedEquivalenceEntry1261, usize), SemanticError> {
        let mut work = CanonicalEquivalenceTraversal1150::bounded1261(limit);
        self.equivalence_domain_inner::<true>(
            &context,
            equivalence,
            &mut BTreeSet::new(),
            &mut Vec::new(),
            0,
            &mut work,
        )?;
        Ok((
            VerifiedEquivalenceEntry1261 {
                context,
                epoch: self.validation_epoch(),
                equivalence,
            },
            work.validation_units1261(),
        ))
    }

    pub fn canonical_equivalence_key(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        value: &Value,
    ) -> Result<CanonicalEqKey, SemanticError> {
        if context.schema.structural_equivalence(equivalence).is_some() {
            self.equivalence_domain(context, equivalence)?;
        }
        self.canonical_equivalence_key_unchecked(context, equivalence, value)
    }

    /// Independent cold callers own the pre-admitted backing and temporary
    /// normalization. Keep the original validated canonical representation,
    /// but debit its actual typed finite work and raw source fold probes.
    pub fn canonical_equivalence_key_cold_metered1423(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        value: &Value,
        limit: usize,
        atoms: usize,
        bytes: usize,
        mut admit: impl FnMut(usize, usize) -> Result<(), SemanticError>,
    ) -> Result<(CanonicalEqKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        let mut validation = CanonicalEquivalenceTraversal1150::default();
        if context.schema.structural_equivalence(equivalence).is_some() {
            let size = context.schema.structural_equivalences().len();
            let bytes = Self::equivalence_validation_layout1425(context, equivalence)
                .ok_or(SemanticError::CanonicalWorkBudgetExceeded1261)?;
            admit(0, bytes)?;
            let mut active = Vec::new();
            let mut binders = Vec::new();
            active
                .try_reserve_exact(size)
                .map_err(|_| SemanticError::CanonicalWorkBudgetExceeded1261)?;
            binders
                .try_reserve_exact(size)
                .map_err(|_| SemanticError::CanonicalWorkBudgetExceeded1261)?;
            self.validate_equivalence_domain1425(
                context,
                equivalence,
                &mut active,
                &mut binders,
                0,
                &mut validation,
            )?;
        }
        let payload = crate::canonical_key::CanonicalPayloadAuthority1304::measured(&mut admit);
        let mut key_work =
            CanonicalEquivalenceTraversal1150::bounded_typed1293(limit, atoms, bytes);
        let key = self.canonical_equivalence_key_owned1304::<true>(
            context,
            equivalence,
            value,
            &mut key_work,
            &payload,
        )?;
        key_work.domain_visits = validation.domain_visits;
        key_work.binder_lookup_visits = validation.binder_lookup_visits;
        Ok((key, key_work))
    }

    pub fn equivalence_validation_layout1425(
        context: &SemanticContext,
        equivalence: SemanticId,
    ) -> Option<usize> {
        if context.schema.structural_equivalence(equivalence).is_none() {
            return Some(0);
        }
        let count = context.schema.structural_equivalences().len();
        let a = std::alloc::Layout::array::<SemanticId>(count).ok()?.size();
        a.checked_add(
            std::alloc::Layout::array::<(SemanticId, usize)>(count)
                .ok()?
                .size(),
        )
    }

    /// Checked domain proof only: the former cold caller discarded a full
    /// recursively expanded EquivalenceDomain (including each shared edge).
    /// Same guardedness/cycle/module checks, without Box and BTreeMap output.
    fn validate_equivalence_domain1425(
        &self,
        cx: &SemanticContext,
        id: SemanticId,
        active: &mut Vec<SemanticId>,
        binders: &mut Vec<(SemanticId, usize)>,
        depth: usize,
        meter: &mut CanonicalEquivalenceTraversal1150,
    ) -> Result<(), SemanticError> {
        meter.visit1261(CanonicalVisit1261::Domain)?;
        let Some(def) = cx.schema.structural_equivalence(id) else {
            self.resolve_primitive_equivalence(cx, id)?
                .ok_or(SemanticError::WrongModuleKind(id))?;
            return Ok(());
        };
        if let StructuralEquivalenceDef::Var { binder } = def {
            for (bound, bound_depth) in binders.iter().rev() {
                meter.visit1261(CanonicalVisit1261::Binder)?;
                if bound == binder {
                    if depth <= *bound_depth {
                        return Err(SemanticError::UnguardedStructuralRecursion(*binder));
                    }
                    meter.recursive = true;
                    return Ok(());
                }
            }
            return Err(SemanticError::FreeStructuralRecursion(*binder));
        }
        for found in active.iter() {
            meter.domain_visits = meter
                .domain_visits
                .checked_add(1)
                .ok_or(SemanticError::CanonicalWorkBudgetExceeded1261)?;
            if *found == id {
                return Err(SemanticError::CyclicStructuralEquivalence(id));
            }
        }
        if active.len() == active.capacity() {
            return Err(SemanticError::CanonicalWorkBudgetExceeded1261);
        }
        active.push(id);
        let deeper = depth
            .checked_add(1)
            .ok_or(SemanticError::CanonicalWorkBudgetExceeded1261)?;
        let result = match def {
            StructuralEquivalenceDef::Mu { body } => {
                if binders.len() == binders.capacity() {
                    return Err(SemanticError::CanonicalWorkBudgetExceeded1261);
                }
                meter.recursive = true;
                binders.push((id, depth));
                let exact =
                    self.validate_equivalence_domain1425(cx, *body, active, binders, depth, meter);
                binders.pop();
                exact
            }
            StructuralEquivalenceDef::Var { .. } => unreachable!(),
            StructuralEquivalenceDef::Product { fields } => fields.values().try_for_each(|child| {
                self.validate_equivalence_domain1425(cx, *child, active, binders, deeper, meter)
            }),
            StructuralEquivalenceDef::Sum { variants } => variants.values().try_for_each(|child| {
                self.validate_equivalence_domain1425(cx, *child, active, binders, deeper, meter)
            }),
            StructuralEquivalenceDef::Option { inner }
            | StructuralEquivalenceDef::Set { element: inner }
            | StructuralEquivalenceDef::Bag { element: inner }
            | StructuralEquivalenceDef::Seq { element: inner } => {
                self.validate_equivalence_domain1425(cx, *inner, active, binders, deeper, meter)
            }
            StructuralEquivalenceDef::Map { key, value } => {
                self.validate_equivalence_domain1425(cx, *key, active, binders, deeper, meter)?;
                self.validate_equivalence_domain1425(cx, *value, active, binders, deeper, meter)
            }
        };
        active.pop();
        result
    }

    /// Run the same validated canonical key traversal with explicit Mu/Var and
    /// domain-validation accounting. No alternate semantic representation.
    pub fn canonical_equivalence_key_with_work1150(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        value: &Value,
    ) -> Result<(CanonicalEqKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        let mut work = CanonicalEquivalenceTraversal1150::default();
        if context.schema.structural_equivalence(equivalence).is_some() {
            self.equivalence_domain_inner::<true>(
                context,
                equivalence,
                &mut BTreeSet::new(),
                &mut Vec::new(),
                0,
                &mut work,
            )?;
        }
        let key = self.canonical_equivalence_key_inner1150::<true>(
            context,
            equivalence,
            value,
            &mut work,
        )?;
        Ok((key, work))
    }

    pub fn canonical_equivalence_dependencies(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
    ) -> Result<Vec<CanonicalEquivalenceDependency>, SemanticError> {
        self.equivalence_domain(context, equivalence)?;
        let mut pending = vec![equivalence];
        let mut visited = BTreeSet::new();
        let mut dependencies = BTreeSet::new();
        while let Some(current) = pending.pop() {
            if !visited.insert(current) {
                continue;
            }
            if let Some(definition) = context.schema.structural_equivalence(current) {
                pending.extend(canonical_dependency_children(definition));
                continue;
            }
            let resolved = self
                .resolve_primitive_equivalence(context, current)?
                .ok_or(SemanticError::WrongModuleKind(current))?;
            dependencies.insert(CanonicalEquivalenceDependency {
                semantic_id: current,
                module_digest: resolved.module_digest(),
            });
        }
        Ok(dependencies.into_iter().collect())
    }

    pub fn canonical_structural_equivalence_dependencies(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
    ) -> Result<Vec<CanonicalStructuralEquivalenceDependency>, SemanticError> {
        self.equivalence_domain(context, equivalence)?;
        let mut pending = vec![equivalence];
        let mut visited = BTreeSet::new();
        let mut dependencies = BTreeMap::new();
        while let Some(current) = pending.pop() {
            if !visited.insert(current) {
                continue;
            }
            let Some(definition) = context.schema.structural_equivalence(current) else {
                let _ = self
                    .resolve_primitive_equivalence(context, current)?
                    .ok_or(SemanticError::WrongModuleKind(current))?;
                continue;
            };
            dependencies.insert(current, definition.clone());
            pending.extend(canonical_dependency_children(definition));
        }
        Ok(dependencies
            .into_iter()
            .map(
                |(semantic_id, definition)| CanonicalStructuralEquivalenceDependency {
                    semantic_id,
                    definition,
                },
            )
            .collect())
    }

    fn canonical_equivalence_key_unchecked(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        value: &Value,
    ) -> Result<CanonicalEqKey, SemanticError> {
        self.canonical_equivalence_key_inner1150::<false>(
            context,
            equivalence,
            value,
            &mut CanonicalEquivalenceTraversal1150::default(),
        )
    }

    fn canonical_equivalence_key_inner1150<const METER: bool>(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        value: &Value,
        work: &mut CanonicalEquivalenceTraversal1150,
    ) -> Result<CanonicalEqKey, SemanticError> {
        self.canonical_equivalence_key_owned1304::<METER>(
            context,
            equivalence,
            value,
            work,
            &crate::canonical_key::CanonicalPayloadAuthority1304::ordinary(),
        )
    }
    fn canonical_equivalence_key_owned1304<const METER: bool>(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        value: &Value,
        work: &mut CanonicalEquivalenceTraversal1150,
        payload: &crate::canonical_key::CanonicalPayloadAuthority1304<'_>,
    ) -> Result<CanonicalEqKey, SemanticError> {
        if METER {
            work.visit1261(CanonicalVisit1261::Key)?;
        }
        let Some(definition) = context.schema.structural_equivalence(equivalence) else {
            let primitive = self
                .resolve_primitive_equivalence(context, equivalence)?
                .ok_or(SemanticError::WrongModuleKind(equivalence))?;
            if let Value::Text(text) = value {
                if primitive.contract() == EquivalenceModule::TextAsciiCaseInsensitive {
                    return Ok(CanonicalEqKey::TextAsciiCaseInsensitive(
                        payload.folded(text)?,
                    ));
                }
            }
            return primitive.canonical_key(value);
        };
        self.canonical_structural_equivalence_key::<METER>(
            context,
            equivalence,
            definition,
            value,
            work,
            payload,
        )
    }

    fn canonical_structural_equivalence_key<const METER: bool>(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        definition: &StructuralEquivalenceDef,
        value: &Value,
        work: &mut CanonicalEquivalenceTraversal1150,
        payload: &crate::canonical_key::CanonicalPayloadAuthority1304<'_>,
    ) -> Result<CanonicalEqKey, SemanticError> {
        match (definition, value) {
            (StructuralEquivalenceDef::Mu { body }, _) => self
                .canonical_equivalence_key_owned1304::<METER>(context, *body, value, work, payload),
            (StructuralEquivalenceDef::Var { binder }, _) => self
                .canonical_equivalence_key_owned1304::<METER>(
                    context, *binder, value, work, payload,
                ),
            (StructuralEquivalenceDef::Product { fields }, Value::Product(values)) => self
                .canonical_product_key::<METER>(
                    context,
                    equivalence,
                    fields,
                    values,
                    work,
                    payload,
                ),
            (StructuralEquivalenceDef::Option { inner }, Value::Option(value)) => value
                .as_deref()
                .map_or(Ok(CanonicalEqKey::OptionNone), |value| {
                    self.canonical_equivalence_key_owned1304::<METER>(
                        context, *inner, value, work, payload,
                    )
                    .and_then(|value| payload.boxed(value))
                    .map(CanonicalEqKey::OptionSome)
                }),
            (StructuralEquivalenceDef::Sum { variants }, Value::Variant { tag, value }) => {
                let child_equivalence = variants
                    .get(tag)
                    .ok_or(SemanticError::TypeMismatch(equivalence))?;
                Ok(CanonicalEqKey::Variant {
                    tag: *tag,
                    value: payload.boxed(self.canonical_equivalence_key_owned1304::<METER>(
                        context,
                        *child_equivalence,
                        value,
                        work,
                        payload,
                    )?)?,
                })
            }
            (StructuralEquivalenceDef::Seq { element }, Value::Seq(values)) => payload
                .vector(
                    values.len(),
                    values.iter().map(|value| {
                        self.canonical_equivalence_key_owned1304::<METER>(
                            context, *element, value, work, payload,
                        )
                    }),
                )
                .map(CanonicalEqKey::Seq),
            (StructuralEquivalenceDef::Set { element }, Value::Set { elements, .. }) => {
                if METER && work.remaining1261.is_some() {
                    return crate::canonical_key::checked_finite_measure_emit1304(
                        elements,
                        work,
                        |work, value| {
                            self.canonical_equivalence_key_owned1304::<METER>(
                                context, *element, value, work, payload,
                            )
                        },
                        CanonicalEquivalenceTraversal1150::compare1261,
                        |size, iter| payload.vector(size, iter),
                    )
                    .map(CanonicalEqKey::Set);
                }
                let atoms = elements.iter().map(|value| {
                    self.canonical_equivalence_key_owned1304::<METER>(
                        context, *element, value, work, payload,
                    )
                });
                crate::canonical_key::try_finite_measure_from_atoms(atoms).map(CanonicalEqKey::Set)
            }
            (StructuralEquivalenceDef::Bag { element }, Value::Bag { entries, .. }) => {
                if METER && work.remaining1261.is_some() {
                    return crate::canonical_key::checked_finite_measure_emit1304(
                        entries,
                        work,
                        |work, (value, count)| {
                            Ok(CanonicalBagAtom {
                                value: self.canonical_equivalence_key_owned1304::<METER>(
                                    context, *element, value, work, payload,
                                )?,
                                stored_count: *count,
                            })
                        },
                        CanonicalEquivalenceTraversal1150::compare1261,
                        |size, iter| payload.vector(size, iter),
                    )
                    .map(CanonicalEqKey::Bag);
                }
                let atoms = entries.iter().map(|(value, count)| {
                    Ok(CanonicalBagAtom {
                        value: self.canonical_equivalence_key_owned1304::<METER>(
                            context, *element, value, work, payload,
                        )?,
                        stored_count: *count,
                    })
                });
                crate::canonical_key::try_finite_measure_from_atoms(atoms).map(CanonicalEqKey::Bag)
            }
            (
                StructuralEquivalenceDef::Map {
                    key: key_equivalence,
                    value: value_equivalence,
                },
                Value::Map { entries, .. },
            ) => {
                if METER && work.remaining1261.is_some() {
                    return crate::canonical_key::checked_finite_measure_emit1304(
                        entries,
                        work,
                        |work, (entry_key, entry_value)| {
                            Ok(CanonicalMapAtom {
                                key: self.canonical_equivalence_key_owned1304::<METER>(
                                    context,
                                    *key_equivalence,
                                    entry_key,
                                    work,
                                    payload,
                                )?,
                                value: self.canonical_equivalence_key_owned1304::<METER>(
                                    context,
                                    *value_equivalence,
                                    entry_value,
                                    work,
                                    payload,
                                )?,
                            })
                        },
                        CanonicalEquivalenceTraversal1150::compare1261,
                        |size, iter| payload.vector(size, iter),
                    )
                    .map(CanonicalEqKey::Map);
                }
                let atoms = entries.iter().map(|(entry_key, entry_value)| {
                    Ok(CanonicalMapAtom {
                        key: self.canonical_equivalence_key_owned1304::<METER>(
                            context,
                            *key_equivalence,
                            entry_key,
                            work,
                            payload,
                        )?,
                        value: self.canonical_equivalence_key_owned1304::<METER>(
                            context,
                            *value_equivalence,
                            entry_value,
                            work,
                            payload,
                        )?,
                    })
                });
                crate::canonical_key::try_finite_measure_from_atoms(atoms).map(CanonicalEqKey::Map)
            }
            _ => Err(SemanticError::TypeMismatch(equivalence)),
        }
    }

    fn canonical_product_key<const METER: bool>(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        fields: &BTreeMap<SemanticId, SemanticId>,
        values: &kernel_model::ValueProduct,
        work: &mut CanonicalEquivalenceTraversal1150,
        payload: &crate::canonical_key::CanonicalPayloadAuthority1304<'_>,
    ) -> Result<CanonicalEqKey, SemanticError> {
        if values.len() != fields.len() {
            return Err(SemanticError::TypeMismatch(equivalence));
        }
        payload
            .vector(
                fields.len(),
                fields.iter().map(|(field, child_equivalence)| {
                    let child = values
                        .get(field)
                        .ok_or(SemanticError::TypeMismatch(equivalence))?;
                    Ok((
                        *field,
                        self.canonical_equivalence_key_owned1304::<METER>(
                            context,
                            *child_equivalence,
                            child,
                            work,
                            payload,
                        )?,
                    ))
                }),
            )
            .map(CanonicalEqKey::Product)
    }

    pub fn equivalence_domain(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
    ) -> Result<EquivalenceDomain, SemanticError> {
        self.equivalence_domain_inner::<false>(
            context,
            equivalence,
            &mut BTreeSet::new(),
            &mut Vec::new(),
            0,
            &mut CanonicalEquivalenceTraversal1150::default(),
        )
    }

    pub fn equivalence_refines(
        &self,
        context: &SemanticContext,
        finer: SemanticId,
        coarser: SemanticId,
    ) -> Result<bool, SemanticError> {
        self.equivalence_domain(context, finer)?;
        self.equivalence_domain(context, coarser)?;
        self.equivalence_refines_inner(
            context,
            finer,
            coarser,
            &mut BTreeSet::new(),
            &mut Vec::new(),
        )
    }

    fn equivalence_refines_inner(
        &self,
        context: &SemanticContext,
        finer: SemanticId,
        coarser: SemanticId,
        stack: &mut BTreeSet<(SemanticId, SemanticId)>,
        recursive_pairs: &mut Vec<(SemanticId, SemanticId)>,
    ) -> Result<bool, SemanticError> {
        if finer == coarser {
            return Ok(true);
        }
        if !stack.insert((finer, coarser)) {
            return Err(SemanticError::CyclicStructuralEquivalence(finer));
        }

        let result = match (
            context.schema.structural_equivalence(finer),
            context.schema.structural_equivalence(coarser),
        ) {
            (
                Some(StructuralEquivalenceDef::Mu { body: finer_body }),
                Some(StructuralEquivalenceDef::Mu { body: coarser_body }),
            ) => {
                recursive_pairs.push((finer, coarser));
                let result = self.equivalence_refines_inner(
                    context,
                    *finer_body,
                    *coarser_body,
                    stack,
                    recursive_pairs,
                );
                recursive_pairs.pop();
                result
            }
            (
                Some(StructuralEquivalenceDef::Var {
                    binder: finer_binder,
                }),
                Some(StructuralEquivalenceDef::Var {
                    binder: coarser_binder,
                }),
            ) => Ok(recursive_pairs
                .iter()
                .rev()
                .any(|pair| pair == &(*finer_binder, *coarser_binder))),
            (
                Some(StructuralEquivalenceDef::Product { fields: finer }),
                Some(StructuralEquivalenceDef::Product { fields: coarser }),
            )
            | (
                Some(StructuralEquivalenceDef::Sum { variants: finer }),
                Some(StructuralEquivalenceDef::Sum { variants: coarser }),
            ) => self.keyed_equivalences_refine(context, finer, coarser, stack, recursive_pairs),
            (
                Some(StructuralEquivalenceDef::Option { inner: finer }),
                Some(StructuralEquivalenceDef::Option { inner: coarser }),
            )
            | (
                Some(StructuralEquivalenceDef::Set { element: finer }),
                Some(StructuralEquivalenceDef::Set { element: coarser }),
            )
            | (
                Some(StructuralEquivalenceDef::Bag { element: finer }),
                Some(StructuralEquivalenceDef::Bag { element: coarser }),
            )
            | (
                Some(StructuralEquivalenceDef::Seq { element: finer }),
                Some(StructuralEquivalenceDef::Seq { element: coarser }),
            ) => self.equivalence_refines_inner(context, *finer, *coarser, stack, recursive_pairs),
            (
                Some(StructuralEquivalenceDef::Map {
                    key: finer_key,
                    value: finer_value,
                }),
                Some(StructuralEquivalenceDef::Map {
                    key: coarser_key,
                    value: coarser_value,
                }),
            ) => Ok(self.equivalence_refines_inner(
                context,
                *finer_key,
                *coarser_key,
                stack,
                recursive_pairs,
            )? && self.equivalence_refines_inner(
                context,
                *finer_value,
                *coarser_value,
                stack,
                recursive_pairs,
            )?),
            (None, None) => self.leaf_equivalence_refines(context, finer, coarser),
            _ => Ok(false),
        };
        stack.remove(&(finer, coarser));
        result
    }

    fn keyed_equivalences_refine(
        &self,
        context: &SemanticContext,
        finer: &BTreeMap<SemanticId, SemanticId>,
        coarser: &BTreeMap<SemanticId, SemanticId>,
        stack: &mut BTreeSet<(SemanticId, SemanticId)>,
        recursive_pairs: &mut Vec<(SemanticId, SemanticId)>,
    ) -> Result<bool, SemanticError> {
        if finer.len() == coarser.len() {
            for (key, finer_child) in finer {
                let Some(coarser_child) = coarser.get(key) else {
                    return Ok(false);
                };
                if !self.equivalence_refines_inner(
                    context,
                    *finer_child,
                    *coarser_child,
                    stack,
                    recursive_pairs,
                )? {
                    return Ok(false);
                }
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn leaf_equivalence_refines(
        &self,
        context: &SemanticContext,
        finer: SemanticId,
        coarser: SemanticId,
    ) -> Result<bool, SemanticError> {
        let finer = self.equivalence_contract(context, finer)?;
        let coarser = self.equivalence_contract(context, coarser)?;
        Ok(finer == coarser
            || matches!(
                (finer, coarser),
                (
                    EquivalenceModule::TextExact,
                    EquivalenceModule::TextAsciiCaseInsensitive
                )
            ))
    }

    pub(super) fn equivalence_contract(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
    ) -> Result<EquivalenceModule, SemanticError> {
        let digest = context
            .environment
            .module(equivalence)
            .ok_or(SemanticError::WrongModuleKind(equivalence))?;
        match self.equivalence_implementation(digest) {
            Some(implementation) => Ok(implementation.contract),
            None if self.module_available(digest) => {
                Err(SemanticError::WrongModuleKind(equivalence))
            }
            None => Err(SemanticError::ModuleUnavailable(digest)),
        }
    }

    fn equivalence_domain_inner<const METER: bool>(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        stack: &mut BTreeSet<SemanticId>,
        binders: &mut Vec<(SemanticId, usize)>,
        constructor_depth: usize,
        work: &mut CanonicalEquivalenceTraversal1150,
    ) -> Result<EquivalenceDomain, SemanticError> {
        if METER {
            work.visit1261(CanonicalVisit1261::Domain)?;
        }
        if let Some(definition) = context.schema.structural_equivalence(equivalence) {
            if let StructuralEquivalenceDef::Var { binder } = definition {
                let mut matching = None;
                for (distance, (candidate, binder_depth)) in binders.iter().rev().enumerate() {
                    if METER {
                        work.visit1261(CanonicalVisit1261::Binder)?;
                    }
                    if candidate == binder {
                        matching = Some((distance, *binder_depth));
                        break;
                    }
                }
                let Some((distance, binder_depth)) = matching else {
                    return Err(SemanticError::FreeStructuralRecursion(*binder));
                };
                if constructor_depth <= binder_depth {
                    return Err(SemanticError::UnguardedStructuralRecursion(*binder));
                }
                if METER {
                    work.recursive = true;
                }
                return Ok(EquivalenceDomain::Var(distance));
            }
            if !stack.insert(equivalence) {
                return Err(SemanticError::CyclicStructuralEquivalence(equivalence));
            }
            let child_depth = constructor_depth + 1;
            let result = match definition {
                StructuralEquivalenceDef::Mu { body } => {
                    if METER {
                        work.recursive = true;
                    }
                    binders.push((equivalence, constructor_depth));
                    let body = self.equivalence_domain_inner::<METER>(
                        context,
                        *body,
                        stack,
                        binders,
                        constructor_depth,
                        work,
                    )?;
                    binders.pop();
                    Ok(EquivalenceDomain::Mu(Box::new(body)))
                }
                StructuralEquivalenceDef::Var { .. } => unreachable!(),
                StructuralEquivalenceDef::Product { fields } => fields
                    .iter()
                    .map(|(field, child)| {
                        self.equivalence_domain_inner::<METER>(
                            context,
                            *child,
                            stack,
                            binders,
                            child_depth,
                            work,
                        )
                        .map(|domain| (*field, domain))
                    })
                    .collect::<Result<BTreeMap<_, _>, _>>()
                    .map(EquivalenceDomain::Product),
                StructuralEquivalenceDef::Option { inner } => self
                    .equivalence_domain_inner::<METER>(
                        context,
                        *inner,
                        stack,
                        binders,
                        child_depth,
                        work,
                    )
                    .map(Box::new)
                    .map(EquivalenceDomain::Option),
                StructuralEquivalenceDef::Sum { variants } => variants
                    .iter()
                    .map(|(tag, child)| {
                        self.equivalence_domain_inner::<METER>(
                            context,
                            *child,
                            stack,
                            binders,
                            child_depth,
                            work,
                        )
                        .map(|domain| (*tag, domain))
                    })
                    .collect::<Result<BTreeMap<_, _>, _>>()
                    .map(EquivalenceDomain::Sum),
                StructuralEquivalenceDef::Set { element } => self
                    .equivalence_domain_inner::<METER>(
                        context,
                        *element,
                        stack,
                        binders,
                        child_depth,
                        work,
                    )
                    .map(Box::new)
                    .map(EquivalenceDomain::Set),
                StructuralEquivalenceDef::Bag { element } => self
                    .equivalence_domain_inner::<METER>(
                        context,
                        *element,
                        stack,
                        binders,
                        child_depth,
                        work,
                    )
                    .map(Box::new)
                    .map(EquivalenceDomain::Bag),
                StructuralEquivalenceDef::Seq { element } => self
                    .equivalence_domain_inner::<METER>(
                        context,
                        *element,
                        stack,
                        binders,
                        child_depth,
                        work,
                    )
                    .map(Box::new)
                    .map(EquivalenceDomain::Seq),
                StructuralEquivalenceDef::Map { key, value } => Ok(EquivalenceDomain::Map {
                    key: Box::new(self.equivalence_domain_inner::<METER>(
                        context,
                        *key,
                        stack,
                        binders,
                        child_depth,
                        work,
                    )?),
                    value: Box::new(self.equivalence_domain_inner::<METER>(
                        context,
                        *value,
                        stack,
                        binders,
                        child_depth,
                        work,
                    )?),
                }),
            };
            stack.remove(&equivalence);
            return result;
        }
        let digest = context
            .environment
            .module(equivalence)
            .ok_or(SemanticError::WrongModuleKind(equivalence))?;
        match self.equivalence_implementation(digest) {
            Some(implementation) => Ok(implementation.contract.domain()),
            None if self.module_available(digest) => {
                Err(SemanticError::WrongModuleKind(equivalence))
            }
            None => Err(SemanticError::ModuleUnavailable(digest)),
        }
    }

    pub fn equivalent(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        left: &Value,
        right: &Value,
    ) -> Result<bool, SemanticError> {
        if context.schema.structural_equivalence(equivalence).is_some() {
            self.equivalence_domain(context, equivalence)?;
        }
        self.equivalent_unchecked(context, equivalence, left, right)
    }

    fn equivalent_unchecked(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        left: &Value,
        right: &Value,
    ) -> Result<bool, SemanticError> {
        if let Some(definition) = context.schema.structural_equivalence(equivalence) {
            return self.equivalent_structural(context, equivalence, definition, left, right);
        }
        let digest = context
            .environment
            .module(equivalence)
            .ok_or(SemanticError::WrongModuleKind(equivalence))?;
        let module = match self.equivalence_implementation(digest) {
            Some(module) => module,
            None if self.module_available(digest) => {
                return Err(SemanticError::WrongModuleKind(equivalence));
            }
            None => return Err(SemanticError::ModuleUnavailable(digest)),
        };
        module.contract.equivalent(left, right, equivalence)
    }

    fn equivalent_structural(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        definition: &StructuralEquivalenceDef,
        left: &Value,
        right: &Value,
    ) -> Result<bool, SemanticError> {
        match (definition, left, right) {
            (StructuralEquivalenceDef::Mu { body }, _, _) => {
                self.equivalent_unchecked(context, *body, left, right)
            }
            (StructuralEquivalenceDef::Var { binder }, _, _) => {
                self.equivalent_unchecked(context, *binder, left, right)
            }
            (
                StructuralEquivalenceDef::Product { fields },
                Value::Product(left),
                Value::Product(right),
            ) => self.product_values_equivalent(context, fields, left, right),
            (
                StructuralEquivalenceDef::Option { inner },
                Value::Option(left),
                Value::Option(right),
            ) => match (left.as_deref(), right.as_deref()) {
                (None, None) => Ok(true),
                (Some(left), Some(right)) => {
                    self.equivalent_unchecked(context, *inner, left, right)
                }
                _ => Ok(false),
            },
            (
                StructuralEquivalenceDef::Sum { variants },
                Value::Variant {
                    tag: left_tag,
                    value: left,
                },
                Value::Variant {
                    tag: right_tag,
                    value: right,
                },
            ) => {
                if left_tag != right_tag {
                    return Ok(false);
                }
                let child = variants
                    .get(left_tag)
                    .ok_or(SemanticError::TypeMismatch(equivalence))?;
                self.equivalent_unchecked(context, *child, left, right)
            }
            (StructuralEquivalenceDef::Seq { element }, Value::Seq(left), Value::Seq(right)) => {
                self.sequence_values_equivalent(context, *element, left, right)
            }
            (
                StructuralEquivalenceDef::Set { element },
                Value::Set { elements: left, .. },
                Value::Set {
                    elements: right, ..
                },
            ) => self.unordered_values_equivalent(context, *element, left, right),
            (
                StructuralEquivalenceDef::Bag { element },
                Value::Bag { entries: left, .. },
                Value::Bag { entries: right, .. },
            ) => self.bag_values_equivalent(context, *element, left, right),
            (
                StructuralEquivalenceDef::Map { key, value },
                Value::Map { entries: left, .. },
                Value::Map { entries: right, .. },
            ) => self.map_values_equivalent(context, *key, *value, left, right),
            _ => Err(SemanticError::TypeMismatch(equivalence)),
        }
    }

    fn product_values_equivalent(
        &self,
        context: &SemanticContext,
        fields: &BTreeMap<SemanticId, SemanticId>,
        left: &kernel_model::ValueProduct,
        right: &kernel_model::ValueProduct,
    ) -> Result<bool, SemanticError> {
        if left.len() != fields.len() || right.len() != fields.len() {
            return Ok(false);
        }
        for (field, child_equivalence) in fields {
            let (Some(left), Some(right)) = (left.get(field), right.get(field)) else {
                return Ok(false);
            };
            if !self.equivalent_unchecked(context, *child_equivalence, left, right)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn sequence_values_equivalent(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        left: &[Value],
        right: &[Value],
    ) -> Result<bool, SemanticError> {
        if left.len() != right.len() {
            return Ok(false);
        }
        for (left, right) in left.iter().zip(right) {
            if !self.equivalent_unchecked(context, equivalence, left, right)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn bag_values_equivalent(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        left: &[(Value, u64)],
        right: &[(Value, u64)],
    ) -> Result<bool, SemanticError> {
        let canonicalize = |entries: &[(Value, u64)]| {
            crate::canonical_key::try_finite_measure_from_atoms(entries.iter().map(
                |(value, count)| {
                    Ok(CanonicalBagAtom {
                        value: self.canonical_equivalence_key_unchecked(
                            context,
                            equivalence,
                            value,
                        )?,
                        stored_count: *count,
                    })
                },
            ))
        };
        Ok(canonicalize(left)? == canonicalize(right)?)
    }

    fn map_values_equivalent(
        &self,
        context: &SemanticContext,
        key_equivalence: SemanticId,
        value_equivalence: SemanticId,
        left: &[(Value, Value)],
        right: &[(Value, Value)],
    ) -> Result<bool, SemanticError> {
        let canonicalize = |entries: &[(Value, Value)]| {
            crate::canonical_key::try_finite_measure_from_atoms(entries.iter().map(
                |(key, value)| {
                    Ok(CanonicalMapAtom {
                        key: self.canonical_equivalence_key_unchecked(
                            context,
                            key_equivalence,
                            key,
                        )?,
                        value: self.canonical_equivalence_key_unchecked(
                            context,
                            value_equivalence,
                            value,
                        )?,
                    })
                },
            ))
        };
        Ok(canonicalize(left)? == canonicalize(right)?)
    }

    fn unordered_values_equivalent(
        &self,
        context: &SemanticContext,
        equivalence: SemanticId,
        left: &[Value],
        right: &[Value],
    ) -> Result<bool, SemanticError> {
        let canonicalize =
            |values: &[Value]| {
                crate::canonical_key::try_finite_measure_from_atoms(values.iter().map(|value| {
                    self.canonical_equivalence_key_unchecked(context, equivalence, value)
                }))
            };
        Ok(canonicalize(left)? == canonicalize(right)?)
    }
}
