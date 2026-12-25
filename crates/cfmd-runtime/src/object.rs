use crate::runtime::ReadContext;
use crate::{
    Error, ErrorKind, Field, GroupKey, PrimitiveEquivalence, PrimitiveOrdering, Projection, Query,
    Relation, RelationColumnId, RelationId, RelationQuery, Result, RowCodec, RuleValueExpr,
    SchemaBuilder, SemanticRuleExpr, TextPattern, Type, TypedQuery, Value, ValueCodec,
};
use std::collections::BTreeSet;
use std::marker::PhantomData;

const FNV128_OFFSET: u128 = 144_066_263_297_769_815_596_495_629_667_062_367_629;
const FNV128_PRIME: u128 = 309_485_009_821_345_068_724_781_371;

const fn hash_bytes(mut hash: u128, bytes: &[u8]) -> u128 {
    let mut index = 0;
    while index < bytes.len() {
        hash ^= bytes[index] as u128;
        hash = hash.wrapping_mul(FNV128_PRIME);
        index += 1;
    }
    hash
}

/// Stable deterministic product-layer semantic identity derived from explicit textual keys.
///
/// The mapping is intentionally simple and language-portable. Collisions remain fail-closed at
/// schema construction; callers should use stable, application-qualified object keys.
#[doc(hidden)]
#[must_use]
pub const fn __semantic_id(domain: &str, owner: &str, member: &str) -> u128 {
    let hash = hash_bytes(FNV128_OFFSET, domain.as_bytes());
    let hash = hash_bytes(hash, &[0]);
    let hash = hash_bytes(hash, owner.as_bytes());
    let hash = hash_bytes(hash, &[0]);
    hash_bytes(hash, member.as_bytes())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectEquivalence {
    Primitive(PrimitiveEquivalence),
    OptionOf(PrimitiveEquivalence),
}

#[must_use]
pub(crate) fn count_equivalence_id() -> crate::EquivalenceId {
    crate::EquivalenceId::new(__semantic_id("cfmd.runtime.aggregate.v1", "count", "i64"))
}

#[must_use]
pub(crate) fn count_ordering_id() -> crate::OrderingId {
    crate::OrderingId::new(__semantic_id(
        "cfmd.runtime.aggregate.v1",
        "count",
        "ordering",
    ))
}

#[must_use]
pub(crate) fn exact_f64_sum_ordering_id() -> crate::OrderingId {
    crate::OrderingId::new(__semantic_id(
        "cfmd.runtime.aggregate.v1",
        "exact-f64-sum",
        "ordering",
    ))
}

pub(crate) fn decode_exact_count471(result: &crate::RelationResult) -> Result<usize> {
    let [row] = result.rows() else {
        return Err(Error::new(
            ErrorKind::InvariantViolation,
            "exact count aggregate did not return exactly one row",
        ));
    };
    let [Value::I64(count)] = row.as_slice() else {
        return Err(Error::new(
            ErrorKind::InvariantViolation,
            "exact count aggregate returned an invalid row shape",
        ));
    };
    usize::try_from(*count).map_err(|_| {
        Error::new(
            ErrorKind::InvariantViolation,
            "exact count aggregate cannot be represented as usize",
        )
    })
}

/// A Rust value that can appear as an object field with a default CFMD semantic equality.
pub trait ObjectValue: ValueCodec {
    /// Opt in only when all schema descriptor methods are invariant.
    #[doc(hidden)]
    const __STATIC_SCHEMA1076: bool = false;
    fn object_type() -> Type;
    fn equivalence() -> ObjectEquivalence;
    #[must_use]
    fn ordering() -> Option<PrimitiveOrdering> {
        None
    }
    #[must_use]
    fn role() -> ObjectFieldRole {
        ObjectFieldRole::Value
    }
}

pub trait ObjectPatchField<S: Object, V: ObjectValue> {
    fn into_patch_field(self) -> Result<Field<S, V>>;
}

impl<S: Object, V: ObjectValue> ObjectPatchField<S, V> for Field<S, V> {
    fn into_patch_field(self) -> Result<Field<S, V>> {
        Ok(self)
    }
}

pub trait OrderedObjectValue: ObjectValue + Sized {
    #[doc(hidden)]
    fn __into_ordered_statistic_bound(self) -> crate::OrderedStatisticBound;
}

macro_rules! scalar_object_value {
    ($rust:ty, $type_expr:expr, $equivalence:expr, $ordering:expr, $bound:expr) => {
        impl ObjectValue for $rust {
            const __STATIC_SCHEMA1076: bool = true;
            fn object_type() -> Type {
                $type_expr
            }

            fn equivalence() -> ObjectEquivalence {
                ObjectEquivalence::Primitive($equivalence)
            }
            fn ordering() -> Option<PrimitiveOrdering> {
                Some($ordering)
            }
        }
        impl OrderedObjectValue for $rust {
            fn __into_ordered_statistic_bound(self) -> crate::OrderedStatisticBound {
                ($bound)(self)
            }
        }
    };
}

scalar_object_value!(
    (),
    Type::unit(),
    PrimitiveEquivalence::UnitExact,
    PrimitiveOrdering::UnitExact,
    |()| crate::OrderedStatisticBound::Unit
);
scalar_object_value!(
    bool,
    Type::bool(),
    PrimitiveEquivalence::BoolExact,
    PrimitiveOrdering::BoolAscending,
    crate::OrderedStatisticBound::Bool
);
scalar_object_value!(
    i64,
    Type::i64(),
    PrimitiveEquivalence::I64Exact,
    PrimitiveOrdering::I64Ascending,
    crate::OrderedStatisticBound::I64
);
scalar_object_value!(
    f64,
    Type::f64(),
    PrimitiveEquivalence::F64Bitwise,
    PrimitiveOrdering::F64Total,
    |value: f64| crate::OrderedStatisticBound::F64Bits(value.to_bits())
);
scalar_object_value!(
    String,
    Type::text(),
    PrimitiveEquivalence::TextExact,
    PrimitiveOrdering::TextBinary,
    crate::OrderedStatisticBound::Text
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectRelationshipCardinality {
    RequiredOne,
    OptionalOne,
    Many,
}

/// First-class object relationship value for a zero-to-many edge.
///
/// The relationship itself is stored by CFMD as an internal edge relation, not as an embedded
/// collection column. A materialized `Many<T>` is bound to the snapshot that produced its owner.
/// Merely accessing the field performs no I/O; [`Many::query`] and [`Many::load`] make reads
/// explicit and therefore keep accidental N+1 behavior visible in application code.
pub struct Many<T> {
    source_binding470: Option<SourceManyBinding470>,
    speculative_binding492: Option<SpeculativeManyBinding492>,
    pending: Option<Vec<T>>,
}

/// Read-only source-issued owner of a virtual Many relationship. The erased
/// source type is represented by a monomorphized loader, not a full Revision.
struct SpeculativeManyBinding492 {
    reader: crate::SourceScopedRead488,
    source_id: u128,
    field: &'static str,
    selector: fn(&crate::SourceScopedRead488, u128, &str) -> Result<Vec<u128>>,
    query_selector: fn(&crate::SourceScopedRead488, u128, &str) -> Result<Query>,
}

struct SourceManyBinding470 {
    reader: crate::DetachedReadContext468,
    source_id: u128,
    field: &'static str,
    selector: fn(&crate::DetachedReadContext468, u128, &str) -> Result<Query>,
}

impl Clone for SpeculativeManyBinding492 {
    fn clone(&self) -> Self {
        Self {
            reader: self.reader.clone(),
            source_id: self.source_id,
            field: self.field,
            selector: self.selector,
            query_selector: self.query_selector,
        }
    }
}

impl Clone for SourceManyBinding470 {
    fn clone(&self) -> Self {
        Self {
            reader: self.reader.clone(),
            source_id: self.source_id,
            field: self.field,
            selector: self.selector,
        }
    }
}

impl<T> std::fmt::Debug for Many<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Many")
            .field(
                "bound",
                &(self.source_binding470.is_some() || self.speculative_binding492.is_some()),
            )
            .finish_non_exhaustive()
    }
}

impl<T: Clone> Clone for Many<T> {
    fn clone(&self) -> Self {
        Self {
            source_binding470: self.source_binding470.clone(),
            speculative_binding492: self.speculative_binding492.clone(),
            pending: self.pending.clone(),
        }
    }
}

impl<T> Default for Many<T> {
    fn default() -> Self {
        Self::__new()
    }
}

impl<T: PartialEq> PartialEq for Many<T> {
    fn eq(&self, other: &Self) -> bool {
        self.pending == other.pending
            && match (&self.speculative_binding492, &other.speculative_binding492) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    a.source_id == b.source_id
                        && a.field == b.field
                        && a.reader.same_view492(&b.reader)
                }
                _ => false,
            }
            && match (&self.source_binding470, &other.source_binding470) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    a.source_id == b.source_id
                        && a.field == b.field
                        && a.reader.revision() == b.reader.revision()
                }
                _ => false,
            }
    }
}

impl<T: Eq> Eq for Many<T> {}

impl<T> Many<T> {
    #[doc(hidden)]
    #[must_use]
    pub const fn __new() -> Self {
        Self {
            source_binding470: None,
            speculative_binding492: None,
            pending: None,
        }
    }

    /// Creates an explicit detached relationship value for a new object graph.
    #[must_use]
    pub fn new(values: impl IntoIterator<Item = T>) -> Self {
        Self {
            source_binding470: None,
            speculative_binding492: None,
            pending: Some(values.into_iter().collect()),
        }
    }

    /// Creates an explicit empty relationship for a new object graph.
    #[must_use]
    pub fn empty() -> Self {
        Self::new(std::iter::empty())
    }

    /// Certify that no explicit detached child would be lost by a flat
    /// source-native object birth. A bound value is never a detached graph.
    #[doc(hidden)]
    pub fn __source_empty483(&self) -> Result<()> {
        if self.source_binding470.is_some()
            || self.speculative_binding492.is_some()
            || self
                .pending
                .as_ref()
                .is_some_and(|values| !values.is_empty())
        {
            Err(Error::new(
                ErrorKind::InvalidPlan,
                "source-native birth requires an empty, unbound Many relationship",
            ))
        } else {
            Ok(())
        }
    }

