use crate::ProductWord1142;
use kernel_model::Value;
use kernel_schema::{SemanticContext, StructuralEquivalenceDef, TypeExpr, TypeVar};
use kernel_types::SemanticId;
use std::cmp::Ordering;

/// Reversible raw identity for the finite structural constructors.
/// This order is for the symbol dictionary only, never semantic ordering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactCompound1143(Value);
impl ExactCompound1143 {
    pub fn new(value: &Value) -> Option<Self> {
        if !supported_value(value) {
            return None;
        }
        Some(Self(value.clone()))
    }
    pub fn value(&self) -> &Value {
        &self.0
    }
    pub(crate) fn matches(&self, ty: &TypeExpr) -> bool {
        matches_type(&self.0, ty)
    }
}
impl PartialOrd for ExactCompound1143 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ExactCompound1143 {
    fn cmp(&self, other: &Self) -> Ordering {
        raw_cmp(&self.0, &other.0)
    }
}

fn supported_value(v: &Value) -> bool {
    match v {
        Value::Product(v) => v.values().all(supported_value),
        Value::Option(v) => v.as_deref().is_none_or(supported_value),
        Value::Variant { value, .. } => supported_value(value),
        Value::Seq(v) => v.iter().all(supported_value),
        Value::Set { elements, .. } => elements.iter().all(supported_value),
        Value::Bag { entries, .. } => entries.iter().all(|(v, _)| supported_value(v)),
        Value::Map { entries, .. } => entries
            .iter()
            .all(|(k, v)| supported_value(k) && supported_value(v)),
        _ => true,
    }
}
pub(crate) fn supported_type(t: &TypeExpr) -> bool {
    fn valid(t: &TypeExpr, scope: &mut Vec<TypeVar>) -> bool {
        match t {
            TypeExpr::Scalar(_) => true,
            TypeExpr::Product(v) | TypeExpr::Sum(v) => v.values().all(|t| valid(t, scope)),
            TypeExpr::Option(v) | TypeExpr::Seq(v) => valid(v, scope),
            TypeExpr::Set { element, .. } | TypeExpr::Bag { element, .. } => valid(element, scope),
            TypeExpr::Map { key, value, .. } => valid(key, scope) && valid(value, scope),
            TypeExpr::Mu { binder, body } => {
                if scope.contains(binder) {
                    return false;
                }
                scope.push(*binder);
                let ok = valid(body, scope);
                scope.pop();
                ok
            }
            TypeExpr::Var(v) => scope.contains(v),
        }
    }
    t.validate().is_ok() && valid(t, &mut Vec::new())
}
struct TypeScope1146<'a> {
    binder: TypeVar,
    body: &'a TypeExpr,
    outer: Option<&'a Self>,
}
fn matches_type(v: &Value, t: &TypeExpr) -> bool {
    matches_scoped(v, t, None)
}
fn matches_scoped<'a>(v: &Value, t: &'a TypeExpr, scope: Option<&'a TypeScope1146<'a>>) -> bool {
    match (v, t) {
        (_, TypeExpr::Mu { binder, body }) => matches_scoped(
            v,
            body,
            Some(&TypeScope1146 {
                binder: *binder,
                body,
                outer: scope,
            }),
        ),
        (_, TypeExpr::Var(var)) => {
            let mut frame = scope;
            while let Some(f) = frame {
                if f.binder == *var {
                    return matches_scoped(v, f.body, Some(f));
                }
                frame = f.outer;
            }
            false
        }
        (_, TypeExpr::Scalar(_)) => ProductWord1142::from_type(t)
            .is_some_and(|c| c.encode(v).is_some() || c.atom(v).is_some()),
        (Value::Product(v), TypeExpr::Product(t)) => {
            v.len() == t.len()
                && v.iter()
                    .zip(t)
                    .all(|((a, v), (b, t))| a == b && matches_scoped(v, t, scope))
        }
        (Value::Option(v), TypeExpr::Option(t)) => {
            v.as_deref().is_none_or(|v| matches_scoped(v, t, scope))
        }
        (Value::Variant { tag, value }, TypeExpr::Sum(t)) => {
            t.get(tag).is_some_and(|t| matches_scoped(value, t, scope))
        }
        (Value::Seq(v), TypeExpr::Seq(t)) => v.iter().all(|v| matches_scoped(v, t, scope)),
        (
            Value::Set {
                equivalence: a,
                elements,
            },
            TypeExpr::Set {
                equivalence: b,
                element,
            },
        ) => a == b && elements.iter().all(|v| matches_scoped(v, element, scope)),
        (
            Value::Bag {
                equivalence: a,
                entries,
            },
            TypeExpr::Bag {
                equivalence: b,
                element,
            },
        ) => {
            a == b
                && entries
                    .iter()
                    .all(|(v, _)| matches_scoped(v, element, scope))
        }
        (
            Value::Map {
                key_equivalence: a,
                entries,
            },
            TypeExpr::Map {
                key_equivalence: b,
                key,
                value,
            },
        ) => {
            a == b
                && entries
                    .iter()
                    .all(|(k, v)| matches_scoped(k, key, scope) && matches_scoped(v, value, scope))
        }
        _ => false,
    }
}
pub(crate) fn exact_type(t: &TypeExpr, context: &SemanticContext, id: SemanticId) -> bool {
    supported_type(t)
        && ClassTransform1144::compile_scoped(t, context, id, &mut Vec::new())
            .is_some_and(|t| t.raw_identity())
}
fn tag(v: &Value) -> u8 {
    match v {
        Value::Unit => 0,
        Value::Bool(_) => 1,
        Value::I64(_) => 2,
        Value::F64Bits(_) => 3,
        Value::Text(_) => 4,
        Value::LiveEntityRef { .. } => 5,
        Value::HistoricalEntityId { .. } => 6,
        Value::Product(_) => 7,
        Value::Option(_) => 8,
        Value::Variant { .. } => 9,
        Value::Seq(_) => 10,
        Value::Set { .. } => 11,
        Value::Bag { .. } => 12,
        Value::Map { .. } => 13,
    }
}
fn compare_sequence<A, B>(
    mut a: impl Iterator<Item = A>,
    mut b: impl Iterator<Item = B>,
    cmp: impl Fn(A, B) -> Ordering,
) -> Ordering {
    loop {
        match (a.next(), b.next()) {
            (Some(a), Some(b)) => {
                let order = cmp(a, b);
                if !order.is_eq() {
                    return order;
                }
            }
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        }
    }
}
fn raw_cmp(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Unit, Value::Unit) => Ordering::Equal,
        (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
        (Value::I64(a), Value::I64(b)) => a.cmp(b),
        (Value::F64Bits(a), Value::F64Bits(b)) => a.cmp(b),
        (Value::Text(a), Value::Text(b)) => a.cmp(b),
        (
            Value::LiveEntityRef {
                entity_type: a,
                id: ai,
            },
            Value::LiveEntityRef {
                entity_type: b,
                id: bi,
            },
        )
        | (
            Value::HistoricalEntityId {
                entity_type: a,
                id: ai,
            },
            Value::HistoricalEntityId {
                entity_type: b,
                id: bi,
            },
        ) => a.cmp(b).then_with(|| ai.cmp(bi)),
        (Value::Product(a), Value::Product(b)) => {
            compare_sequence(a.iter(), b.iter(), |(ak, av), (bk, bv)| {
                ak.cmp(bk).then_with(|| raw_cmp(av, bv))
            })
        }
        (Value::Option(a), Value::Option(b)) => {
            compare_sequence(a.as_deref().into_iter(), b.as_deref().into_iter(), raw_cmp)
        }
        (Value::Variant { tag: a, value: av }, Value::Variant { tag: b, value: bv }) => {
            a.cmp(b).then_with(|| raw_cmp(av, bv))
        }
        (Value::Seq(a), Value::Seq(b)) => compare_sequence(a.iter(), b.iter(), raw_cmp),
        (
            Value::Set {
                equivalence: a,
                elements: av,
            },
            Value::Set {
                equivalence: b,
                elements: bv,
            },
        ) => a
            .cmp(b)
            .then_with(|| compare_sequence(av.iter(), bv.iter(), raw_cmp)),
        (
            Value::Bag {
                equivalence: a,
                entries: av,
            },
            Value::Bag {
                equivalence: b,
                entries: bv,
            },
        ) => a.cmp(b).then_with(|| {
            compare_sequence(av.iter(), bv.iter(), |(a, an), (b, bn)| {
                raw_cmp(a, b).then_with(|| an.cmp(bn))
            })
        }),
        (
            Value::Map {
                key_equivalence: a,
                entries: av,
            },
            Value::Map {
                key_equivalence: b,
                entries: bv,
            },
        ) => a.cmp(b).then_with(|| {
            compare_sequence(av.iter(), bv.iter(), |(ak, av), (bk, bv)| {
                raw_cmp(ak, bk).then_with(|| raw_cmp(av, bv))
            })
        }),
        _ => tag(a).cmp(&tag(b)),
    }
}

/// A statically certified quotient on the finite structural value language.
/// The normalized value is a private dictionary key, not a row representative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassTransform1144 {
    Identity,
    AsciiFold,
    Product(std::collections::BTreeMap<SemanticId, Self>),
    Sum(std::collections::BTreeMap<SemanticId, Self>),
    Option(Box<Self>),
    Seq(Box<Self>),
    Set(Box<Self>),
    Bag(Box<Self>),
    Map { key: Box<Self>, value: Box<Self> },
    Mu(Box<Self>),
    Var(usize),
}
struct TransformScope1146<'a> {
    body: &'a ClassTransform1144,
    outer: Option<&'a Self>,
}
impl ClassTransform1144 {
    pub(crate) fn compile(
        ty: &TypeExpr,
        context: &SemanticContext,
        id: SemanticId,
    ) -> Option<Self> {
        if !supported_type(ty) {
            return None;
        }
        let result = Self::compile_scoped(ty, context, id, &mut Vec::new())?;
        Some(if result.raw_identity() {
            Self::Identity
        } else {
            result
        })
    }
    fn raw_identity(&self) -> bool {
        match self {
            Self::Identity | Self::Var(_) => true,
            Self::Product(fields) | Self::Sum(fields) => fields.values().all(Self::raw_identity),
            Self::Option(t) | Self::Seq(t) | Self::Mu(t) => t.raw_identity(),
            _ => false,
        }
    }
    fn compile_scoped(
        ty: &TypeExpr,
        context: &SemanticContext,
        id: SemanticId,
        scope: &mut Vec<(TypeVar, SemanticId)>,
    ) -> Option<Self> {
        if matches!(ty, TypeExpr::Scalar(_)) && ProductWord1142::from_type(ty)?.exact(context, id) {
            return Some(Self::Identity);
        }
        if *ty == TypeExpr::Scalar(kernel_schema::ScalarType::Text)
            && context.environment.module(id)
                == Some(kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive.digest())
        {
            return Some(Self::AsciiFold);
        }
        let fields = |t: &std::collections::BTreeMap<SemanticId, TypeExpr>,
                      e: &std::collections::BTreeMap<SemanticId, SemanticId>,
                      scope: &mut Vec<(TypeVar, SemanticId)>| {
            if t.len() != e.len() {
                return None;
            }
            t.iter()
                .map(|(k, t)| Some((*k, Self::compile_scoped(t, context, *e.get(k)?, scope)?)))
                .collect::<Option<_>>()
        };
        Some(match (ty, context.schema.structural_equivalence(id)) {
            (TypeExpr::Mu { binder, body }, Some(StructuralEquivalenceDef::Mu { body: e })) => {
                scope.push((*binder, id));
                let body = Self::compile_scoped(body, context, *e, scope);
                scope.pop();
                Self::Mu(Box::new(body?))
            }
            (TypeExpr::Var(var), Some(StructuralEquivalenceDef::Var { binder })) => Self::Var(
                scope
                    .iter()
                    .rev()
                    .position(|(v, e)| v == var && e == binder)?,
            ),
            (TypeExpr::Product(t), Some(StructuralEquivalenceDef::Product { fields: e })) => {
                Self::Product(fields(t, e, scope)?)
            }
            (TypeExpr::Sum(t), Some(StructuralEquivalenceDef::Sum { variants: e })) => {
                Self::Sum(fields(t, e, scope)?)
            }
            (TypeExpr::Option(t), Some(StructuralEquivalenceDef::Option { inner: e })) => {
                Self::Option(Box::new(Self::compile_scoped(t, context, *e, scope)?))
            }
            (TypeExpr::Seq(t), Some(StructuralEquivalenceDef::Seq { element: e })) => {
                Self::Seq(Box::new(Self::compile_scoped(t, context, *e, scope)?))
            }
            (
                TypeExpr::Set { element: t, .. },
                Some(StructuralEquivalenceDef::Set { element: e }),
            ) => Self::Set(Box::new(Self::compile_scoped(t, context, *e, scope)?)),
            (
                TypeExpr::Bag { element: t, .. },
                Some(StructuralEquivalenceDef::Bag { element: e }),
            ) => Self::Bag(Box::new(Self::compile_scoped(t, context, *e, scope)?)),
            (
                TypeExpr::Map {
                    key: k, value: v, ..
                },
                Some(StructuralEquivalenceDef::Map { key: e, value: f }),
            ) => Self::Map {
                key: Box::new(Self::compile_scoped(k, context, *e, scope)?),
                value: Box::new(Self::compile_scoped(v, context, *f, scope)?),
            },
            _ => return None,
        })
    }
    pub(crate) fn refines(&self, coarser: &Self) -> bool {
        match (self, coarser) {
            (Self::Identity, _) | (Self::AsciiFold, Self::AsciiFold) => true,
            (Self::Product(a), Self::Product(b)) | (Self::Sum(a), Self::Sum(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .all(|(k, v)| b.get(k).is_some_and(|w| v.refines(w)))
            }
            (Self::Option(a), Self::Option(b))
            | (Self::Seq(a), Self::Seq(b))
            | (Self::Set(a), Self::Set(b))
            | (Self::Bag(a), Self::Bag(b))
            | (Self::Mu(a), Self::Mu(b)) => a.refines(b),
            (Self::Var(a), Self::Var(b)) => a == b,
            (Self::Map { key: a, value: b }, Self::Map { key: c, value: d }) => {
                a.refines(c) && b.refines(d)
            }
            _ => false,
        }
    }
    pub fn normalize(&self, value: &Value) -> Option<Value> {
        self.normalize_scoped(value, None)
    }
    fn normalize_scoped<'a>(
        &'a self,
        value: &Value,
        scope: Option<&'a TransformScope1146<'a>>,
    ) -> Option<Value> {
        use kernel_model::PayloadBox;
        Some(match (self, value) {
            (Self::Identity, v) => v.clone(),
            (Self::Mu(body), v) => {
                body.normalize_scoped(v, Some(&TransformScope1146 { body, outer: scope }))?
            }
            (Self::Var(depth), v) => {
                let mut frame = scope?;
                for _ in 0..*depth {
                    frame = frame.outer?;
                }
                frame.body.normalize_scoped(v, Some(frame))?
            }
            (Self::AsciiFold, Value::Text(v)) => Value::Text(v.ascii_lowercase()),
            (Self::Product(fields), Value::Product(v)) if fields.len() == v.len() => {
                Value::Product(
                    v.iter()
                        .map(|(k, v)| Some((*k, fields.get(k)?.normalize_scoped(v, scope)?)))
                        .collect::<Option<_>>()?,
                )
            }
            (Self::Sum(variants), Value::Variant { tag, value }) => Value::Variant {
                tag: *tag,
                value: PayloadBox::new(variants.get(tag)?.normalize_scoped(value, scope)?),
            },
            (Self::Option(_), Value::Option(None)) => Value::Option(None),
            (Self::Option(t), Value::Option(Some(v))) => {
                Value::Option(Some(PayloadBox::new(t.normalize_scoped(v, scope)?)))
            }
            (Self::Seq(t), Value::Seq(v)) => Value::Seq(
                v.iter()
                    .map(|v| t.normalize_scoped(v, scope))
                    .collect::<Option<Vec<_>>>()?
                    .into(),
            ),
            (
                Self::Set(t),
                Value::Set {
                    equivalence,
                    elements,
                },
            ) => {
                let mut elements = kernel_model::PayloadVec::try_from_iter(
                    elements
                        .iter()
                        .map(|v| t.normalize_scoped(v, scope).ok_or(())),
                )
                .ok()?;
                elements.sort_unstable_by(raw_cmp);
                Value::Set {
                    equivalence: *equivalence,
                    elements,
                }
            }
            (
                Self::Bag(t),
                Value::Bag {
                    equivalence,
                    entries,
                },
            ) => {
                let mut entries = kernel_model::PayloadVec::try_from_iter(
                    entries
                        .iter()
                        .map(|(v, n)| Ok::<_, ()>((t.normalize_scoped(v, scope).ok_or(())?, *n))),
                )
                .ok()?;
                entries.sort_unstable_by(|(a, an), (b, bn)| raw_cmp(a, b).then_with(|| an.cmp(bn)));
                Value::Bag {
                    equivalence: *equivalence,
                    entries,
                }
            }
            (
                Self::Map { key, value },
                Value::Map {
                    key_equivalence,
                    entries,
                },
            ) => {
                let mut entries =
                    kernel_model::PayloadVec::try_from_iter(entries.iter().map(|(k, v)| {
                        Ok::<_, ()>((
                            key.normalize_scoped(k, scope).ok_or(())?,
                            value.normalize_scoped(v, scope).ok_or(())?,
                        ))
                    }))
                    .ok()?;
                entries.sort_unstable_by(|(ak, av), (bk, bv)| {
                    raw_cmp(ak, bk).then_with(|| raw_cmp(av, bv))
                });
                Value::Map {
                    key_equivalence: *key_equivalence,
                    entries,
                }
            }
            _ => return None,
        })
    }
}