    #[doc(hidden)]
    pub fn __graph_pending942(&self) -> Result<&[T]> {
        if self.is_bound() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "graph reservation cannot inspect a snapshot-bound relationship",
            ));
        }
        Ok(self.pending.as_deref().unwrap_or(&[]))
    }

    #[doc(hidden)]
    pub fn __into_pending(self) -> Result<Vec<T>> {
        if self.source_binding470.is_some() || self.speculative_binding492.is_some() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "cannot insert a snapshot-bound Many<T> as a detached object graph",
            ));
        }
        Ok(self.pending.unwrap_or_default())
    }

    #[doc(hidden)]
    #[doc(hidden)]
    #[must_use]
    pub fn is_bound(&self) -> bool {
        self.source_binding470.is_some() || self.speculative_binding492.is_some()
    }
}

fn select_source_many471<S: Object, T: Object>(
    reader: &crate::DetachedReadContext468,
    source_id: u128,
    field: &str,
) -> Result<Query> {
    let owner = reader
        .source_objects469::<S>()?
        .get(crate::Id::new(source_id))?
        .ok_or_else(|| {
            Error::new(
                ErrorKind::Cardinality,
                "source-bound Many<T> owner is absent from pinned Physical root",
            )
        })?;
    owner.many_query471::<T>(field)?.into_raw()
}

fn select_speculative_many492<S: Object, T: Object>(
    reader: &crate::SourceScopedRead488,
    source_id: u128,
    field: &str,
) -> Result<Vec<u128>> {
    Ok(reader
        .many_targets_lazy493::<S, T>(crate::Id::new(source_id), field)?
        .into_iter()
        .map(crate::Id::raw)
        .collect())
}

fn select_speculative_many_query942<S: Object, T: Object>(
    reader: &crate::SourceScopedRead488,
    source_id: u128,
    field: &str,
) -> Result<Query> {
    reader.many_query942::<S, T>(crate::Id::new(source_id), field)
}

impl<T: Object> Many<T> {
    /// Bind a virtual Many field to a source-issued detached reader; schema and
    /// edge validation are performed by the *same* SourceObject469 traversal.
    #[doc(hidden)]
    pub fn __bind_source_native470<S: Object>(
        &mut self,
        reader: crate::DetachedReadContext468,
        source_id: u128,
        field: &'static str,
    ) {
        self.speculative_binding492 = None;
        self.source_binding470 = Some(SourceManyBinding470 {
            reader,
            source_id,
            field,
            selector: select_source_many471::<S, T>,
        });
        self.pending = None;
    }

    /// Bind a declared Many/OwnedMany edge to the immutable speculative view.
    #[doc(hidden)]
    pub fn __bind_speculative492<S: Object>(
        &mut self,
        reader: crate::SourceScopedRead488,
        source_id: u128,
        field: &'static str,
    ) {
        self.source_binding470 = None;
        self.speculative_binding492 = Some(SpeculativeManyBinding492 {
            reader,
            source_id,
            field,
            selector: select_speculative_many492::<S, T>,
            query_selector: select_speculative_many_query942::<S, T>,
        });
        self.pending = None;
    }

    /// A typed read-only selector bound to the exact immutable Physical/B1 source.
    pub fn source_query471(&self) -> Result<crate::SourceObjectQuery471<T>> {
        if self.speculative_binding492.is_some() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "speculative Many cannot construct a pinned SourceObjectQuery; use load()",
            ));
        }
        let binding = self.source_binding470.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "Many<T> has no source-native read binding",
            )
        })?;
        crate::SourceObjectQuery471::new(
            binding.reader.clone(),
            (binding.selector)(&binding.reader, binding.source_id, binding.field)?,
        )
    }

    /// Builds an object query for this concrete relationship value. No I/O occurs until the
    /// returned query is evaluated.
    /// Resolve this Many relationship on its pinned Carrier-native Physical/B1 source.
    pub fn query(&self) -> Result<crate::SourceObjectQuery471<T>> {
        if let Some(binding) = &self.speculative_binding492 {
            return crate::SourceObjectQuery471::new_scoped942(
                binding.reader.clone(),
                (binding.query_selector)(&binding.reader, binding.source_id, binding.field)?,
            );
        }
        self.source_query471()
    }

    /// Relationship-local query against the native source.
    /// Narrows this concrete relationship using ordinary object-first predicates. The returned
    /// selection remains a relationship value: it can be read or mutated without materializing
    /// target objects merely to discover their identities.
    pub fn where_<F, P>(&self, predicate: F) -> Result<crate::SourceObjectQuery471<T>>
    where
        F: FnOnce(&T::Proxy) -> P,
        P: crate::ObjectPredicate<T>,
    {
        Ok(self.query()?.where_(predicate))
    }

    /// Explicitly materializes this relationship at the owner's snapshot.
    pub fn load(&self) -> Result<Vec<T>> {
        if let Some(bound) = &self.speculative_binding492 {
            return bound.reader.load_many_atomic493::<T>(
                bound.source_id,
                bound.field,
                bound.selector,
            );
        }
        if self.source_binding470.is_some() {
            return self.source_query471()?.all();
        }
        Err(Error::new(
            ErrorKind::InvalidPlan,
            "Many<T> requires a pinned Carrier Native source",
        ))
    }

    /// Object-first alias for explicit full relationship materialization.
    pub fn all(&self) -> Result<Vec<T>> {
        self.load()
    }

    pub fn first_or_none(&self) -> Result<Option<T>> {
        if self.source_binding470.is_some() || self.speculative_binding492.is_some() {
            return Ok(self.load()?.into_iter().next());
        }
        Ok(self.load()?.into_iter().next())
    }

    pub fn one_or_none(&self) -> Result<Option<T>> {
        if self.source_binding470.is_some() || self.speculative_binding492.is_some() {
            let mut values = self.load()?;
            return match values.len() {
                0 => Ok(None),
                1 => Ok(values.pop()),
                _ => Err(Error::new(
                    ErrorKind::Cardinality,
                    "expected at most one source-native Many target",
                )),
            };
        }
        Err(Error::new(
            ErrorKind::InvalidPlan,
            "Many<T> requires a pinned Carrier Native source",
        ))
    }

    pub fn one(&self) -> Result<T> {
        if self.source_binding470.is_some() || self.speculative_binding492.is_some() {
            let mut values = self.load()?;
            if values.len() != 1 {
                return Err(Error::new(
                    ErrorKind::Cardinality,
                    "source-native Many requires exactly one target",
                ));
            }
            return Ok(values.remove(0));
        }
        Err(Error::new(
            ErrorKind::InvalidPlan,
            "Many<T> requires a pinned Carrier Native source",
        ))
    }

    /// Counts relationship edges without materializing target objects.
    pub fn count(&self) -> Result<usize> {
        if let Some(bound) = &self.speculative_binding492 {
            return Ok((bound.selector)(&bound.reader, bound.source_id, bound.field)?.len());
        }
        if self.source_binding470.is_some() {
            return self.source_query471()?.count();
        }
        Err(Error::new(
            ErrorKind::InvalidPlan,
            "Many<T> requires a pinned Carrier Native source",
        ))
    }
}

/// Exclusive object-first zero-to-many ownership relation.
///
/// Unlike [`Many<T>`], a target may have at most one owner in this relationship. Moving ownership
/// is an atomic edge rewrite; the target object itself is not rewritten. Orphan handling is a
/// schema policy and defaults to [`crate::OrphanPolicy::Keep`].
pub struct OwnedMany<T> {
    inner: Many<T>,
    orphan_policy: crate::plan::OrphanPolicy,
}

impl<T> std::fmt::Debug for OwnedMany<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OwnedMany")
            .field("bound", &self.inner.is_bound())
            .field("orphan_policy", &self.orphan_policy)
            .finish_non_exhaustive()
    }
}

impl<T: Clone> Clone for OwnedMany<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            orphan_policy: self.orphan_policy,
        }
    }
}

impl<T> Default for OwnedMany<T> {
    fn default() -> Self {
        Self::__new()
    }
}

impl<T: PartialEq> PartialEq for OwnedMany<T> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner && self.orphan_policy == other.orphan_policy
    }
}

impl<T: Eq> Eq for OwnedMany<T> {}

impl<T> OwnedMany<T> {
    #[doc(hidden)]
    #[must_use]
    pub const fn __new() -> Self {
        Self {
            inner: Many::__new(),
            orphan_policy: crate::plan::OrphanPolicy::Keep,
        }
    }

    #[must_use]
    pub fn new(values: impl IntoIterator<Item = T>) -> Self {
        Self {
            inner: Many::new(values),
            orphan_policy: crate::plan::OrphanPolicy::Keep,
        }
    }

    #[must_use]
    pub fn empty() -> Self {
        Self::new(std::iter::empty())
    }

    #[must_use]
    pub fn is_bound(&self) -> bool {
        self.inner.is_bound()
    }

    #[doc(hidden)]
    pub fn __source_empty483(&self) -> Result<()> {
        self.inner.__source_empty483()
    }

    #[doc(hidden)]
    pub fn __graph_pending942(&self) -> Result<&[T]> {
        self.inner.__graph_pending942()
    }

    #[doc(hidden)]
    pub fn __into_pending(self) -> Result<Vec<T>> {
        self.inner.__into_pending()
    }

    #[doc(hidden)]
    #[doc(hidden)]
    pub fn __set_orphan_policy(&mut self, orphan_policy: crate::plan::OrphanPolicy) {
        self.orphan_policy = orphan_policy;
    }
}

impl<T: Object> OwnedMany<T> {
    #[doc(hidden)]
    pub fn __bind_speculative492<S: Object>(
        &mut self,
        reader: crate::SourceScopedRead488,
        source_id: u128,
        field: &'static str,
    ) {
        self.inner
            .__bind_speculative492::<S>(reader, source_id, field);
    }

    #[doc(hidden)]
    pub fn __bind_source_native470<S: Object>(
        &mut self,
        reader: crate::DetachedReadContext468,
        source_id: u128,
        field: &'static str,
    ) {
        self.inner
            .__bind_source_native470::<S>(reader, source_id, field);
    }

    pub fn query(&self) -> Result<crate::SourceObjectQuery471<T>> {
        self.inner.query()
    }

    pub fn where_<F, P>(&self, predicate: F) -> Result<crate::SourceObjectQuery471<T>>
    where
        F: FnOnce(&T::Proxy) -> P,
        P: crate::ObjectPredicate<T>,
    {
        self.inner.where_(predicate)
    }

    pub fn load(&self) -> Result<Vec<T>> {
        self.inner.load()
    }
    pub fn all(&self) -> Result<Vec<T>> {
        self.inner.all()
    }
    pub fn first_or_none(&self) -> Result<Option<T>> {
        self.inner.first_or_none()
    }
    pub fn one_or_none(&self) -> Result<Option<T>> {
        self.inner.one_or_none()
    }
    pub fn one(&self) -> Result<T> {
        self.inner.one()
    }
    pub fn count(&self) -> Result<usize> {
        self.inner.count()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectFieldRole {
    Value,
    Identity(crate::TypeId),
    Reference {
        target_type: crate::TypeId,
        target_relation: RelationId,
        target_identity_column: usize,
    },
    OptionalReference {
        target_type: crate::TypeId,
        target_relation: RelationId,
        target_identity_column: usize,
    },
}

impl ObjectFieldRole {
    #[must_use]
    pub const fn relationship_cardinality(self) -> Option<ObjectRelationshipCardinality> {
        match self {
            Self::Reference { .. } => Some(ObjectRelationshipCardinality::RequiredOne),
            Self::OptionalReference { .. } => Some(ObjectRelationshipCardinality::OptionalOne),
            Self::Value | Self::Identity(_) => None,
        }
    }
}

#[derive(Clone)]
pub struct ObjectManyFieldSchema {
    name: &'static str,
    target_type: crate::TypeId,
    target_relation: RelationId,
    relation: RelationId,
    source_equivalence: crate::EquivalenceId,
    target_equivalence: crate::EquivalenceId,
    source_live_equivalence: crate::EquivalenceId,
    target_live_equivalence: crate::EquivalenceId,
    ownership: Option<crate::plan::OrphanPolicy>,
    validate: fn() -> Result<()>,
}

impl std::fmt::Debug for ObjectManyFieldSchema {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ObjectManyFieldSchema")
            .field("name", &self.name)
            .field("target_type", &self.target_type)
            .field("target_relation", &self.target_relation)
            .field("relation", &self.relation)
            .field("ownership", &self.ownership)
            .finish_non_exhaustive()
    }
}

impl ObjectManyFieldSchema {
    #[must_use]
    pub fn inferred<S: Object, T: Object>(name: &'static str) -> Self {
        Self::new::<S, T>(name)
    }

    fn new<S: Object, T: Object>(name: &'static str) -> Self {
        Self {
            name,
            target_type: T::type_id(),
            target_relation: T::relation_id(),
            relation: __many_relation_id::<S>(name),
            source_equivalence: __identity_equivalence_id::<S>()
                .unwrap_or_else(|_| crate::EquivalenceId::new(0)),
            target_equivalence: __identity_equivalence_id::<T>()
                .unwrap_or_else(|_| crate::EquivalenceId::new(0)),
            source_live_equivalence: crate::EquivalenceId::new(__semantic_id(
                "cfmd.object.many-live-equivalence.v1",
                S::KEY,
                name,
            )),
            target_live_equivalence: crate::EquivalenceId::new(__semantic_id(
                "cfmd.object.many-live-target-equivalence.v1",
                S::KEY,
                name,
            )),
            ownership: None,
            validate: validate_many_field::<S, T>,
        }
    }

    #[must_use]
    pub fn owned<S: Object, T: Object>(
        name: &'static str,
        orphan_policy: crate::plan::OrphanPolicy,
    ) -> Self {
        let mut value = Self::new::<S, T>(name);
        value.ownership = Some(orphan_policy);
        value
    }

    #[must_use]
    pub const fn orphan_policy(&self) -> Option<crate::plan::OrphanPolicy> {
        self.ownership
    }

    #[must_use]
    pub const fn is_owned(&self) -> bool {
        self.ownership.is_some()
    }

    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    #[must_use]
    pub const fn target_type(&self) -> crate::TypeId {
        self.target_type
    }

    #[must_use]
    pub const fn target_relation(&self) -> RelationId {
        self.target_relation
    }

    /// Internal relation created by the object-schema compiler for this object relationship.
    #[must_use]
    pub const fn relation(&self) -> RelationId {
        self.relation
    }

    #[must_use]
    pub const fn cardinality(&self) -> ObjectRelationshipCardinality {
        ObjectRelationshipCardinality::Many
    }

    pub(crate) fn source_equivalence(&self) -> crate::EquivalenceId {
        self.source_equivalence
    }

    pub(crate) fn target_equivalence(&self) -> crate::EquivalenceId {
        self.target_equivalence
    }

    pub(crate) fn source_live_equivalence(&self) -> crate::EquivalenceId {
        self.source_live_equivalence
    }

    pub(crate) fn target_live_equivalence(&self) -> crate::EquivalenceId {
        self.target_live_equivalence
    }

    pub(crate) fn validate(&self) -> Result<()> {
        (self.validate)()
    }
}

#[must_use]
#[doc(hidden)]
pub fn __many_relation_id<S: Object>(name: &str) -> RelationId {
    RelationId::new(__semantic_id("cfmd.object.many-relation.v1", S::KEY, name))
}

#[doc(hidden)]
pub fn __identity_equivalence_id<E: Object>() -> Result<crate::EquivalenceId> {
    let field = E::fields()
        .into_iter()
        .find(|field| field.role() == ObjectFieldRole::Identity(E::type_id()))
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                format!("object relationship endpoint {} has no identity", E::KEY),
            )
        })?;
    Ok(crate::EquivalenceId::new(__semantic_id(
        "cfmd.object.field-equivalence.v1",
        E::KEY,
        field.semantic_name(),
    )))
}

fn validate_many_field<S: Object, T: Object>() -> Result<()> {
    __identity_equivalence_id::<S>()?;
    __identity_equivalence_id::<T>()?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectFieldSchema {
    name: &'static str,
    semantic_name: &'static str,
    ty: Type,
    equivalence: ObjectEquivalence,
    ordering: Option<PrimitiveOrdering>,
    role: ObjectFieldRole,
    rules: Vec<crate::FieldRule>,
}

impl ObjectFieldSchema {
    #[must_use]
    pub fn of<V: ObjectValue>(name: &'static str) -> Self {
        Self {
            name,
            semantic_name: name,
            ty: V::object_type(),
            equivalence: V::equivalence(),
            ordering: V::ordering(),
            role: V::role(),
            rules: Vec::new(),
        }
    }

    #[doc(hidden)]
    #[must_use]
    pub const fn __with_semantic_name(mut self, semantic_name: &'static str) -> Self {
        self.semantic_name = semantic_name;
        self
    }

    #[doc(hidden)]
    #[must_use]
    pub fn __with_rules(mut self, rules: Vec<crate::FieldRule>) -> Self {
        self.rules = rules;
        self
    }

    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Persisted semantic field name used to derive field/equivalence coordinates.
    /// It normally equals the Rust field name. A non-authoritative consumer may explicitly bind a
    /// different local spelling with `#[cfmd(bind = "persisted_name")]`; authoritative entities
    /// never carry compatibility metadata and schema evolution is expressed as a migration.
    #[must_use]
    pub const fn semantic_name(&self) -> &'static str {
        self.semantic_name
    }

    #[must_use]
    pub const fn ty(&self) -> &Type {
        &self.ty
    }

    #[must_use]
    pub const fn equivalence(&self) -> ObjectEquivalence {
        self.equivalence
    }
    #[must_use]
    pub const fn ordering(&self) -> Option<PrimitiveOrdering> {
        self.ordering
    }
    #[must_use]
    pub const fn role(&self) -> ObjectFieldRole {
        self.role
    }

    pub(crate) fn rules(&self) -> &[crate::FieldRule] {
        &self.rules
    }
}

/// Compile-time mapping between one Rust domain object and the universal CFMD relation protocol.
///
/// The textual key is the durable product identity. Numeric semantic identifiers are derived from
/// it deterministically and never need to appear in application code.
pub trait Object: RowCodec + Sized + 'static {
    type Proxy: Clone;

    const KEY: &'static str;

    /// Generated field descriptors are invariant for the lifetime of a typed collection.
    #[doc(hidden)]
    const __STATIC_READ_BINDING1076: bool = false;

    /// Identity type, relation and column must be invariant.
    #[doc(hidden)]
    const __STATIC_IDENTITY1076: bool = false;
    #[doc(hidden)]
    const __STATIC_DECLARATION1076: bool = false;

    fn fields() -> Vec<ObjectFieldSchema>;

    #[must_use]
    fn many_fields() -> Vec<ObjectManyFieldSchema> {
        Vec::new()
    }

    /// Source-native lifecycle admission: certify that all declared detached
    /// relationship fields contain no pending objects and are not snapshot-bound.
    /// Macro-generated implementations inspect the *explicit* Rust fields;
    /// row encoding alone cannot certify this because Many is stored in edges.
    #[doc(hidden)]
    fn __source_empty_relationships483(&self) -> Result<()> {
        if Self::many_fields().is_empty() {
            Ok(())
        } else {
            Err(Error::new(
                ErrorKind::InvalidPlan,
                "source lifecycle requires an explicit empty-relationship certificate",
            ))
        }
    }

    #[doc(hidden)]
    fn __reserve_source_graph942(&self, plan: &mut crate::SourcePlan479) -> Result<()> {
        plan.reserve_graph_birth942::<Self>(crate::Id::new(self.__identity_raw()?))
            .map(|_| ())
    }

    #[doc(hidden)]
    fn __stage_source_graph941(self, plan: &mut crate::SourcePlan479) -> Result<()> {
        plan.create_flat481(self).map(|_| ())
    }

    #[doc(hidden)]

    /// Binds decoded Ref/Many fields to exactly one immutable Physical/B1
    /// snapshot. Does not grant mutation or hold a durable writer.
    #[doc(hidden)]
    fn __bind_source_relations470(
        &mut self,
        _reader: &crate::DetachedReadContext468,
    ) -> Result<()> {
        Ok(())
    }

    /// Bind all explicit relationships lazily to the same staged Physical view.
    #[doc(hidden)]
    fn __bind_speculative_relations492(
        &mut self,
        _reader: &crate::SourceScopedRead488,
    ) -> Result<()> {
        Ok(())
    }

    #[doc(hidden)]
    fn __identity_raw(&self) -> Result<u128> {
        Err(Error::new(
            ErrorKind::InvalidSchema,
            format!(
                "object {} does not expose a generated identity accessor",
                Self::KEY
            ),
        ))
    }

    #[doc(hidden)]
    #[doc(hidden)]
    #[doc(hidden)]

    fn proxy(relation: Relation<Self>) -> Self::Proxy;

    /// Builds one deterministic object predicate from generated typed field coordinates.
    ///
    /// The closure is executed only while constructing the schema/intent expression. It does not
    /// become a runtime validator or persisted callback; generated fields lower immediately into
    /// the same stable `SemanticRuleExpr` vocabulary used by the kernel.
    #[must_use]
    fn rule<F>(build: F) -> SemanticRuleExpr
    where
        F: FnOnce(&Self::Proxy) -> SemanticRuleExpr,
    {
        let relation = symbolic_relation::<Self>();
        let proxy = Self::proxy(relation);
        build(&proxy)
    }

    #[must_use]
    fn type_id() -> crate::TypeId {
        crate::TypeId::new(__semantic_id("cfmd.object.type.v1", Self::KEY, "type"))
    }

    #[must_use]
    fn identity_column() -> Option<usize> {
        Self::fields()
            .iter()
            .position(|field| field.role() == ObjectFieldRole::Identity(Self::type_id()))
    }

    #[must_use]
    fn relation_id() -> RelationId {
        RelationId::new(__semantic_id(
            "cfmd.object.relation.v1",
            Self::KEY,
            "relation",
        ))
    }

    #[doc(hidden)]
    #[must_use]
    fn __field_id(semantic_name: &str) -> crate::FieldId {
        crate::FieldId::new(__semantic_id(
            "cfmd.object.kernel-field.v1",
            Self::KEY,
            semantic_name,
        ))
    }
}

/// Typed object-field coordinate for deterministic semantic-rule construction.
///
/// This is a frontend-only handle. It carries the stable persisted field/column identities and
/// lowers immediately into `RuleValueExpr` / `ModelRuleExpr`; it is never persisted as a separate
/// rule representation.
#[derive(Debug, PartialEq, Eq)]
pub struct ObjectRuleField<E: Object, V: ObjectValue> {
    field: crate::FieldId,
    column: RelationColumnId,
    equivalence: crate::EquivalenceId,
    ordering: Option<crate::OrderingId>,
    marker: PhantomData<fn() -> (E, V)>,
}

impl<E: Object, V: ObjectValue> Copy for ObjectRuleField<E, V> {}

impl<E: Object, V: ObjectValue> Clone for ObjectRuleField<E, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E: Object, V: ObjectValue> ObjectRuleField<E, V> {
    fn from_field(field: Field<E, V>) -> Self {
        assert_eq!(
            field.relation_id(),
            E::relation_id(),
            "CFMD object rule fields must originate from the object's generated relation"
        );
        let fields = E::fields();
        let schema = fields
            .get(field.column())
            .expect("generated CFMD object rule field must exist in its descriptor");
        let raw = __semantic_id(
            "cfmd.object.kernel-field.v1",
            E::KEY,
            schema.semantic_name(),
        );
        Self {
            field: crate::FieldId::new(raw),
            column: RelationColumnId::new(raw),
            equivalence: crate::EquivalenceId::new(__semantic_id(
                "cfmd.object.field-equivalence.v1",
                E::KEY,
                schema.semantic_name(),
            )),
            ordering: schema.ordering().map(|_| {
                crate::OrderingId::new(__semantic_id(
                    "cfmd.object.field-ordering.v1",
                    E::KEY,
                    schema.semantic_name(),
                ))
            }),
            marker: PhantomData,
        }
    }

    #[must_use]
    pub(crate) const fn relation_column_id(self) -> RelationColumnId {
        self.column
    }

    #[must_use]
    pub(crate) fn ordering_id(self) -> crate::OrderingId
    where
        V: OrderedObjectValue,
    {
        self.ordering.expect(
            "OrderedObjectValue must expose a canonical ordering in its object field descriptor",
        )
    }
    /// Compares two fields through the declared CFMD equivalence semantics of the left field.
    #[must_use]
    pub fn equivalent_to(self, other: Self) -> SemanticRuleExpr {
        SemanticRuleExpr::Equivalent {
            left: RuleValueExpr::Field(self.field),
            right: RuleValueExpr::Field(other.field),
            equivalence: self.equivalence,
        }
    }

    /// Negated semantic equivalence; this is not host-language `PartialEq`.
    #[must_use]
    pub fn not_equivalent_to(self, other: Self) -> SemanticRuleExpr {
        self.equivalent_to(other).negate()
    }
}

impl<E: Object, V: ObjectValue> Field<E, V> {
    /// Converts a generated typed query field into its deterministic semantic-rule coordinate.
    #[must_use]
    pub fn rule(self) -> ObjectRuleField<E, V> {
        ObjectRuleField::from_field(self)
    }
}

impl<E: Object, V: OrderedObjectValue> ObjectRuleField<E, V> {
    fn ordered_against(
        self,
        other: Self,
        comparison: crate::RuleOrderComparison,
    ) -> SemanticRuleExpr {
        let ordering = self.ordering.expect(
            "OrderedObjectValue must expose a canonical ordering in its object field descriptor",
        );
        SemanticRuleExpr::Ordered {
            left: RuleValueExpr::Field(self.field),
            right: RuleValueExpr::Field(other.field),
            ordering,
            comparison,
        }
    }

    #[must_use]
    pub fn less_than_field(self, other: Self) -> SemanticRuleExpr {
        self.ordered_against(other, crate::RuleOrderComparison::Less)
    }

    #[must_use]
    pub fn less_than_or_equal_field(self, other: Self) -> SemanticRuleExpr {
        self.ordered_against(other, crate::RuleOrderComparison::LessOrEqual)
    }

    #[must_use]
    pub fn greater_than_field(self, other: Self) -> SemanticRuleExpr {
        self.ordered_against(other, crate::RuleOrderComparison::Greater)
    }

    #[must_use]
    pub fn greater_than_or_equal_field(self, other: Self) -> SemanticRuleExpr {
        self.ordered_against(other, crate::RuleOrderComparison::GreaterOrEqual)
    }
}

impl<E: Object> ObjectRuleField<E, i64> {
    #[must_use]
    pub fn range(self, min: Option<i64>, max: Option<i64>) -> SemanticRuleExpr {
        SemanticRuleExpr::I64Range {
            value: RuleValueExpr::Field(self.field),
            min,
            max,
        }
    }
}

impl<E: Object> ObjectRuleField<E, String> {
    #[must_use]
    pub fn length(self, min: usize, max: Option<usize>) -> SemanticRuleExpr {
        SemanticRuleExpr::TextLength {
            value: RuleValueExpr::Field(self.field),
            min,
            max,
        }
    }

    #[must_use]
    pub fn one_of<I, S>(self, allowed: I) -> SemanticRuleExpr
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        SemanticRuleExpr::TextOneOf {
            value: RuleValueExpr::Field(self.field),
            allowed: allowed.into_iter().map(Into::into).collect::<BTreeSet<_>>(),
        }
    }

    #[must_use]
    pub fn matches(self, pattern: TextPattern) -> SemanticRuleExpr {
        SemanticRuleExpr::TextMatches {
            value: RuleValueExpr::Field(self.field),
            pattern,
        }
    }
}

impl SchemaBuilder {
    /// Adds one object-row invariant using generated typed field coordinates.
    ///
    /// Objects are persisted as semantic relations, so this lowers to the existing database-wide
    /// the exact selected-count model-rule authority rather than to the separate kernel entity-field rule
    /// subsystem used by model/lifecycle entities.
    #[must_use]
    pub fn object_rule<E, F>(self, build: F) -> Self
    where
        E: Object,
        F: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        self.model_rule(crate::ModelRuleExpr::object_all::<E, F>(build))
    }
}

impl crate::ModelRuleExpr {
    #[must_use]
    pub fn object_group_exact_count_where_range<E, G, K, P>(
        group: K,
        predicate: P,
        min: u64,
        max: Option<u64>,
    ) -> Self
    where
        E: Object,
        G: GroupKey<E>,
        K: FnOnce(&E::Proxy) -> G,
        P: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation.clone());
        let group = group(&proxy);
        assert!(
            group.belongs_to(E::relation_id()),
            "CFMD grouped model-rule key must belong to the object's generated relation"
        );
        let fields = E::fields();
        let group_columns = group
            .columns()
            .into_iter()
            .map(|ordinal| {
                let field = fields
                    .get(ordinal)
                    .expect("generated CFMD grouped rule field must exist in its descriptor");
                crate::RelationColumnId::new(__semantic_id(
                    "cfmd.object.kernel-field.v1",
                    E::KEY,
                    field.semantic_name(),
                ))
            })
            .collect();
        Self::RelationGroupedExactCountRange {
            relation: E::relation_id(),
            group_columns,
            group_equivalences: group.equivalences(),
            predicate: E::rule(predicate),
            min,
            max,
        }
    }

    #[must_use]
    pub fn object_group_exact_f64_sum_where_range<E, G, K, S, P>(
        group: K,
        select: S,
        predicate: P,
        min: Option<crate::FiniteF64>,
        max: Option<crate::FiniteF64>,
    ) -> Self
    where
        E: Object,
        G: GroupKey<E>,
        K: FnOnce(&E::Proxy) -> G,
        S: FnOnce(&E::Proxy) -> Field<E, f64>,
        P: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let group = group(&proxy);
        assert!(
            group.belongs_to(E::relation_id()),
            "CFMD grouped model-rule key must belong to the object's generated relation"
        );
        let fields = E::fields();
        let group_columns = group
            .columns()
            .into_iter()
            .map(|ordinal| {
                let field = fields
                    .get(ordinal)
                    .expect("generated CFMD grouped rule field must exist in its descriptor");
                crate::RelationColumnId::new(__semantic_id(
                    "cfmd.object.kernel-field.v1",
                    E::KEY,
                    field.semantic_name(),
                ))
            })
            .collect();
        let column = select(&proxy).rule().relation_column_id();
        Self::RelationGroupedExactF64SumRange {
            relation: E::relation_id(),
            group_columns,
            group_equivalences: group.equivalences(),
            column,
            predicate: E::rule(predicate),
            min,
            max,
        }
    }

    #[must_use]
    pub fn object_group_exact_order_statistic_range<E, G, V, K, S, P>(
        group: K,
        select: S,
        predicate: P,
        selector: crate::OrderedStatisticSelector,
        min: Option<V>,
        max: Option<V>,
    ) -> Self
    where
        E: Object,
        G: GroupKey<E>,
        V: OrderedObjectValue,
        K: FnOnce(&E::Proxy) -> G,
        S: FnOnce(&E::Proxy) -> Field<E, V>,
        P: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let group = group(&proxy);
        assert!(
            group.belongs_to(E::relation_id()),
            "CFMD grouped model-rule key must belong to the object's generated relation"
        );
        let fields = E::fields();
        let group_columns = group
            .columns()
            .into_iter()
            .map(|ordinal| {
                let field = fields
                    .get(ordinal)
                    .expect("generated CFMD grouped rule field must exist in its descriptor");
                crate::RelationColumnId::new(__semantic_id(
                    "cfmd.object.kernel-field.v1",
                    E::KEY,
                    field.semantic_name(),
                ))
            })
            .collect();
        let field = select(&proxy).rule();
        Self::RelationGroupedExactOrderedStatisticRange {
            relation: E::relation_id(),
            group_columns,
            group_equivalences: group.equivalences(),
            measure: crate::ExactAggregateMeasureExpr::OrderedStatistic {
                relation: E::relation_id(),
                column: field.relation_column_id(),
                predicate: E::rule(predicate),
                ordering: field.ordering_id(),
                selector,
            },
            min: min.map(OrderedObjectValue::__into_ordered_statistic_bound),
            max: max.map(OrderedObjectValue::__into_ordered_statistic_bound),
        }
    }

    #[must_use]
    pub fn object_group_exact_count_compare<E, G, K, LP, RP>(
        group: K,
        left: LP,
        comparison: crate::RuleOrderComparison,
        right: RP,
    ) -> Self
    where
        E: Object,
        G: GroupKey<E>,
        K: FnOnce(&E::Proxy) -> G,
        LP: FnOnce(&E::Proxy) -> SemanticRuleExpr,
        RP: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let group = group(&proxy);
        assert!(
            group.belongs_to(E::relation_id()),
            "CFMD grouped model-rule key must belong to the object's generated relation"
        );
        let fields = E::fields();
        let group_columns = group
            .columns()
            .into_iter()
            .map(|ordinal| {
                let field = fields
                    .get(ordinal)
                    .expect("generated CFMD grouped rule field must exist in its descriptor");
                crate::RelationColumnId::new(__semantic_id(
                    "cfmd.object.kernel-field.v1",
                    E::KEY,
                    field.semantic_name(),
                ))
            })
            .collect();
        Self::RelationGroupedExactAggregateCompare {
            relation: E::relation_id(),
            group_columns,
            group_equivalences: group.equivalences(),
            left: crate::ExactAggregateMeasureExpr::Count {
                relation: E::relation_id(),
                predicate: E::rule(left),
            },
            right: crate::ExactAggregateMeasureExpr::Count {
                relation: E::relation_id(),
                predicate: E::rule(right),
            },
            comparison,
        }
    }

    #[must_use]
    pub fn object_group_exact_f64_sum_compare<E, G, K, LS, LP, RS, RP>(
        group: K,
        left_select: LS,
        left_predicate: LP,
        comparison: crate::RuleOrderComparison,
        right_select: RS,
        right_predicate: RP,
    ) -> Self
    where
        E: Object,
        G: GroupKey<E>,
        K: FnOnce(&E::Proxy) -> G,
        LS: FnOnce(&E::Proxy) -> Field<E, f64>,
        LP: FnOnce(&E::Proxy) -> SemanticRuleExpr,
        RS: FnOnce(&E::Proxy) -> Field<E, f64>,
        RP: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let group = group(&proxy);
        assert!(
            group.belongs_to(E::relation_id()),
            "CFMD grouped model-rule key must belong to the object's generated relation"
        );
        let fields = E::fields();
        let group_columns = group
            .columns()
            .into_iter()
            .map(|ordinal| {
                let field = fields
                    .get(ordinal)
                    .expect("generated CFMD grouped rule field must exist in its descriptor");
                crate::RelationColumnId::new(__semantic_id(
                    "cfmd.object.kernel-field.v1",
                    E::KEY,
                    field.semantic_name(),
                ))
            })
            .collect();
        let left_column = left_select(&proxy).rule().relation_column_id();
        let right_column = right_select(&proxy).rule().relation_column_id();
        Self::RelationGroupedExactAggregateCompare {
            relation: E::relation_id(),
            group_columns,
            group_equivalences: group.equivalences(),
            left: crate::ExactAggregateMeasureExpr::F64Sum {
                relation: E::relation_id(),
                column: left_column,
                predicate: E::rule(left_predicate),
            },
            right: crate::ExactAggregateMeasureExpr::F64Sum {
                relation: E::relation_id(),
                column: right_column,
                predicate: E::rule(right_predicate),
            },
            comparison,
        }
    }

    #[must_use]
    pub fn object_exact_count_where_range<E, F>(build: F, min: u64, max: Option<u64>) -> Self
    where
        E: Object,
        F: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        Self::RelationExactCountRange {
            relation: E::relation_id(),
            predicate: E::rule(build),
            min,
            max,
        }
    }

    #[must_use]
    pub fn object_cardinality<E: Object>(min: u64, max: Option<u64>) -> Self {
        Self::RelationExactCountRange {
            relation: E::relation_id(),
            predicate: SemanticRuleExpr::True,
            min,
            max,
        }
    }

    #[must_use]
    pub fn object_exists<E, F>(build: F) -> Self
    where
        E: Object,
        F: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        Self::object_exact_count_where_range::<E, F>(build, 1, None)
    }

    #[must_use]
    pub fn object_all<E, F>(build: F) -> Self
    where
        E: Object,
        F: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        let predicate = E::rule(build).negate();
        Self::RelationExactCountRange {
            relation: E::relation_id(),
            predicate,
            min: 0,
            max: Some(0),
        }
    }

    #[must_use]
    pub fn object_exact_f64_sum_range<E, F>(
        select: F,
        min: Option<crate::FiniteF64>,
        max: Option<crate::FiniteF64>,
    ) -> Self
    where
        E: Object,
        F: FnOnce(&E::Proxy) -> Field<E, f64>,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let column = select(&proxy).rule().relation_column_id();
        Self::RelationExactF64SumRange {
            relation: E::relation_id(),
            column,
            predicate: SemanticRuleExpr::True,
            min,
            max,
        }
    }

    #[must_use]
    pub fn object_exact_f64_sum_where_range<E, S, P>(
        select: S,
        predicate: P,
        min: Option<crate::FiniteF64>,
        max: Option<crate::FiniteF64>,
    ) -> Self
    where
        E: Object,
        S: FnOnce(&E::Proxy) -> Field<E, f64>,
        P: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let column = select(&proxy).rule().relation_column_id();
        Self::RelationExactF64SumRange {
            relation: E::relation_id(),
            column,
            predicate: E::rule(predicate),
            min,
            max,
        }
    }

    #[must_use]
    pub fn object_exact_count_compare<L, R, LF, RF>(
        left: LF,
        comparison: crate::RuleOrderComparison,
        right: RF,
    ) -> Self
    where
        L: Object,
        R: Object,
        LF: FnOnce(&L::Proxy) -> SemanticRuleExpr,
        RF: FnOnce(&R::Proxy) -> SemanticRuleExpr,
    {
        Self::ExactAggregateCompare {
            left: crate::ExactAggregateMeasureExpr::Count {
                relation: L::relation_id(),
                predicate: L::rule(left),
            },
            right: crate::ExactAggregateMeasureExpr::Count {
                relation: R::relation_id(),
                predicate: R::rule(right),
            },
            comparison,
        }
    }

    #[must_use]
    pub fn object_exact_f64_sum_compare<L, R, LS, LP, RS, RP>(
        left_select: LS,
        left_predicate: LP,
        comparison: crate::RuleOrderComparison,
        right_select: RS,
        right_predicate: RP,
    ) -> Self
    where
        L: Object,
        R: Object,
        LS: FnOnce(&L::Proxy) -> Field<L, f64>,
        LP: FnOnce(&L::Proxy) -> SemanticRuleExpr,
        RS: FnOnce(&R::Proxy) -> Field<R, f64>,
        RP: FnOnce(&R::Proxy) -> SemanticRuleExpr,
    {
        let left_relation = symbolic_relation::<L>();
        let left_proxy = L::proxy(left_relation);
        let left_column = left_select(&left_proxy).rule().relation_column_id();
        let right_relation = symbolic_relation::<R>();
        let right_proxy = R::proxy(right_relation);
        let right_column = right_select(&right_proxy).rule().relation_column_id();
        Self::ExactAggregateCompare {
            left: crate::ExactAggregateMeasureExpr::F64Sum {
                relation: L::relation_id(),
                column: left_column,
                predicate: L::rule(left_predicate),
            },
            right: crate::ExactAggregateMeasureExpr::F64Sum {
                relation: R::relation_id(),
                column: right_column,
                predicate: R::rule(right_predicate),
            },
            comparison,
        }
    }

    #[must_use]
    pub fn object_exact_order_statistic_compare<L, R, V, LS, LP, RS, RP>(
        left_select: LS,
        left_predicate: LP,
        left_selector: crate::OrderedStatisticSelector,
        comparison: crate::RuleOrderComparison,
        right_select: RS,
        right_predicate: RP,
        right_selector: crate::OrderedStatisticSelector,
    ) -> Self
    where
        L: Object,
        R: Object,
        V: OrderedObjectValue,
        LS: FnOnce(&L::Proxy) -> Field<L, V>,
        LP: FnOnce(&L::Proxy) -> SemanticRuleExpr,
        RS: FnOnce(&R::Proxy) -> Field<R, V>,
        RP: FnOnce(&R::Proxy) -> SemanticRuleExpr,
    {
        let left_relation = symbolic_relation::<L>();
        let left_proxy = L::proxy(left_relation);
        let left_rule = left_select(&left_proxy).rule();
        let ordering = left_rule.ordering_id();
        let right_relation = symbolic_relation::<R>();
        let right_proxy = R::proxy(right_relation);
        let right_rule = right_select(&right_proxy).rule();
        Self::ExactAggregateCompare {
            left: crate::ExactAggregateMeasureExpr::OrderedStatistic {
                relation: L::relation_id(),
                column: left_rule.relation_column_id(),
                predicate: L::rule(left_predicate),
                ordering,
                selector: left_selector,
            },
            right: crate::ExactAggregateMeasureExpr::OrderedStatistic {
                relation: R::relation_id(),
                column: right_rule.relation_column_id(),
                predicate: R::rule(right_predicate),
                ordering,
                selector: right_selector,
            },
            comparison,
        }
    }

    #[must_use]
    pub fn object_exact_order_statistic_range<E, V, S, P>(
        select: S,
        predicate: P,
        selector: crate::OrderedStatisticSelector,
        min: Option<V>,
        max: Option<V>,
    ) -> Self
    where
        E: Object,
        V: OrderedObjectValue,
        S: FnOnce(&E::Proxy) -> Field<E, V>,
        P: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let field = select(&proxy).rule();
        Self::ExactOrderedStatisticRange {
            measure: crate::ExactAggregateMeasureExpr::OrderedStatistic {
                relation: E::relation_id(),
                column: field.relation_column_id(),
                predicate: E::rule(predicate),
                ordering: field.ordering_id(),
                selector,
            },
            min: min.map(OrderedObjectValue::__into_ordered_statistic_bound),
            max: max.map(OrderedObjectValue::__into_ordered_statistic_bound),
        }
    }

    #[must_use]
    pub fn object_exact_extremum_range<E, V, S, P>(
        select: S,
        predicate: P,
        kind: crate::OrderedExtremumKind,
        min: Option<V>,
        max: Option<V>,
    ) -> Self
    where
        E: Object,
        V: OrderedObjectValue,
        S: FnOnce(&E::Proxy) -> Field<E, V>,
        P: FnOnce(&E::Proxy) -> SemanticRuleExpr,
    {
        Self::object_exact_order_statistic_range::<E, V, _, _>(
            select,
            predicate,
            match kind {
                crate::OrderedExtremumKind::Min => crate::OrderedStatisticSelector::FromStart(0),
                crate::OrderedExtremumKind::Max => crate::OrderedStatisticSelector::FromEnd(0),
            },
            min,
            max,
        )
    }

    #[must_use]
    pub fn object_exact_extremum_compare<L, R, V, LS, LP, RS, RP>(
        left_select: LS,
        left_predicate: LP,
        left_kind: crate::OrderedExtremumKind,
        comparison: crate::RuleOrderComparison,
        right_select: RS,
        right_predicate: RP,
        right_kind: crate::OrderedExtremumKind,
    ) -> Self
    where
        L: Object,
        R: Object,
        V: OrderedObjectValue,
        LS: FnOnce(&L::Proxy) -> Field<L, V>,
        LP: FnOnce(&L::Proxy) -> SemanticRuleExpr,
        RS: FnOnce(&R::Proxy) -> Field<R, V>,
        RP: FnOnce(&R::Proxy) -> SemanticRuleExpr,
    {
        Self::object_exact_order_statistic_compare::<L, R, V, _, _, _, _>(
            left_select,
            left_predicate,
            match left_kind {
                crate::OrderedExtremumKind::Min => crate::OrderedStatisticSelector::FromStart(0),
                crate::OrderedExtremumKind::Max => crate::OrderedStatisticSelector::FromEnd(0),
            },
            comparison,
            right_select,
            right_predicate,
            match right_kind {
                crate::OrderedExtremumKind::Min => crate::OrderedStatisticSelector::FromStart(0),
                crate::OrderedExtremumKind::Max => crate::OrderedStatisticSelector::FromEnd(0),
            },
        )
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep complete object schema registration case analysis together."
)]
pub(crate) fn register_object<E: Object>(mut builder: SchemaBuilder) -> SchemaBuilder {
    let fields = E::fields();
    let (registered, types, equivalences) = register_object_field_semantics::<E>(builder, &fields);
    builder = registered;
    for (column, field) in fields.iter().enumerate() {
        for rule in field.rules() {
            builder = builder.__relation_column_rule(E::relation_id(), column, rule.clone());
        }
    }
    let object_columns = fields
        .iter()
        .zip(types)
        .map(|(field, ty)| {
            (
                crate::RelationColumnId::new(__semantic_id(
                    "cfmd.object.kernel-field.v1",
                    E::KEY,
                    field.semantic_name(),
                )),
                ty,
            )
        })
        .collect::<Vec<_>>();
    builder = builder
        .relation(crate::RelationSchema::set_with_column_ids(
            E::relation_id(),
            object_columns,
            equivalences,
        ))
        .__entity_type(E::type_id());
    if let Some(identity) = E::identity_column() {
        builder = builder.__object(E::relation_id(), E::type_id(), identity);
    }
    for field in &fields {
        if matches!(
            field.role(),
            ObjectFieldRole::Reference { .. } | ObjectFieldRole::OptionalReference { .. }
        ) {
            let (ObjectFieldRole::Reference {
                target_relation,
                target_type,
                ..
            }
            | ObjectFieldRole::OptionalReference {
                target_relation,
                target_type,
                ..
            }) = field.role()
            else {
                unreachable!("reference-role guard keeps only reference fields")
            };
            builder = builder.__require_relation(
                target_relation,
                format!(
                    "object reference {}.{} requires target object type {} to be part of this schema",
                    E::KEY,
                    field.name(),
                    target_type.raw(),
                ),
            );
            let kernel_type = match field.role() {
                ObjectFieldRole::Reference { target_type, .. } => {
                    Type::Scalar(crate::ScalarType::LiveEntityRef(target_type))
                }
                ObjectFieldRole::OptionalReference { target_type, .. } => Type::Option(Box::new(
                    Type::Scalar(crate::ScalarType::LiveEntityRef(target_type)),
                )),
                _ => unreachable!("only reference fields are mirrored into kernel entity fields"),
            };
            builder = builder.__entity_field(
                crate::FieldId::new(__semantic_id(
                    "cfmd.object.kernel-field.v1",
                    E::KEY,
                    field.semantic_name(),
                )),
                E::type_id(),
                kernel_type,
            );
        }
    }
    for many in E::many_fields() {
        if let Err(error) = many.validate() {
            builder = builder.__invalid_schema(error.to_string());
        }
        builder = builder
            .equivalence(
                many.source_live_equivalence(),
                PrimitiveEquivalence::LiveEntityIdExact(E::type_id()),
            )
            .equivalence(
                many.target_live_equivalence(),
                PrimitiveEquivalence::LiveEntityIdExact(many.target_type()),
            )
            .relation(crate::RelationSchema::set_with_column_ids(
                many.relation(),
                vec![
                    (
                        crate::RelationColumnId::new(__semantic_id(
                            "cfmd.object.many-column.v1",
                            E::KEY,
                            &format!("{}:source-historical", many.name()),
                        )),
                        Type::Scalar(crate::ScalarType::HistoricalEntityRef(E::type_id())),
                    ),
                    (
                        crate::RelationColumnId::new(__semantic_id(
                            "cfmd.object.many-column.v1",
                            E::KEY,
                            &format!("{}:target-historical", many.name()),
                        )),
                        Type::Scalar(crate::ScalarType::HistoricalEntityRef(many.target_type())),
                    ),
                    (
                        crate::RelationColumnId::new(__semantic_id(
                            "cfmd.object.many-column.v1",
                            E::KEY,
                            &format!("{}:source-live", many.name()),
                        )),
                        Type::Scalar(crate::ScalarType::LiveEntityRef(E::type_id())),
                    ),
                    (
                        crate::RelationColumnId::new(__semantic_id(
                            "cfmd.object.many-column.v1",
                            E::KEY,
                            &format!("{}:target-live", many.name()),
                        )),
                        Type::Scalar(crate::ScalarType::LiveEntityRef(many.target_type())),
                    ),
                ],
                vec![
                    many.source_equivalence(),
                    many.target_equivalence(),
                    many.source_live_equivalence(),
                    many.target_live_equivalence(),
                ],
            ));
        builder = builder.__require_relation(
            many.target_relation(),
            format!(
                "object relationship {}.{} requires target object relation {} to be registered",
                E::KEY,
                many.name(),
                many.target_relation().raw()
            ),
        );
        if let Some(orphan_policy) = many.orphan_policy() {
            builder = builder.__owned_relationship(
                many.relation(),
                many.target_relation(),
                crate::RelationColumnId::new(__semantic_id(
                    "cfmd.object.many-column.v1",
                    E::KEY,
                    &format!("{}:target-historical", many.name()),
                )),
                orphan_policy,
            );
        }
    }
    builder
}

fn register_object_field_semantics<E: Object>(
    mut builder: SchemaBuilder,
    fields: &[ObjectFieldSchema],
) -> (SchemaBuilder, Vec<Type>, Vec<crate::EquivalenceId>) {
    let mut types = Vec::with_capacity(fields.len());
    let mut equivalences = Vec::with_capacity(fields.len());
    for field in fields {
        let id = crate::EquivalenceId::new(__semantic_id(
            "cfmd.object.field-equivalence.v1",
            E::KEY,
            field.semantic_name(),
        ));
        builder = match field.equivalence() {
            ObjectEquivalence::Primitive(module) => builder.equivalence(id, module),
            ObjectEquivalence::OptionOf(inner_module) => {
                let inner = crate::EquivalenceId::new(__semantic_id(
                    "cfmd.object.field-equivalence-inner.v1",
                    E::KEY,
                    field.semantic_name(),
                ));
                builder
                    .equivalence(inner, inner_module)
                    .structural_equivalence(id, crate::StructuralEquivalence::Option { inner })
            }
        };
        if let Some(ordering) = field.ordering() {
            builder = builder.ordering(
                crate::OrderingId::new(__semantic_id(
                    "cfmd.object.field-ordering.v1",
                    E::KEY,
                    field.semantic_name(),
                )),
                ordering,
            );
        }
        equivalences.push(id);
        types.push(field.ty().clone());
    }
    (builder, types, equivalences)
}

#[doc(hidden)]
#[doc(hidden)]
#[doc(hidden)]

pub(crate) fn object_contract<E: Object>() -> Result<Option<crate::plan::ObjectContract>> {
    let fields = E::fields();
    let identity_column = E::identity_column();
    let has_references = fields.iter().any(|field| {
        matches!(
            field.role(),
            ObjectFieldRole::Reference { .. } | ObjectFieldRole::OptionalReference { .. }
        )
    });
    let Some(identity_column) = identity_column else {
        if has_references {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                format!(
                    "object {} declares references but has no identity field",
                    E::KEY
                ),
            ));
        }
        return Ok(None);
    };
    let mut references = Vec::new();
    for (column, field) in fields.iter().enumerate() {
        match field.role() {
            ObjectFieldRole::Reference { target_type, .. } => {
                references.push(crate::plan::ReferenceContract {
                    column,
                    field: crate::FieldId::new(__semantic_id(
                        "cfmd.object.kernel-field.v1",
                        E::KEY,
                        field.semantic_name(),
                    )),
                    target_type,
                    optional: false,
                });
            }
            ObjectFieldRole::OptionalReference { target_type, .. } => {
                references.push(crate::plan::ReferenceContract {
                    column,
                    field: crate::FieldId::new(__semantic_id(
                        "cfmd.object.kernel-field.v1",
                        E::KEY,
                        field.semantic_name(),
                    )),
                    target_type,
                    optional: true,
                });
            }
            _ => {}
        }
    }
    Ok(Some(crate::plan::ObjectContract {
        relation: E::relation_id(),
        entity_type: E::type_id(),
        identity_column,
        identity_type: E::type_id(),
        references,
    }))
}

pub(crate) fn symbolic_relation<E: Object>() -> Relation<E> {
    let fields = E::fields();
    let columns = fields.iter().map(|field| field.ty().clone()).collect();
    let equivalences = fields
        .iter()
        .map(|field| {
            crate::EquivalenceId::new(__semantic_id(
                "cfmd.object.field-equivalence.v1",
                E::KEY,
                field.semantic_name(),
            ))
        })
        .collect();
    Relation::from_parts(E::relation_id(), columns, equivalences)
}

/// Symbolic object proxy used only while constructing a query expression.
#[derive(Debug, Clone)]
pub struct ObjectProxy<E: Object> {
    relation: Relation<E>,
}

impl<E: Object> ObjectProxy<E> {
    #[doc(hidden)]
    #[must_use]
    pub fn __new(relation: Relation<E>) -> Self {
        Self { relation }
    }

    #[doc(hidden)]
    #[must_use]
    pub fn __field<V: ObjectValue>(&self, name: &str) -> Field<E, V> {
        let column = E::fields()
            .iter()
            .position(|field| field.name() == name)
            .expect("generated CFMD object field must exist in its descriptor");
        let equivalence = self
            .relation
            .equivalence_at(column)
            .expect("validated CFMD object field has equivalence semantics");
        let ordering = E::fields()[column].ordering().map(|_| {
            crate::OrderingId::new(__semantic_id(
                "cfmd.object.field-ordering.v1",
                E::KEY,
                E::fields()[column].semantic_name(),
            ))
        });
        Field::__from_semantics(self.relation.id(), column, equivalence, ordering)
    }

    #[doc(hidden)]
    #[must_use]
    pub fn __ref<T: Object>(&self, name: &str) -> crate::RefField<E, T> {
        let column = E::fields()
            .iter()
            .position(|field| field.name() == name)
            .expect("generated CFMD object reference must exist in its descriptor");
        let equivalence = self
            .relation
            .equivalence_at(column)
            .expect("validated object reference has equivalence semantics");
        crate::RefField::new(&self.relation, column, equivalence)
    }

    #[doc(hidden)]
    #[must_use]
    pub fn __ref_rule<T: Object>(&self, name: &str) -> ObjectRuleField<E, crate::Ref<T>> {
        self.__field::<crate::Ref<T>>(name).rule()
    }

    #[doc(hidden)]
    #[must_use]
    pub fn __optional_ref<T: Object>(&self, name: &str) -> crate::OptionalRefField<E, T> {
        let column = E::fields()
            .iter()
            .position(|field| field.name() == name)
            .expect("generated CFMD optional reference must exist in its descriptor");
        let equivalence = self
            .relation
            .equivalence_at(column)
            .expect("validated object optional reference has equivalence semantics");
        crate::OptionalRefField::new(&self.relation, column, equivalence)
    }

    #[doc(hidden)]
    #[must_use]
    pub fn __optional_ref_rule<T: Object>(
        &self,
        name: &str,
    ) -> ObjectRuleField<E, Option<crate::Ref<T>>> {
        self.__field::<Option<crate::Ref<T>>>(name).rule()
    }

    #[doc(hidden)]
    #[must_use]
    pub fn __many<T: Object>(&self, name: &str) -> crate::ManyField<E, T> {
        crate::ManyField::new(&self.relation, name)
    }
}

pub(crate) fn decode_group_count_row<E: Object, G: GroupKey<E>>(
    row: &crate::Row,
) -> Result<(G::Output, usize)> {
    let Some((count, key)) = row.split_last() else {
        return Err(Error::new(
            ErrorKind::InvariantViolation,
            "group count aggregate returned an invalid row shape",
        ));
    };
    let Value::I64(count) = count else {
        return Err(Error::new(
            ErrorKind::InvariantViolation,
            "group count aggregate returned an invalid result value",
        ));
    };
    let count = usize::try_from(*count).map_err(|_| {
        Error::new(
            ErrorKind::InvariantViolation,
            "group count cannot be represented as usize",
        )
    })?;
    Ok((G::decode(key)?, count))
}

pub(crate) fn decode_group_sum_row<E: Object, G: GroupKey<E>>(
    row: &crate::Row,
) -> Result<(G::Output, f64)> {
    let Some((sum, key)) = row.split_last() else {
        return Err(Error::new(
            ErrorKind::InvariantViolation,
            "group exact-f64 sum returned an invalid row shape",
        ));
    };
    let Value::F64Bits(bits) = sum else {
        return Err(Error::new(
            ErrorKind::InvariantViolation,
            "group exact-f64 sum returned an invalid result value",
        ));
    };
    Ok((G::decode(key)?, f64::from_bits(*bits)))
}

#[doc(hidden)]
#[must_use]
pub fn __row_shape_error(object: &str) -> Error {
    Error::new(
        ErrorKind::TypeMismatch,
        format!("CFMD row does not match Rust object {object}"),
    )
}

/// Defines a small Rust-first CFMD object without relation ids or column indices in application code.
///
/// A future derive macro can target the same `Object` contract; this macro intentionally keeps the
/// runtime foundation dependency-free and transparent.
#[macro_export]
macro_rules! cfmd_object {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident => $proxy:ident ($key:literal) {
            $( $field_vis:vis $field:ident : $ty:ty ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis struct $name {
            $( $field_vis $field: $ty ),*
        }

        impl $crate::RowCodec for $name {
            fn into_row(self) -> $crate::Row {
                vec![$($crate::ValueCodec::into_value(self.$field)),*]
            }

            fn from_row(row: &$crate::Row) -> $crate::Result<Self> {
                let mut values = row.iter();
                let value = Self {
                    $(
                        $field: <$ty as $crate::ValueCodec>::from_value(
                            values.next().ok_or_else(|| $crate::__row_shape_error(stringify!($name)))?
                        )?,
                    )*
                };
                if values.next().is_some() {
                    return Err($crate::__row_shape_error(stringify!($name)));
                }
                Ok(value)
            }

            fn accepts(types: &[$crate::Type]) -> bool {
                let mut types = types.iter();
                $(
                    match types.next() {
                        Some(ty) if <$ty as $crate::ValueCodec>::accepts(ty) => {}
                        _ => return false,
                    }
                )*
                types.next().is_none()
            }
        }

        #[derive(Debug, Clone)]
        $vis struct $proxy {
            inner: $crate::ObjectProxy<$name>,
        }

        impl $proxy {
            $(
                #[must_use]
                $field_vis fn $field(&self) -> $crate::Field<$name, $ty> {
                    self.inner.__field::<$ty>(stringify!($field))
                }
            )*
        }

        impl $crate::Object for $name {
            type Proxy = $proxy;

            const KEY: &'static str = $key;

            fn fields() -> Vec<$crate::ObjectFieldSchema> {
                vec![$($crate::ObjectFieldSchema::of::<$ty>(stringify!($field))),*]
            }

            fn proxy(relation: $crate::Relation<Self>) -> Self::Proxy {
                $proxy { inner: $crate::ObjectProxy::__new(relation) }
            }
        }
    };
}

/// Defines an object-first entity with a stable typed identity and strong references.
///
/// Identity is deliberately explicit and first. Scalar fields and references remain ordinary Rust
/// values after materialization; reference traversal exists only on the symbolic proxy.
#[macro_export]
macro_rules! cfmd_entity {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident => $proxy:ident ($key:literal) {
            id $id_vis:vis $id_field:ident;
            fields { $( $field_vis:vis $field:ident : $ty:ty ),* $(,)? }
            refs { $( $ref_vis:vis $ref_field:ident : $target:ty ),* $(,)? }
            optional_refs { $( $opt_vis:vis $opt_field:ident : $opt_target:ty ),* $(,)? }
            many { $( $many_vis:vis $many_field:ident : $many_target:ty ),* $(,)? }
        }
    ) => {
        $(#[$meta])*
        $vis struct $name {
            $id_vis $id_field: $crate::Id<$name>,
            $( $field_vis $field: $ty, )*
            $( $ref_vis $ref_field: $crate::Ref<$target>, )*
            $( $opt_vis $opt_field: Option<$crate::Ref<$opt_target>>, )*
        }

        impl $crate::RowCodec for $name {
            fn into_row(self) -> $crate::Row {
                vec![
                    $crate::ValueCodec::into_value(self.$id_field),
                    $( $crate::ValueCodec::into_value(self.$field), )*
                    $( $crate::ValueCodec::into_value(self.$ref_field), )*
                    $( $crate::ValueCodec::into_value(self.$opt_field), )*
                ]
            }

            fn from_row(row: &$crate::Row) -> $crate::Result<Self> {
                let mut values = row.iter();
                let value = Self {
                    $id_field: <$crate::Id<$name> as $crate::ValueCodec>::from_value(
                        values.next().ok_or_else(|| $crate::__row_shape_error(stringify!($name)))?
                    )?,
                    $(
                        $field: <$ty as $crate::ValueCodec>::from_value(
                            values.next().ok_or_else(|| $crate::__row_shape_error(stringify!($name)))?
                        )?,
                    )*
                    $(
                        $ref_field: <$crate::Ref<$target> as $crate::ValueCodec>::from_value(
                            values.next().ok_or_else(|| $crate::__row_shape_error(stringify!($name)))?
                        )?,
                    )*
                    $(
                        $opt_field: <Option<$crate::Ref<$opt_target>> as $crate::ValueCodec>::from_value(
                            values.next().ok_or_else(|| $crate::__row_shape_error(stringify!($name)))?
                        )?,
                    )*
                };
                if values.next().is_some() { return Err($crate::__row_shape_error(stringify!($name))); }
                Ok(value)
            }

            fn accepts(types: &[$crate::Type]) -> bool {
                let mut types = types.iter();
                match types.next() {
                    Some(ty) if <$crate::Id<$name> as $crate::ValueCodec>::accepts(ty) => {}
                    _ => return false,
                }
                $(
                    match types.next() {
                        Some(ty) if <$ty as $crate::ValueCodec>::accepts(ty) => {}
                        _ => return false,
                    }
                )*
                $(
                    match types.next() {
                        Some(ty) if <$crate::Ref<$target> as $crate::ValueCodec>::accepts(ty) => {}
                        _ => return false,
                    }
                )*
                $(
                    match types.next() {
                        Some(ty) if <Option<$crate::Ref<$opt_target>> as $crate::ValueCodec>::accepts(ty) => {}
                        _ => return false,
                    }
                )*
                types.next().is_none()
            }
        }

        #[derive(Debug, Clone)]
        $vis struct $proxy { inner: $crate::ObjectProxy<$name> }

        impl $proxy {
            #[must_use]
            $id_vis fn $id_field(&self) -> $crate::Field<$name, $crate::Id<$name>> {
                self.inner.__field::<$crate::Id<$name>>(stringify!($id_field))
            }
            $(
                #[must_use]
                $field_vis fn $field(&self) -> $crate::Field<$name, $ty> {
                    self.inner.__field::<$ty>(stringify!($field))
                }
            )*
            $(
                #[must_use]
                $ref_vis fn $ref_field(&self) -> $crate::RefField<$name, $target> {
                    self.inner.__ref::<$target>(stringify!($ref_field))
                }
            )*
            $(
                #[must_use]
                $opt_vis fn $opt_field(&self) -> $crate::OptionalRefField<$name, $opt_target> {
                    self.inner.__optional_ref::<$opt_target>(stringify!($opt_field))
                }
            )*
            $(
                #[must_use]
                $many_vis fn $many_field(&self) -> $crate::ManyField<$name, $many_target> {
                    self.inner.__many::<$many_target>(stringify!($many_field))
                }
            )*
        }

        impl $crate::Object for $name {
            type Proxy = $proxy;
            const KEY: &'static str = $key;
            fn identity_column() -> Option<usize> { Some(0) }
            fn fields() -> Vec<$crate::ObjectFieldSchema> {
                vec![
                    $crate::ObjectFieldSchema::of::<$crate::Id<$name>>(stringify!($id_field)),
                    $( $crate::ObjectFieldSchema::of::<$ty>(stringify!($field)), )*
                    $( $crate::ObjectFieldSchema::of::<$crate::Ref<$target>>(stringify!($ref_field)), )*
                    $( $crate::ObjectFieldSchema::of::<Option<$crate::Ref<$opt_target>>>(stringify!($opt_field)), )*
                ]
            }
            fn many_fields() -> Vec<$crate::ObjectManyFieldSchema> {
                vec![
                    $( $crate::ObjectManyFieldSchema::inferred::<$name, $many_target>(
                        stringify!($many_field),
                    ), )*
                ]
            }
            fn __bind_source_relations470(&mut self, reader: &$crate::DetachedReadContext468) -> $crate::Result<()> {
                let _ = reader;
                $( self.$ref_field.__bind_source_native470(reader.clone()); )*
                $( if let Some(reference) = self.$opt_field.as_mut() {
                    reference.__bind_source_native470(reader.clone());
                } )*
                Ok(())
            }
            fn __bind_speculative_relations492(&mut self, reader: &$crate::SourceScopedRead488) -> $crate::Result<()> {
                $( self.$ref_field.__bind_speculative492(reader.clone()); )*
                $( if let Some(reference) = self.$opt_field.as_mut() {
                    reference.__bind_speculative492(reader.clone());
                } )*
                Ok(())
            }
            fn proxy(relation: $crate::Relation<Self>) -> Self::Proxy {
                $proxy { inner: $crate::ObjectProxy::__new(relation) }
            }
        }
    };

    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident => $proxy:ident ($key:literal) {
            id $id_vis:vis $id_field:ident;
            fields { $( $field_vis:vis $field:ident : $ty:ty ),* $(,)? }
            refs { $( $ref_vis:vis $ref_field:ident : $target:ty ),* $(,)? }
        }
    ) => {
        $crate::cfmd_entity! {
            $(#[$meta])*
            $vis struct $name => $proxy ($key) {
                id $id_vis $id_field;
                fields { $( $field_vis $field : $ty ),* }
                refs { $( $ref_vis $ref_field : $target ),* }
                optional_refs { }
                many { }
            }
        }
    };
}

impl crate::AccessCapability {
    /// Grants read authority for one authoritative object relation.
    #[must_use]
    pub fn read_object<E: Object>(self) -> Self {
        self.grant(crate::PermissionCoordinate::ReadRelation(E::relation_id()))
    }

    /// Grants write authority for one authoritative object relation.
    #[must_use]
    pub fn write_object<E: Object>(self) -> Self {
        self.grant(crate::PermissionCoordinate::WriteRelation(E::relation_id()))
    }

    /// Grants exact read authority for one generated semantic object field.
    #[must_use]
    pub fn read_field<E, V, F>(self, select: F) -> Self
    where
        E: Object,
        V: ObjectValue,
        F: FnOnce(&E::Proxy) -> Field<E, V>,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let field = select(&proxy).rule().relation_column_id();
        self.grant(crate::PermissionCoordinate::ReadField {
            relation: E::relation_id(),
            field,
        })
    }

    /// Grants exact write authority for one generated semantic object field.
    #[must_use]
    pub fn write_field<E, V, F>(self, select: F) -> Self
    where
        E: Object,
        V: ObjectValue,
        F: FnOnce(&E::Proxy) -> Field<E, V>,
    {
        let relation = symbolic_relation::<E>();
        let proxy = E::proxy(relation);
        let field = select(&proxy).rule().relation_column_id();
        self.grant(crate::PermissionCoordinate::WriteField {
            relation: E::relation_id(),
            field,
        })
    }

    /// Grants exact object-create action authority without widening to relation write.
    #[must_use]
    pub fn create_object<E: Object>(self) -> Self {
        self.grant(crate::PermissionCoordinate::CreateObject(E::relation_id()))
    }

    /// Grants exact object-delete action authority without widening to relation write.
    #[must_use]
    pub fn delete_object<E: Object>(self) -> Self {
        self.grant(crate::PermissionCoordinate::DeleteObject(E::relation_id()))
    }

    /// Grants exact attach authority for one generated many-valued relationship.
    #[must_use]
    pub fn attach_relationship<S, T, F>(self, select: F) -> Self
    where
        S: Object,
        T: Object,
        F: FnOnce(&S::Proxy) -> crate::ManyField<S, T>,
    {
        self.relationship_permission(select, crate::PermissionCoordinate::AttachRelationship)
    }

    /// Grants exact detach authority for one generated many-valued relationship.
    #[must_use]
    pub fn detach_relationship<S, T, F>(self, select: F) -> Self
    where
        S: Object,
        T: Object,
        F: FnOnce(&S::Proxy) -> crate::ManyField<S, T>,
    {
        self.relationship_permission(select, crate::PermissionCoordinate::DetachRelationship)
    }

    /// Grants exact move authority for one generated many-valued relationship.
    #[must_use]
    pub fn move_relationship<S, T, F>(self, select: F) -> Self
    where
        S: Object,
        T: Object,
        F: FnOnce(&S::Proxy) -> crate::ManyField<S, T>,
    {
        self.relationship_permission(select, crate::PermissionCoordinate::MoveRelationship)
    }

    fn relationship_permission<S, T, F>(
        self,
        select: F,
        permission: fn(RelationId) -> crate::PermissionCoordinate,
    ) -> Self
    where
        S: Object,
        T: Object,
        F: FnOnce(&S::Proxy) -> crate::ManyField<S, T>,
    {
        let relation = symbolic_relation::<S>();
        let proxy = S::proxy(relation);
        self.grant(permission(select(&proxy).__relation_id()))
    }
}
