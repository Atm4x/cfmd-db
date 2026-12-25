use crate::product_compound1143::{
    ClassTransform1144, ExactCompound1143, exact_type, supported_type,
};
use crate::{KeyProductPlan1127, OrderComparison, PayloadProductProjection1130, RelExpr, Value};
use kernel_schema::{RelationSemantics, ScalarType, SemanticContext, TypeExpr};
use kernel_semantics::{EquivalenceModule, OrderingModule};
use kernel_types::SemanticId;
use std::sync::Arc;

type Origin = (usize, usize);

/// Ordered sum/product graph: inactive scan units and deterministic choice/mux
/// factors are internal coordinates, not fabricated physical B1 occurrences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuralProduct1134 {
    pub roles: Vec<StructuralRole1134>,
    pub output_codecs: Vec<ProductWord1142>,
    pub output_classes: Vec<Origin>,
}
impl StructuralProduct1134 {
    pub fn uses_atoms1142(&self) -> bool {
        self.roles.iter().any(|r|matches!(&r.kind,StructuralRoleKind1134::Scan{codecs,..} if codecs.iter().any(|c|c.is_atom())))
    }
}

/// A reversible word representation within a statically certified scalar domain.
/// Control coordinates are separate graph columns; no cross-domain equality is admitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProductWord1142 {
    Unit,
    Bool,
    I64,
    F64,
    Text,
    LiveEntity(SemanticId),
    HistoricalEntity(SemanticId),
    Compound(Arc<TypeExpr>),
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProductAtom1142 {
    Text(kernel_model::PayloadText),
    LiveEntity(SemanticId, kernel_types::EntityId),
    HistoricalEntity(SemanticId, kernel_types::EntityId),
    Compound(ExactCompound1143),
}
impl ProductAtom1142 {
    pub fn compound(value: &Value) -> Option<Self> {
        ExactCompound1143::new(value).map(Self::Compound)
    }
    pub fn value(&self) -> Value {
        match self {
            Self::Text(v) => Value::Text(v.clone()),
            Self::LiveEntity(entity_type, id) => Value::LiveEntityRef {
                entity_type: *entity_type,
                id: *id,
            },
            Self::HistoricalEntity(entity_type, id) => Value::HistoricalEntityId {
                entity_type: *entity_type,
                id: *id,
            },
            Self::Compound(value) => value.value().clone(),
        }
    }
}
impl ProductWord1142 {
    pub(crate) fn from_type(t: &TypeExpr) -> Option<Self> {
        Some(match t {
            TypeExpr::Scalar(ScalarType::Unit) => Self::Unit,
            TypeExpr::Scalar(ScalarType::Bool) => Self::Bool,
            TypeExpr::Scalar(ScalarType::I64) => Self::I64,
            TypeExpr::Scalar(ScalarType::F64) => Self::F64,
            TypeExpr::Scalar(ScalarType::Text) => Self::Text,
            TypeExpr::Scalar(ScalarType::LiveEntityRef(id)) => Self::LiveEntity(*id),
            TypeExpr::Scalar(ScalarType::HistoricalEntityId(id)) => Self::HistoricalEntity(*id),
            _ if supported_type(t) => Self::Compound(Arc::new(t.clone())),
            _ => return None,
        })
    }
    fn equivalence(&self) -> Option<EquivalenceModule> {
        Some(match self {
            Self::Unit => EquivalenceModule::UnitExact,
            Self::Bool => EquivalenceModule::BoolExact,
            Self::I64 => EquivalenceModule::I64Exact,
            Self::F64 => EquivalenceModule::F64Bitwise,
            Self::Text => EquivalenceModule::TextExact,
            Self::LiveEntity(id) => EquivalenceModule::LiveEntityIdExact(*id),
            Self::HistoricalEntity(id) => EquivalenceModule::HistoricalEntityIdExact(*id),
            Self::Compound(_) => return None,
        })
    }
    pub(crate) fn exact(&self, context: &SemanticContext, id: SemanticId) -> bool {
        match self {
            Self::Compound(ty) => exact_type(ty, context, id),
            _ => self
                .equivalence()
                .is_some_and(|e| context.environment.module(id) == Some(e.digest())),
        }
    }
    fn class_transform1144(
        &self,
        context: &SemanticContext,
        id: SemanticId,
    ) -> Option<ClassTransform1144> {
        match self {
            Self::Text => {
                ClassTransform1144::compile(&TypeExpr::Scalar(ScalarType::Text), context, id)
            }
            Self::Compound(ty) => ClassTransform1144::compile(ty, context, id),
            _ if self.exact(context, id) => Some(ClassTransform1144::Identity),
            _ => None,
        }
    }
    pub fn encode(&self, value: &Value) -> Option<i64> {
        Some(match (self, value) {
            (Self::Unit, Value::Unit) => 0,
            (Self::Bool, Value::Bool(b)) => i64::from(*b),
            (Self::I64, Value::I64(v)) => *v,
            (Self::F64, Value::F64Bits(bits)) => {
                let v = *bits as i64;
                v ^ (((v >> 63) as u64 >> 1) as i64)
            }
            _ => return None,
        })
    }
    pub fn decode(&self, word: i64) -> Option<Value> {
        Some(match self {
            Self::Unit if word == 0 => Value::Unit,
            Self::Bool if word == 0 || word == 1 => Value::Bool(word == 1),
            Self::I64 => Value::I64(word),
            Self::F64 => Value::F64Bits((word ^ (((word >> 63) as u64 >> 1) as i64)) as u64),
            _ => return None,
        })
    }
    pub fn is_atom(&self) -> bool {
        matches!(
            self,
            Self::Text | Self::LiveEntity(_) | Self::HistoricalEntity(_) | Self::Compound(_)
        )
    }
    pub fn atom(&self, value: &Value) -> Option<ProductAtom1142> {
        Some(match (self, value) {
            (Self::Text, Value::Text(v)) => ProductAtom1142::Text(v.clone()),
            (Self::LiveEntity(t), Value::LiveEntityRef { entity_type, id }) if t == entity_type => {
                ProductAtom1142::LiveEntity(*t, *id)
            }
            (Self::HistoricalEntity(t), Value::HistoricalEntityId { entity_type, id })
                if t == entity_type =>
            {
                ProductAtom1142::HistoricalEntity(*t, *id)
            }
            (Self::Compound(ty), value) => {
                let atom = ExactCompound1143::new(value)?;
                if !atom.matches(ty) {
                    return None;
                }
                ProductAtom1142::Compound(atom)
            }
            _ => return None,
        })
    }
    pub fn accepts_atom(&self, atom: &ProductAtom1142) -> bool {
        match (self, atom) {
            (Self::Text, ProductAtom1142::Text(_)) => true,
            (Self::LiveEntity(t), ProductAtom1142::LiveEntity(a, _))
            | (Self::HistoricalEntity(t), ProductAtom1142::HistoricalEntity(a, _)) => t == a,
            (Self::Compound(ty), ProductAtom1142::Compound(atom)) => atom.matches(ty),
            _ => false,
        }
    }
    pub fn valid(&self, word: i64) -> bool {
        match self {
            Self::Unit => word == 0,
            Self::Bool => word == 0 || word == 1,
            Self::I64 | Self::F64 => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructuralRoleKind1134 {
    Reduction1171 {
        cut: Arc<ReductionCut1171>,
    },
    TopKAxis1178 {
        cut: Arc<TopKCut1178>,
    },
    TopKSlice1178 {
        cut: Arc<TopKCut1178>,
        source: usize,
        leaf: Option<usize>,
    },
    SetDifference1176 {
        start: usize,
        left: usize,
        right: usize,
        columns: Vec<(ProductWord1142, ClassTransform1144)>,
    },
    WitnessSlice1170 {
        cut: Arc<FirstWitnessCut1170>,
        source: usize,
        leaf: Option<usize>,
    },
    RankSlice {
        cut: Arc<StructuralDifference1136>,
        source: usize,
        leaf: Option<usize>,
    },
    BilateralRankSlice1145 {
        cut: Arc<StructuralDifference1136>,
        axis: usize,
        leaf: usize,
    },
    BilateralRankNode1145 {
        cut: Arc<StructuralDifference1136>,
    },
    BilateralRankThreshold1145 {
        cut: Arc<StructuralDifference1136>,
    },
    BilateralOverlapNode1147 {
        cut: Arc<StructuralDifference1136>,
    },
    BilateralOverlapFrequency1147 {
        cut: Arc<StructuralDifference1136>,
    },
    RankClass {
        cut: Arc<StructuralDifference1136>,
    },
    RankSymbol {
        cut: Arc<StructuralDifference1136>,
        column: usize,
    },
    RankLookupSymbol {
        cut: Arc<StructuralDifference1136>,
        lookup: usize,
        column: usize,
    },
    RankLookupTransition {
        cut: Arc<StructuralDifference1136>,
        lookup: usize,
        column: usize,
    },
    RankTransition {
        cut: Arc<StructuralDifference1136>,
        column: usize,
    },
    RankGuard {
        cut: Arc<StructuralDifference1136>,
        axis: usize,
    },
    RankBin {
        cut: Arc<StructuralDifference1136>,
        axis: usize,
    },
    Scan {
        relation: SemanticId,
        leaf: usize,
        codecs: Vec<ProductWord1142>,
        class_keys: Vec<(usize, ProductWord1142, ClassTransform1144)>,
        first_witness: Option<FirstWitness1146>,
    },
    Choice,
    /// Deterministic local raw tuple to quotient tuple. Raw columns precede class columns.
    SemanticKey {
        source: usize,
        columns: Vec<(usize, ProductWord1142, ClassTransform1144)>,
    },
    Mux {
        left: Origin,
        right: Origin,
    },
    Anti {
        left_key: Origin,
        right_key: Origin,
        right_gate: Origin,
        probe_start: usize,
        probe_edges: Vec<(Origin, Origin)>,
    },
    Difference {
        left_role: usize,
        left_leaf: usize,
        left_columns: Vec<usize>,
        left_equalities: Vec<(usize, usize)>,
        right_output: Vec<Origin>,
        right_gate: Origin,
        probe_start: usize,
        probe_edges: Vec<(Origin, Origin)>,
    },
}

/// The first local physical occurrence of each projected semantic class.
/// Cross-axis predicates must be determined by those classes; local
/// predicates are evaluated before choosing the occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstWitness1146 {
    pub columns: Vec<usize>,
    pub equalities: Vec<(usize, usize)>,
}

/// Existential quotient with an ordered physical witness. Tree messages
/// and bounded sparse reduction are disjoint compile-time geometries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstWitnessCut1170 {
    pub start: usize,
    pub end: usize,
    pub geometry: FirstWitnessGeometry1174,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirstWitnessGeometry1174 {
    Tree {
        visible: usize,
        keys: Vec<usize>,
        equalities: Vec<Vec<(usize, usize)>>,
        children: Vec<Vec<(usize, Vec<(usize, usize)>)>>,
    },
    Reduction(ReductionCut1171),
}

/// Exact reduction of a consumed relational factor graph. Group keys are
/// quotient coordinates; raw representatives follow the input's first tuple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReductionCut1171 {
    pub start: usize,
    pub end: usize,
    pub gate: Origin,
    pub edges: Vec<(Origin, Origin)>,
    pub hidden: Vec<bool>,
    pub keys: Vec<Origin>,
    pub raw: Vec<Origin>,
    pub result: ReductionResult1174,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReductionResult1174 {
    Count,
    Sum(Origin),
    Quotient,
}

/// Ordered support prefix of a consumed graph. The key axis precedes the
/// operand slices in logical order; raw atom symbols never determine ordering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopKCut1178 {
    pub reduction: ReductionCut1171,
    pub output_roles: Vec<usize>,
    pub codec: ProductWord1142,
    pub ordering: kernel_semantics::CompiledOrdering,
    pub direction: crate::OrderDirection,
    pub k: usize,
}

fn compile_product_ordering1185(
    codec: &ProductWord1142,
    context: &SemanticContext,
    id: SemanticId,
    equivalence: SemanticId,
) -> Option<kernel_semantics::CompiledOrdering> {
    use OrderingModule::*;
    fn install_types(ty: &TypeExpr, registry: &mut kernel_semantics::SemanticRegistry) {
        match ty {
            TypeExpr::Scalar(ScalarType::LiveEntityRef(id)) => {
                registry.install_ordering(LiveEntityIdAscending(*id));
                registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(*id));
            }
            TypeExpr::Scalar(ScalarType::HistoricalEntityId(id)) => {
                registry.install_ordering(HistoricalEntityIdAscending(*id));
                registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(*id));
            }
            TypeExpr::Product(fields) | TypeExpr::Sum(fields) => {
                for child in fields.values() {
                    install_types(child, registry);
                }
            }
            TypeExpr::Option(inner)
            | TypeExpr::Seq(inner)
            | TypeExpr::Set { element: inner, .. }
            | TypeExpr::Bag { element: inner, .. }
            | TypeExpr::Mu { body: inner, .. } => install_types(inner, registry),
            TypeExpr::Map { key, value, .. } => {
                install_types(key, registry);
                install_types(value, registry);
            }
            _ => {}
        }
    }
    let mut registry = kernel_semantics::SemanticRegistry::default();
    for module in [
        UnitExact,
        BoolAscending,
        I64Ascending,
        F64Total,
        TextBinary,
        TextAsciiCaseInsensitive,
        TextAsciiCaseInsensitiveThenBinary,
    ] {
        registry.install_ordering(module);
    }
    for module in [
        EquivalenceModule::UnitExact,
        EquivalenceModule::BoolExact,
        EquivalenceModule::I64Exact,
        EquivalenceModule::F64Bitwise,
        EquivalenceModule::TextExact,
        EquivalenceModule::TextAsciiCaseInsensitive,
    ] {
        registry.install_equivalence(module);
    }
    let ty = match codec {
        ProductWord1142::Unit => TypeExpr::Scalar(ScalarType::Unit),
        ProductWord1142::Bool => TypeExpr::Scalar(ScalarType::Bool),
        ProductWord1142::I64 => TypeExpr::Scalar(ScalarType::I64),
        ProductWord1142::F64 => TypeExpr::Scalar(ScalarType::F64),
        ProductWord1142::Text => TypeExpr::Scalar(ScalarType::Text),
        ProductWord1142::LiveEntity(id) => TypeExpr::Scalar(ScalarType::LiveEntityRef(*id)),
        ProductWord1142::HistoricalEntity(id) => {
            TypeExpr::Scalar(ScalarType::HistoricalEntityId(*id))
        }
        ProductWord1142::Compound(ty) => ty.as_ref().clone(),
    };
    install_types(&ty, &mut registry);
    let ordering = registry.compile_ordering(context, id).ok()?;
    let domain = kernel_semantics::OrderingDomain::from(kernel_semantics::domain_for_type(&ty)?);
    if ordering.domain() != &domain
        || !registry
            .ordering_congruent_with_equivalence(context, id, equivalence)
            .ok()?
    {
        return None;
    }
    Some(ordering)
}

/// Ordered cancellation scope, evaluated before outer predicates and joins.
/// Cancellation uses local classes or aligned bilateral frequency signatures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuralDifference1136 {
    pub left_start: usize,
    pub live_left: Vec<usize>,
    pub right_start: usize,
    pub end: usize,
    pub left_gate: Origin,
    pub right_gate: Origin,
    pub left_output: Vec<Origin>,
    pub right_output: Vec<Origin>,
    pub left_edges: Vec<(Origin, Origin)>,
    pub right_edges: Vec<(Origin, Origin)>,
    pub shared_support1179: Option<Vec<bool>>,
}

impl StructuralDifference1136 {
    fn rank_connected1209(&self, origin: Origin) -> std::collections::BTreeSet<Origin> {
        let mut connected = std::collections::BTreeSet::from([origin]);
        loop {
            let size = connected.len();
            for &(a, b) in &self.left_edges {
                if connected.contains(&a) {
                    connected.insert(b);
                }
                if connected.contains(&b) {
                    connected.insert(a);
                }
            }
            if connected.len() == size {
                return connected;
            }
        }
    }
    /// A shared activation bit and a single explicit output-key alphabet permit
    /// independently projected rank fibers on each live axis.
    pub fn fiber_rank1209(&self) -> bool {
        if self.left_output.is_empty()
            || self.live_left.is_empty()
            || self.shared_support1179.is_some()
            || self.sparse_exceptions1137()
        {
            return false;
        }
        let gate = self.rank_connected1209(self.left_gate);
        self.live_left.iter().all(|&axis| gate.contains(&(axis, 0)))
    }
    pub fn rank_axis_keys1209(&self, axis: usize) -> Vec<usize> {
        let source = self.live_left[axis];
        self.left_output
            .iter()
            .enumerate()
            .filter_map(|(i, &origin)| {
                self.rank_connected1209(origin)
                    .iter()
                    .any(|&(r, _)| r == source)
                    .then_some(i)
            })
            .collect()
    }
    pub fn rank_axis_local1209(&self, axis: usize) -> bool {
        self.fiber_rank1209() && self.rank_axis_keys1209(axis).len() == self.left_output.len()
    }
    pub fn local_rank1208(&self) -> bool {
        self.fiber_rank1209()
            && (0..self.live_left.len()).all(|axis| self.rank_axis_local1209(axis))
    }
    pub fn bilateral_signatures1138(&self) -> bool {
        self.shared_support1179.is_none()
            && self.sparse_exceptions1137()
            && self
                .right_output
                .iter()
                .any(|&(r, _)| r != self.right_output[0].0)
    }

    /// Fuse only exact local output partitions. Unpaired right roles are
    /// resolved by deterministic projected-value signature lookups.
    pub fn aligned_roles1138(&self) -> Vec<Option<usize>> {
        let mut left = vec![Vec::new(); self.right_start - self.left_start];
        let mut right = vec![Vec::new(); self.end - self.right_start];
        for (i, (&(l, _), &(r, _))) in self.left_output.iter().zip(&self.right_output).enumerate() {
            left[l - self.left_start].push(i);
            right[r - self.right_start].push(i);
        }
        left.iter()
            .map(|cols| {
                if cols.is_empty() {
                    None
                } else {
                    right.iter().position(|r| r == cols)
                }
            })
            .collect()
    }
    /// Columns of one right projection, ordered by the corresponding left
    /// coordinate. Repeated origins remain explicit until value validation.
    pub fn bilateral_columns1148(&self, axis: usize, right: usize) -> Vec<(usize, usize)> {
        let mut columns = self
            .left_output
            .iter()
            .zip(&self.right_output)
            .filter(|(l, r)| l.0 == self.left_start + axis && r.0 == right)
            .map(|(l, r)| (l.1, r.1))
            .collect::<Vec<_>>();
        columns.sort_unstable();
        columns
    }

    /// Multiple crossing factors may fuse only on a common projected
    /// alphabet. A first-axis local factor must be determined by its x key.
    /// Different crossing partitions still require a general contraction.
    pub fn bilateral_partitions1148(&self) -> Option<([Vec<usize>; 2], Vec<usize>)> {
        if self.right_start != self.left_start + 2
            || self.left_output.len() != self.right_output.len()
        {
            return None;
        }
        let mut local = [Vec::new(), Vec::new()];
        let mut overlap = Vec::new();
        for r in self.right_start..self.end {
            let mut mask = 0u8;
            for (l, right) in self.left_output.iter().zip(&self.right_output) {
                if right.0 == r {
                    let axis = l.0.checked_sub(self.left_start)?;
                    if axis >= 2 {
                        return None;
                    }
                    mask |= 1 << axis;
                }
            }
            match mask {
                1 => local[0].push(r),
                2 => local[1].push(r),
                3 => overlap.push(r),
                _ => return None,
            }
        }
        if let Some(&first) = overlap.first() {
            let key = |axis, r| {
                let mut k = self
                    .bilateral_columns1148(axis, r)
                    .into_iter()
                    .map(|(l, _)| l)
                    .collect::<Vec<_>>();
                k.dedup();
                k
            };
            let x = key(0, first);
            let y = key(1, first);
            if overlap
                .iter()
                .skip(1)
                .any(|&r| key(0, r) != x || key(1, r) != y)
            {
                return None;
            }
            if local[0]
                .iter()
                .any(|&r| key(0, r).iter().any(|c| x.binary_search(c).is_err()))
            {
                return None;
            }
        } else if local.iter().any(Vec::is_empty) {
            return None;
        }
        Some((local, overlap))
    }

    pub fn unpaired_roles1138(&self) -> Vec<usize> {
        let aligned = self.aligned_roles1138();
        (0..self.end - self.right_start)
            .filter(|r| {
                !aligned.contains(&Some(*r))
                    && self
                        .right_output
                        .iter()
                        .any(|&(i, _)| i == self.right_start + *r)
            })
            .collect()
    }

    /// Each unmatched partition observes only the automaton symbol class of
    /// its projected input, never the original payload as an equality key.
    pub fn lookup_symbols1139(&self) -> Vec<(usize, usize, Origin)> {
        self.unpaired_roles1138()
            .into_iter()
            .enumerate()
            .flat_map(|(lookup, r)| {
                self.right_output
                    .iter()
                    .enumerate()
                    .filter(move |(_, o)| o.0 == self.right_start + r)
                    .enumerate()
                    .map(move |(column, (i, _))| (lookup, column, self.left_output[i]))
            })
            .collect()
    }

    pub fn sparse_exceptions1137(&self) -> bool {
        self.left_output
            .iter()
            .any(|&(r, _)| r != self.left_output[0].0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuralRole1134 {
    pub kind: StructuralRoleKind1134,
    pub width: usize,
    pub optional: bool,
    pub predicates: Vec<(usize, i64)>,
    pub atom_predicates: Vec<(usize, ProductAtom1142)>,
    pub order_predicates: Vec<ProductOrderPredicate1185>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductOrderPredicate1185 {
    pub column: usize,
    pub codec: ProductWord1142,
    pub ordering: kernel_semantics::CompiledOrdering,
    pub bound: kernel_semantics::CanonicalOrderKey,
    pub comparison: OrderComparison,
}
impl ProductOrderPredicate1185 {
    pub fn keeps(&self, value: &Value) -> Result<bool, kernel_semantics::SemanticError> {
        let order = self.ordering.canonical_key(value)?.cmp(&self.bound);
        Ok(match self.comparison {
            OrderComparison::Less => order.is_lt(),
            OrderComparison::LessOrEqual => order.is_le(),
            OrderComparison::Greater => order.is_gt(),
            OrderComparison::GreaterOrEqual => order.is_ge(),
        })
    }
}

/// Consumed operand/probe roles are neutral in the enclosing expression.
/// Their unique neutral coordinate can be shared by nested cancellation cuts.
pub fn structural_consumed_roles1141(roles: &[StructuralRole1134]) -> Vec<bool> {
    let mut hidden = vec![false; roles.len()];
    for (i, axis) in roles.iter().enumerate() {
        match &axis.kind {
            StructuralRoleKind1134::WitnessSlice1170 { cut, .. } => {
                hidden[cut.start..cut.end].fill(true)
            }
            StructuralRoleKind1134::Reduction1171 { cut } => hidden[cut.start..cut.end].fill(true),
            StructuralRoleKind1134::TopKAxis1178 { cut } => {
                hidden[cut.reduction.start..cut.reduction.end].fill(true)
            }
            StructuralRoleKind1134::SetDifference1176 { start, .. } => hidden[*start..i].fill(true),
            StructuralRoleKind1134::Anti { probe_start, .. } => hidden[*probe_start..i].fill(true),
            StructuralRoleKind1134::Difference { left_role, .. } => {
                hidden[*left_role..i].fill(true)
            }
            StructuralRoleKind1134::RankSlice { cut, .. }
            | StructuralRoleKind1134::BilateralRankSlice1145 { cut, .. } => {
                hidden[cut.left_start..cut.end].fill(true)
            }
            _ => {}
        }
    }
    hidden
}

struct Shape {
    gate: Origin,
    output: Vec<Origin>,
    codecs: Vec<ProductWord1142>,
    equivalences: Vec<SemanticId>,
}

#[derive(Default)]
struct Compiler {
    roles: Vec<StructuralRole1134>,
    edges: Vec<(Origin, Origin)>,
    aliases: Vec<(SemanticId, usize)>,
    product: bool,
    choice: bool,
    anti: bool,
    rank_cut: bool,
    typed: bool,
    physical_set: bool,
    set_promotion: bool,
}

impl Compiler {
    fn prune_muxes(&mut self, output: &mut [Origin]) {
        if self.rank_cut {
            return;
        }
        let is_mux = |i: usize| matches!(self.roles[i].kind, StructuralRoleKind1134::Mux { .. });
        let mut live = self
            .roles
            .iter()
            .map(|r| {
                !matches!(r.kind, StructuralRoleKind1134::Mux { .. })
                    || !r.predicates.is_empty()
                    || !r.atom_predicates.is_empty()
                    || !r.order_predicates.is_empty()
            })
            .collect::<Vec<_>>();
        for &(i, _) in output.iter() {
            live[i] = true;
        }
        for role in &self.roles {
            match &role.kind {
                StructuralRoleKind1134::SemanticKey { source, .. } => live[*source] = true,
                StructuralRoleKind1134::Anti { right_key, .. } => live[right_key.0] = true,
                StructuralRoleKind1134::Difference { right_output, .. } => {
                    for &(r, _) in right_output {
                        live[r] = true;
                    }
                }
                _ => {}
            }
        }
        for &(l, r) in &self.edges {
            // An edge ending at an internal mux input belongs to its definition.
            if is_mux(r.0) && r.1 < 5 {
                continue;
            }
            live[l.0] = true;
            live[r.0] = true;
        }
        for i in (0..self.roles.len()).rev() {
            if live[i] {
                if let StructuralRoleKind1134::Mux { left, right } = self.roles[i].kind {
                    live[left.0] = true;
                    live[right.0] = true;
                }
            }
        }
        let mut next = 0;
        let ids = live
            .iter()
            .map(|&keep| {
                if keep {
                    let i = next;
                    next += 1;
                    Some(i)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let remap = |(i, c): Origin| ids[i].map(|r| (r, c));
        self.edges = self
            .edges
            .iter()
            .filter_map(|&(l, r)| Some((remap(l)?, remap(r)?)))
            .collect();
        self.roles = std::mem::take(&mut self.roles)
            .into_iter()
            .enumerate()
            .filter_map(|(i, mut role)| {
                ids[i]?;
                match &mut role.kind {
                    StructuralRoleKind1134::Mux { left, right } => {
                        *left = remap(*left)?;
                        *right = remap(*right)?;
                    }
                    StructuralRoleKind1134::SemanticKey { source, .. } => {
                        *source = ids[*source]?;
                    }
                    StructuralRoleKind1134::Anti {
                        left_key,
                        right_key,
                        right_gate,
                        probe_start,
                        probe_edges,
                    } => {
                        *left_key = remap(*left_key)?;
                        *right_key = remap(*right_key)?;
                        *right_gate = remap(*right_gate)?;
                        *probe_start = ids[*probe_start]?;
                        *probe_edges = probe_edges
                            .iter()
                            .filter_map(|&(l, r)| Some((remap(l)?, remap(r)?)))
                            .collect();
                    }
                    StructuralRoleKind1134::Difference {
                        left_role,
                        right_output,
                        right_gate,
                        probe_start,
                        probe_edges,
                        ..
                    } => {
                        *left_role = ids[*left_role]?;
                        for origin in right_output {
                            *origin = remap(*origin)?;
                        }
                        *right_gate = remap(*right_gate)?;
                        *probe_start = ids[*probe_start]?;
                        *probe_edges = probe_edges
                            .iter()
                            .filter_map(|&(l, r)| Some((remap(l)?, remap(r)?)))
                            .collect();
                    }
                    _ => {}
                }
                Some(role)
            })
            .collect();
        for origin in output {
            *origin = remap(*origin).expect("live output");
        }
    }
    fn role(&mut self, kind: StructuralRoleKind1134, width: usize, optional: bool) -> usize {
        let i = self.roles.len();
        self.roles.push(StructuralRole1134 {
            kind,
            width,
            optional,
            predicates: Vec::new(),
            atom_predicates: Vec::new(),
            order_predicates: Vec::new(),
        });
        i
    }

    fn equality_key1143(
        &mut self,
        shape: &Shape,
        column: usize,
        context: &SemanticContext,
        equivalence: SemanticId,
        optional: bool,
    ) -> Option<Origin> {
        let codec = shape.codecs.get(column)?;
        let source = *shape.output.get(column)?;
        let transform = codec.class_transform1144(context, equivalence)?;
        if !codec
            .class_transform1144(context, *shape.equivalences.get(column)?)?
            .refines(&transform)
        {
            return None;
        }
        if transform == ClassTransform1144::Identity {
            return Some(source);
        }
        self.semantic_factor1144(
            shape.gate,
            source.0,
            vec![(source.1, codec.clone(), transform)],
            optional,
        )
        .map(|v| v[0])
    }

    fn semantic_factor1144(
        &mut self,
        gate: Origin,
        source: usize,
        columns: Vec<(usize, ProductWord1142, ClassTransform1144)>,
        optional: bool,
    ) -> Option<Vec<Origin>> {
        // A physical scan owns its deterministic class coordinates directly.
        // Derived axes keep their existing graph factors; a scan needs no
        // extra role or raw-value equality edge to identify its own quotient.
        if let StructuralRoleKind1134::Scan {
            codecs, class_keys, ..
        } = &mut self.roles[source].kind
        {
            let mut out = Vec::with_capacity(columns.len());
            for (column, codec, transform) in columns {
                if column == 0 || codecs.get(column - 1) != Some(&codec) {
                    return None;
                }
                if transform == ClassTransform1144::Identity {
                    out.push((source, column));
                    continue;
                }
                let key = (column, codec, transform);
                let i = if let Some(i) = class_keys.iter().position(|k| k == &key) {
                    i
                } else {
                    let i = class_keys.len();
                    class_keys.push(key);
                    i
                };
                out.push((source, codecs.len() + 1 + i));
            }
            self.roles[source].width = codecs.len() + 1 + class_keys.len();
            return Some(out);
        }
        let n = columns.len();
        let i = if let Some(i) =
            self.roles
                .iter()
                .enumerate()
                .rev()
                .find_map(|(i, r)| match &r.kind {
                    StructuralRoleKind1134::SemanticKey {
                        source: s,
                        columns: c,
                    } if *s == source
                        && *c == columns
                        && r.optional == optional
                        && self.edges.contains(&(gate, (i, 0))) =>
                    {
                        Some(i)
                    }
                    _ => None,
                }) {
            i
        } else {
            let edges = columns
                .iter()
                .enumerate()
                .map(|(i, (c, ..))| ((source, *c), i + 1))
                .collect::<Vec<_>>();
            let i = self.role(
                StructuralRoleKind1134::SemanticKey { source, columns },
                1 + 2 * n,
                optional,
            );
            self.edges.push((gate, (i, 0)));
            self.edges
                .extend(edges.into_iter().map(|(o, c)| (o, (i, c))));
            i
        };
        Some((n + 1..=2 * n).map(|c| (i, c)).collect())
    }
    fn class_output1144(
        &mut self,
        shape: &Shape,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Vec<Origin>> {
        shape
            .equivalences
            .iter()
            .enumerate()
            .map(|(i, &eq)| self.equality_key1143(shape, i, context, eq, optional))
            .collect()
    }
    fn local_class_output1144(
        &mut self,
        shape: &Shape,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Vec<Origin>> {
        let mut groups = std::collections::BTreeMap::<
            usize,
            Vec<(usize, usize, ProductWord1142, ClassTransform1144)>,
        >::new();
        for (i, &(axis, col)) in shape.output.iter().enumerate() {
            let codec = shape.codecs.get(i)?;
            let transform = codec.class_transform1144(context, *shape.equivalences.get(i)?)?;
            groups
                .entry(axis)
                .or_default()
                .push((i, col, codec.clone(), transform));
        }
        let mut output = shape.output.clone();
        for (axis, cols) in groups {
            if cols
                .iter()
                .all(|(_, _, _, t)| *t == ClassTransform1144::Identity)
            {
                continue;
            }
            let factor = self.semantic_factor1144(
                shape.gate,
                axis,
                cols.iter()
                    .map(|(_, c, k, t)| (*c, k.clone(), t.clone()))
                    .collect(),
                optional,
            )?;
            for ((i, ..), o) in cols.into_iter().zip(factor) {
                output[i] = o;
            }
        }
        Some(output)
    }

    fn rank_difference(
        &mut self,
        a: Shape,
        left_start: usize,
        edge_start: usize,
        right: &RelExpr,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        let raw_output = a.output.clone();
        let left_output = self.local_class_output1144(&a, context, true)?;
        let sparse = left_output
            .first()
            .is_some_and(|&(origin, _)| left_output.iter().any(|&(r, _)| r != origin));
        let right_start = self.roles.len();
        let hidden = structural_consumed_roles1141(&self.roles);
        let live_left = (left_start..right_start)
            .filter(|&r| !hidden[r])
            .collect::<Vec<_>>();
        let left_edges = self.edges[edge_start..].to_vec();
        let edge_start = self.edges.len();
        let b = self.walk(right, context, true)?;
        if a.codecs != b.codecs || a.equivalences != b.equivalences {
            return None;
        }
        let right_output = self.local_class_output1144(&b, context, true)?;
        let semantic = left_output != a.output || right_output != b.output;
        let end = self.roles.len();
        let mut cut = StructuralDifference1136 {
            left_start,
            live_left,
            right_start,
            end,
            left_gate: a.gate,
            right_gate: b.gate,
            left_output,
            right_output,
            left_edges,
            right_edges: self.edges[edge_start..].to_vec(),
            shared_support1179: None,
        };
        let bilateral = cut.bilateral_signatures1138();
        if semantic && bilateral && self.aligned_bilateral_geometry1145(&cut).is_some() {
            return self.aligned_bilateral1145(a, raw_output, Arc::new(cut), optional);
        }
        if cut.left_output.is_empty()
            || bilateral
                && (semantic
                    || !(left_start..end)
                        .all(|i| matches!(self.roles[i].kind, StructuralRoleKind1134::Scan { .. })))
        {
            cut.shared_support1179 =
                Some(structural_consumed_roles1141(&self.roles)[left_start..end].to_vec());
        }
        let cut = Arc::new(cut);
        let bilateral = cut.bilateral_signatures1138();
        self.rank_cut = true;
        let lookup_symbols = if bilateral {
            cut.lookup_symbols1139()
        } else {
            Vec::new()
        };
        let remap = |(r, c): Origin| (cut.live_left.binary_search(&r).map_or(r, |i| end + i), c);
        // Physical axes remain the checkpoint authority; derived axes preserve
        // their order and provenance and append only a cancellation bin.
        for &source in &cut.live_left {
            let old = &self.roles[source];
            let leaf = match old.kind {
                StructuralRoleKind1134::Scan { leaf, .. } => Some(leaf),
                StructuralRoleKind1134::Difference { left_leaf, .. } => Some(left_leaf),
                StructuralRoleKind1134::RankSlice { leaf, .. } => leaf,
                StructuralRoleKind1134::WitnessSlice1170 { leaf, .. }
                | StructuralRoleKind1134::TopKSlice1178 { leaf, .. } => leaf,
                StructuralRoleKind1134::BilateralRankSlice1145 { leaf, .. } => Some(leaf),
                _ => None,
            };
            let axis = cut.live_left.binary_search(&source).ok()?;
            let width = old.width
                + 1
                + usize::from(cut.fiber_rank1209() && !cut.rank_axis_local1209(axis))
                + usize::from(bilateral)
                + lookup_symbols
                    .iter()
                    .filter(|(_, _, o)| o.0 == source)
                    .count();
            self.role(
                StructuralRoleKind1134::RankSlice {
                    cut: Arc::clone(&cut),
                    source,
                    leaf,
                },
                width,
                true,
            );
        }
        self.edges
            .extend(cut.left_edges.iter().map(|&(l, r)| (remap(l), remap(r))));
        let map = self.role(
            StructuralRoleKind1134::RankClass {
                cut: Arc::clone(&cut),
            },
            if sparse { 3 } else { 3 + cut.left_output.len() },
            optional,
        );
        self.edges.push((cut.left_gate, (map, 2)));
        self.edges.push((cut.right_gate, (map, 2)));
        self.edges.push((remap(cut.left_gate), (map, 0)));
        if sparse {
            let mut previous = None;
            let mut symbols = if bilateral {
                cut.live_left
                    .iter()
                    .map(|&r| remap((r, self.roles[r].width)))
                    .collect::<Vec<_>>()
            } else {
                cut.left_output.iter().copied().map(remap).collect()
            };
            if bilateral {
                for (lookup, right_role) in cut.unpaired_roles1138().into_iter().enumerate() {
                    let mut previous = None;
                    for (column, (i, _)) in cut
                        .right_output
                        .iter()
                        .enumerate()
                        .filter(|(_, o)| o.0 == cut.right_start + right_role)
                        .enumerate()
                    {
                        let symbol = self.role(
                            StructuralRoleKind1134::RankLookupSymbol {
                                cut: Arc::clone(&cut),
                                lookup,
                                column,
                            },
                            3,
                            optional,
                        );
                        let transition = self.role(
                            StructuralRoleKind1134::RankLookupTransition {
                                cut: Arc::clone(&cut),
                                lookup,
                                column,
                            },
                            4,
                            optional,
                        );
                        let source = cut.left_output[i].0;
                        let annotation = lookup_symbols
                            .iter()
                            .filter(|(_, _, o)| o.0 == source)
                            .position(|&(l, c, _)| l == lookup && c == column)?;
                        let key = remap((source, self.roles[source].width + 1 + annotation));
                        self.edges.extend([
                            ((map, 0), (symbol, 0)),
                            ((map, 0), (transition, 0)),
                            (key, (symbol, 1)),
                            ((symbol, 2), (transition, 2)),
                        ]);
                        if let Some(p) = previous {
                            self.edges.push(((p, 3), (transition, 1)));
                        }
                        previous = Some(transition);
                    }
                    symbols.push((previous?, 3));
                }
            }
            for (column, &o) in symbols.iter().enumerate() {
                let symbol = self.role(
                    StructuralRoleKind1134::RankSymbol {
                        cut: Arc::clone(&cut),
                        column,
                    },
                    3,
                    optional,
                );
                let transition = self.role(
                    StructuralRoleKind1134::RankTransition {
                        cut: Arc::clone(&cut),
                        column,
                    },
                    4,
                    optional,
                );
                self.edges.extend([
                    ((map, 0), (symbol, 0)),
                    ((map, 0), (transition, 0)),
                    (o, (symbol, 1)),
                    ((symbol, 2), (transition, 2)),
                ]);
                if let Some(p) = previous {
                    self.edges.push(((p, 3), (transition, 1)));
                }
                previous = Some(transition);
            }
            self.edges.push(((previous?, 3), (map, 1)));
        } else {
            for (i, &o) in cut.left_output.iter().enumerate() {
                self.edges.push((remap(o), (map, 3 + i)));
            }
        }
        let mut prev = None;
        let fiber_rank = cut.fiber_rank1209();
        for (axis, &source) in cut.live_left.iter().enumerate() {
            let local_rank = cut.rank_axis_local1209(axis);
            let bin = (!local_rank).then(|| {
                self.role(
                    StructuralRoleKind1134::RankBin {
                        cut: Arc::clone(&cut),
                        axis,
                    },
                    3 + usize::from(fiber_rank),
                    optional,
                )
            });
            let guard = self.role(
                StructuralRoleKind1134::RankGuard {
                    cut: Arc::clone(&cut),
                    axis,
                },
                5 + if fiber_rank && !local_rank {
                    cut.left_output.len()
                } else {
                    0
                },
                optional,
            );
            let slice = remap((source, 0)).0;
            self.edges
                .extend([((map, 0), (guard, 0)), ((map, 1), (guard, 1))]);
            if let Some(bin) = bin {
                self.edges.extend([
                    ((map, 0), (bin, 0)),
                    ((slice, self.roles[slice].width - 1), (bin, 1)),
                    ((bin, 2), (guard, 2)),
                ]);
                if fiber_rank {
                    self.edges
                        .push(((slice, self.roles[slice].width - 2), (bin, 3)));
                    self.edges
                        .extend((0..cut.left_output.len()).map(|i| ((map, 3 + i), (guard, 5 + i))));
                }
            } else {
                self.edges
                    .push(((slice, self.roles[slice].width - 1), (guard, 2)));
            }
            if let Some(p) = prev {
                self.edges.push(((p, 4), (guard, 3)));
            }
            prev = Some(guard);
        }
        let output = if sparse || semantic {
            raw_output.iter().copied().map(remap).collect()
        } else {
            (3..self.roles[map].width).map(|c| (map, c)).collect()
        };
        Some(Shape {
            gate: (map, 0),
            output,
            codecs: a.codecs,
            equivalences: a.equivalences,
        })
    }

    /// Direct left axes with determining projected classes. Compare the
    /// complete equality relation (including repeated projected origins),
    /// not the particular spanning edges used by the two expressions.
    fn aligned_bilateral_geometry1145(&self, cut: &StructuralDifference1136) -> Option<bool> {
        if cut.live_left != [cut.left_start, cut.left_start + 1]
            || cut.right_start != cut.left_start + 2
            || cut.end < cut.right_start + 2
        {
            return None;
        }
        if !(cut.left_start..cut.end)
            .all(|i| matches!(self.roles[i].kind, StructuralRoleKind1134::Scan { .. }))
        {
            return None;
        }
        let (_, overlap) = cut.bilateral_partitions1148()?;
        let crossing = !overlap.is_empty();
        let predicate = |edges: &[(Origin, Origin)],
                         output: &[Origin],
                         start: usize,
                         end: usize,
                         gate: Origin| {
            fn root(parent: &[usize], mut i: usize) -> usize {
                while parent[i] != i {
                    i = parent[i];
                }
                i
            }
            fn unite(parent: &mut [usize], i: usize, j: usize) {
                let i = root(parent, i);
                let j = root(parent, j);
                parent[i.max(j)] = i.min(j);
            }
            if gate.1 != 0 || gate.0 < start || gate.0 >= end {
                return None;
            }
            let mut active = (0..end - start).collect::<Vec<_>>();
            let mut classes = (0..output.len()).collect::<Vec<_>>();
            let mut origins = std::collections::BTreeMap::new();
            for (i, &o) in output.iter().enumerate() {
                if o.0 < start || o.0 >= end || o.1 == 0 {
                    return None;
                }
                if let Some(j) = origins.insert(o, i) {
                    unite(&mut classes, i, j);
                }
            }
            for &(l, r) in edges {
                if l.0 < start || l.0 >= end || r.0 < start || r.0 >= end {
                    return None;
                }
                if l.1 == 0 && r.1 == 0 {
                    unite(&mut active, l.0 - start, r.0 - start);
                    continue;
                }
                unite(&mut classes, *origins.get(&l)?, *origins.get(&r)?);
            }
            if (0..active.len()).any(|i| root(&active, i) != root(&active, gate.0 - start)) {
                return None;
            }
            Some(
                (0..classes.len())
                    .map(|i| root(&classes, i))
                    .collect::<Vec<_>>(),
            )
        };
        if predicate(
            &cut.left_edges,
            &cut.left_output,
            cut.left_start,
            cut.right_start,
            cut.left_gate,
        )? != predicate(
            &cut.right_edges,
            &cut.right_output,
            cut.right_start,
            cut.end,
            cut.right_gate,
        )? {
            return None;
        }
        Some(crossing)
    }

    fn aligned_bilateral1145(
        &mut self,
        a: Shape,
        raw_output: Vec<Origin>,
        cut: Arc<StructuralDifference1136>,
        optional: bool,
    ) -> Option<Shape> {
        let crossing = self.aligned_bilateral_geometry1145(&cut)?;
        self.rank_cut = true;
        let remap = |(r, c): Origin| (cut.end + r - cut.left_start, c);
        for axis in 0..2 {
            let source = cut.left_start + axis;
            let StructuralRoleKind1134::Scan { leaf, .. } = self.roles[source].kind else {
                return None;
            };
            let width = self.roles[source].width
                + if axis == 0 {
                    2
                } else {
                    1 + usize::from(crossing)
                };
            self.role(
                StructuralRoleKind1134::BilateralRankSlice1145 {
                    cut: Arc::clone(&cut),
                    axis,
                    leaf,
                },
                width,
                true,
            );
        }
        self.edges
            .extend(cut.left_edges.iter().map(|&(l, r)| (remap(l), remap(r))));
        let node = self.role(
            StructuralRoleKind1134::BilateralRankNode1145 {
                cut: Arc::clone(&cut),
            },
            3,
            optional,
        );
        let threshold = self.role(
            StructuralRoleKind1134::BilateralRankThreshold1145 {
                cut: Arc::clone(&cut),
            },
            5,
            optional,
        );
        let left = cut.end;
        let right = cut.end + 1;
        let b1 = self.roles[left].width - 2;
        let rank = self.roles[left].width - 1;
        let signature = self.roles[right].width - 1 - usize::from(crossing);
        self.edges.extend([
            (cut.left_gate, (threshold, 1)),
            (cut.right_gate, (threshold, 1)),
            ((left, 0), (threshold, 0)),
            ((right, 0), (threshold, 0)),
            ((node, 0), (threshold, 0)),
            ((right, signature), (threshold, 3)),
            ((left, rank), (node, 1)),
            ((node, 2), (threshold, 4)),
        ]);
        if crossing {
            let member = self.role(
                StructuralRoleKind1134::BilateralOverlapNode1147 {
                    cut: Arc::clone(&cut),
                },
                3,
                optional,
            );
            let frequency = self.role(
                StructuralRoleKind1134::BilateralOverlapFrequency1147 {
                    cut: Arc::clone(&cut),
                },
                4,
                optional,
            );
            self.edges.extend([
                ((threshold, 0), (member, 0)),
                ((threshold, 0), (frequency, 0)),
                ((left, b1), (frequency, 1)),
                ((right, signature + 1), (member, 1)),
                ((member, 2), (frequency, 2)),
                ((frequency, 3), (threshold, 2)),
            ]);
        } else {
            self.edges.push(((left, b1), (threshold, 2)));
        }
        Some(Shape {
            gate: (threshold, 0),
            output: raw_output.into_iter().map(remap).collect(),
            codecs: a.codecs,
            equivalences: a.equivalences,
        })
    }

    fn first_witness1146(
        &mut self,
        input: &RelExpr,
        equivalences: &[SemanticId],
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        let start = self.roles.len();
        let edge_start = self.edges.len();
        let mut shape = self.walk(input, context, true)?;
        let operand_end = self.roles.len();
        if shape.output.len() != equivalences.len() {
            return None;
        }
        let scan_only = operand_end > start
            && (start..operand_end).all(|i| {
                matches!(
                    self.roles[i].kind,
                    StructuralRoleKind1134::Scan {
                        first_witness: None,
                        ..
                    }
                )
            });
        let output = equivalences
            .iter()
            .enumerate()
            .map(|(i, &eq)| self.equality_key1143(&shape, i, context, eq, true))
            .collect::<Option<Vec<_>>>()?;
        let end = self.roles.len();
        if !scan_only || end != operand_end || output.is_empty() {
            let hidden = structural_consumed_roles1141(&self.roles)[start..end].to_vec();
            let geometry = FirstWitnessGeometry1174::Reduction(ReductionCut1171 {
                start,
                end,
                gate: shape.gate,
                edges: self.edges[edge_start..].to_vec(),
                hidden,
                keys: output,
                raw: shape.output.clone(),
                result: ReductionResult1174::Quotient,
            });
            return self.first_witness_slices1174(
                shape,
                start,
                end,
                geometry,
                equivalences,
                optional,
            );
        }
        let mut keys = vec![Vec::new(); end - start];
        let mut equalities = vec![Vec::new(); end - start];
        for &(r, c) in &output {
            if r < start || r >= end || c == 0 {
                return None;
            }
            keys[r - start].push(c);
        }
        // A raw coordinate determines every semantic annotation of that raw
        // column. A finer semantic key determines a coarser annotation.
        let determines = |r: usize, key: usize, target: usize| {
            if key == target {
                return true;
            }
            let StructuralRoleKind1134::Scan {
                codecs, class_keys, ..
            } = &self.roles[r].kind
            else {
                return false;
            };
            let annotation = |c: usize| -> Option<(usize, &ClassTransform1144)> {
                if c == 0 {
                    return None;
                }
                if c <= codecs.len() {
                    return Some((c, &ClassTransform1144::Identity));
                }
                let (raw, _, transform) = class_keys.get(c - codecs.len() - 1)?;
                Some((*raw, transform))
            };
            match (annotation(key), annotation(target)) {
                (Some((a, finer)), Some((b, coarser))) => a == b && finer.refines(coarser),
                _ => false,
            }
        };
        let mut local = true;
        for &((l, lc), (r, rc)) in &self.edges[edge_start..] {
            if l < start || l >= end || r < start || r >= end {
                return None;
            }
            if l == r {
                equalities[l - start].push((lc, rc));
                continue;
            }
            if lc == 0 && rc == 0 {
                continue;
            }
            if !keys[l - start].iter().any(|&c| determines(l, c, lc))
                || !keys[r - start].iter().any(|&c| determines(r, c, rc))
            {
                local = false;
            }
        }
        if !local {
            let geometry = self
                .first_witness_tree_geometry1170(&shape, start, end, edge_start, &keys, equalities)
                .unwrap_or_else(|| {
                    FirstWitnessGeometry1174::Reduction(ReductionCut1171 {
                        start,
                        end,
                        gate: shape.gate,
                        edges: self.edges[edge_start..].to_vec(),
                        hidden: vec![false; end - start],
                        keys: output,
                        raw: shape.output.clone(),
                        result: ReductionResult1174::Quotient,
                    })
                });
            return self.first_witness_slices1174(
                shape,
                start,
                end,
                geometry,
                equivalences,
                optional,
            );
        }
        for ((axis, mut columns), equalities) in
            self.roles[start..end].iter_mut().zip(keys).zip(equalities)
        {
            columns.sort_unstable();
            columns.dedup();
            let StructuralRoleKind1134::Scan { first_witness, .. } = &mut axis.kind else {
                return None;
            };
            *first_witness = Some(FirstWitness1146 {
                columns,
                equalities,
            });
            axis.optional = optional;
        }
        shape.equivalences = equivalences.to_vec();
        self.anti = true;
        Some(shape)
    }

    fn first_witness_tree_geometry1170(
        &self,
        shape: &Shape,
        start: usize,
        end: usize,
        edge_start: usize,
        keys: &[Vec<usize>],
        equalities: Vec<Vec<(usize, usize)>>,
    ) -> Option<FirstWitnessGeometry1174> {
        let n = end - start;
        let visible = keys.iter().position(|k| !k.is_empty())?;
        if keys
            .iter()
            .enumerate()
            .any(|(i, k)| i != visible && !k.is_empty())
            || shape.output.iter().any(|&(r, _)| r != start + visible)
        {
            return None;
        }
        let mut adjacency =
            vec![std::collections::BTreeMap::<usize, Vec<(usize, usize)>>::new(); n];
        for &((l, lc), (r, rc)) in &self.edges[edge_start..] {
            if l == r || lc == 0 && rc == 0 {
                continue;
            }
            if lc == 0 || rc == 0 {
                return None;
            }
            adjacency[l - start]
                .entry(r - start)
                .or_default()
                .push((lc, rc));
            adjacency[r - start]
                .entry(l - start)
                .or_default()
                .push((rc, lc));
        }
        if adjacency.iter().map(|m| m.len()).sum::<usize>() != 2 * (n - 1) {
            return None;
        }
        let mut children = vec![Vec::new(); n];
        let mut seen = vec![false; n];
        seen[visible] = true;
        let mut pending = vec![visible];
        while let Some(parent) = pending.pop() {
            for (&child, columns) in &adjacency[parent] {
                if seen[child] {
                    continue;
                }
                seen[child] = true;
                pending.push(child);
                children[parent].push((child, columns.clone()));
            }
        }
        if seen.iter().any(|&v| !v) {
            return None;
        }
        Some(FirstWitnessGeometry1174::Tree {
            visible,
            keys: keys[visible].clone(),
            equalities,
            children,
        })
    }

    fn first_witness_slices1174(
        &mut self,
        mut shape: Shape,
        start: usize,
        end: usize,
        geometry: FirstWitnessGeometry1174,
        equivalences: &[SemanticId],
        optional: bool,
    ) -> Option<Shape> {
        let hidden = structural_consumed_roles1141(&self.roles);
        let sources = (start..end)
            .filter(|&source| !hidden[source])
            .collect::<Vec<_>>();
        let first = *sources.first()?;
        let remap = |(r, c): Origin| Some((end + sources.binary_search(&r).ok()?, c));
        let output = shape
            .output
            .iter()
            .copied()
            .map(remap)
            .collect::<Option<Vec<_>>>()?;
        let cut = Arc::new(FirstWitnessCut1170 {
            start,
            end,
            geometry,
        });
        self.rank_cut = true;
        self.anti = true;
        for &source in &sources {
            let leaf = match self.roles[source].kind {
                StructuralRoleKind1134::Scan { leaf, .. }
                | StructuralRoleKind1134::BilateralRankSlice1145 { leaf, .. } => Some(leaf),
                StructuralRoleKind1134::Difference { left_leaf, .. } => Some(left_leaf),
                StructuralRoleKind1134::RankSlice { leaf, .. }
                | StructuralRoleKind1134::WitnessSlice1170 { leaf, .. }
                | StructuralRoleKind1134::TopKSlice1178 { leaf, .. } => leaf,
                _ => None,
            };
            if !self.roles[source].optional {
                return None;
            }
            self.role(
                StructuralRoleKind1134::WitnessSlice1170 {
                    cut: Arc::clone(&cut),
                    source,
                    leaf,
                },
                self.roles[source].width + 2,
                optional,
            );
        }
        // Consumed roles retain the sole checkpoint authority. All live
        // slices share a witness rank, including inactive Union branches.
        self.edges
            .push((shape.gate, (end, self.roles[first].width + 1)));
        for (i, &source) in sources.iter().enumerate().skip(1) {
            self.edges.push(((end, 0), (end + i, 0)));
            self.edges.push((
                (end, self.roles[first].width),
                (end + i, self.roles[source].width),
            ));
        }
        shape.gate = (end, 0);
        shape.output = output;
        shape.equivalences = equivalences.to_vec();
        Some(shape)
    }

    fn top_k1178(
        &mut self,
        input: &RelExpr,
        column: usize,
        ordering: SemanticId,
        direction: crate::OrderDirection,
        k: usize,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        let start = self.roles.len();
        let edge_start = self.edges.len();
        let mut shape = self.walk(input, context, true)?;
        let key = *shape.output.get(column)?;
        let codec = shape.codecs.get(column)?.clone();
        let ordering = compile_product_ordering1185(
            &codec,
            context,
            ordering,
            *shape.equivalences.get(column)?,
        )?;
        let end = self.roles.len();
        let hidden = structural_consumed_roles1141(&self.roles)[start..end].to_vec();
        let sources = (start..end)
            .filter(|&i| !hidden[i - start])
            .collect::<Vec<_>>();
        if sources.is_empty()
            || self.roles[start..end].iter().any(|r| !r.optional)
            || !sources.contains(&key.0)
        {
            return None;
        }
        let remap = |(r, c): Origin| {
            sources
                .binary_search(&r)
                .map_or((r, c), |i| (end + 1 + i, c + 1))
        };
        let edges = self.edges[edge_start..].to_vec();
        let cut = Arc::new(TopKCut1178 {
            reduction: ReductionCut1171 {
                start,
                end,
                gate: shape.gate,
                edges: edges.clone(),
                hidden,
                keys: vec![key],
                raw: vec![key],
                result: ReductionResult1174::Count,
            },
            output_roles: shape.output.iter().map(|o| o.0).collect(),
            codec,
            ordering,
            direction,
            k,
        });
        let primary = self.role(
            StructuralRoleKind1134::TopKAxis1178 {
                cut: Arc::clone(&cut),
            },
            3,
            optional,
        );
        self.edges.push((shape.gate, (primary, 1)));
        self.edges.push((remap(shape.gate), (primary, 0)));
        for (l, r) in edges {
            if sources.contains(&l.0) || sources.contains(&r.0) {
                self.edges.push((remap(l), remap(r)));
            }
        }
        for &source in &sources {
            let old = &self.roles[source];
            let leaf = match old.kind {
                StructuralRoleKind1134::Scan { leaf, .. }
                | StructuralRoleKind1134::BilateralRankSlice1145 { leaf, .. } => Some(leaf),
                StructuralRoleKind1134::Difference { left_leaf, .. } => Some(left_leaf),
                StructuralRoleKind1134::RankSlice { leaf, .. }
                | StructuralRoleKind1134::WitnessSlice1170 { leaf, .. }
                | StructuralRoleKind1134::TopKSlice1178 { leaf, .. } => leaf,
                _ => None,
            };
            let ranked = source == key.0;
            let width = old.width + 1 + usize::from(ranked);
            let role = self.role(
                StructuralRoleKind1134::TopKSlice1178 {
                    cut: Arc::clone(&cut),
                    source,
                    leaf,
                },
                width,
                optional,
            );
            self.edges.push(((primary, 0), (role, 0)));
            if ranked {
                self.edges.push(((primary, 2), (role, width - 1)));
            }
        }
        shape.output = shape.output.into_iter().map(remap).collect();
        shape.gate = (primary, 0);
        self.rank_cut = true;
        self.anti = true;
        Some(shape)
    }

    fn reduction1171(
        &mut self,
        input: &RelExpr,
        columns: &[usize],
        equivalences: &[SemanticId],
        aggregate: Option<&crate::AggregateSpec>,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        if columns.len() != equivalences.len() {
            return None;
        }
        let start = self.roles.len();
        let edge_start = self.edges.len();
        let shape = self.walk(input, context, true)?;
        self.reduce_shape1176(
            shape,
            start,
            edge_start,
            columns,
            equivalences,
            aggregate,
            context,
            optional,
        )
    }

    fn reduce_shape1176(
        &mut self,
        shape: Shape,
        start: usize,
        edge_start: usize,
        columns: &[usize],
        equivalences: &[SemanticId],
        aggregate: Option<&crate::AggregateSpec>,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        let keys = columns
            .iter()
            .zip(equivalences)
            .map(|(&c, &e)| self.equality_key1143(&shape, c, context, e, true))
            .collect::<Option<Vec<_>>>()?;
        let raw = columns
            .iter()
            .map(|&c| shape.output.get(c).copied())
            .collect::<Option<Vec<_>>>()?;
        let mut codecs = columns
            .iter()
            .map(|&c| shape.codecs.get(c).cloned())
            .collect::<Option<Vec<_>>>()?;
        let (result, output_aggregate) = match aggregate {
            None => (ReductionResult1174::Quotient, None),
            Some(crate::AggregateSpec::Count { result_equivalence }) => (
                ReductionResult1174::Count,
                Some((ProductWord1142::I64, *result_equivalence)),
            ),
            Some(crate::AggregateSpec::ExactF64Sum {
                value_column,
                result_equivalence,
            }) => {
                if shape.codecs.get(*value_column) != Some(&ProductWord1142::F64) {
                    return None;
                }
                (
                    ReductionResult1174::Sum(*shape.output.get(*value_column)?),
                    Some((ProductWord1142::F64, *result_equivalence)),
                )
            }
        };
        if output_aggregate
            .as_ref()
            .is_some_and(|(codec, eq)| !codec.exact(context, *eq))
        {
            return None;
        }
        let end = self.roles.len();
        if end == start || self.roles[start..end].iter().any(|r| !r.optional) {
            return None;
        }
        let hidden = structural_consumed_roles1141(&self.roles)[start..end].to_vec();
        let gate = shape.gate;
        let cut = Arc::new(ReductionCut1171 {
            start,
            end,
            gate,
            edges: self.edges[edge_start..].to_vec(),
            hidden,
            keys,
            raw,
            result,
        });
        self.rank_cut = true;
        self.anti = true;
        let width = columns.len() + 2 + usize::from(output_aggregate.is_some());
        let role = self.role(
            StructuralRoleKind1134::Reduction1171 { cut },
            width,
            optional,
        );
        // The consumed operand is uniquely neutral in the outer graph.
        // Column 1 is the neutral connector; column 0 is the result gate.
        self.edges.push((gate, (role, 1)));
        let mut eqs = equivalences.to_vec();
        if let Some((codec, eq)) = output_aggregate {
            codecs.push(codec);
            eqs.push(eq);
        }
        Some(Shape {
            gate: (role, 0),
            output: (2..width).map(|c| (role, c)).collect(),
            codecs,
            equivalences: eqs,
        })
    }

    fn quotient_shape1176(
        &mut self,
        shape: Shape,
        start: usize,
        edge_start: usize,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        let columns = (0..shape.output.len()).collect::<Vec<_>>();
        let equivalences = shape.equivalences.clone();
        self.reduce_shape1176(
            shape,
            start,
            edge_start,
            &columns,
            &equivalences,
            None,
            context,
            optional,
        )
    }

    // A terminal quotient already owns one representative per semantic tuple.
    // Do not contract it again merely to feed another Set operator.
    fn set_axis1176(
        &mut self,
        shape: Shape,
        start: usize,
        edge_start: usize,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        let role = shape.gate.0;
        if shape.gate.1 == 0
            && role + 1 == self.roles.len()
            && matches!(
                self.roles[role].kind,
                StructuralRoleKind1134::Reduction1171 { .. }
                    | StructuralRoleKind1134::SetDifference1176 { .. }
            )
            && shape
                .output
                .iter()
                .copied()
                .eq((2..self.roles[role].width).map(|c| (role, c)))
        {
            self.roles[role].optional = optional;
            return Some(shape);
        }
        self.quotient_shape1176(shape, start, edge_start, context, optional)
    }

    fn set_difference1176(
        &mut self,
        left: &RelExpr,
        right: &RelExpr,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        let start = self.roles.len();
        let edge_start = self.edges.len();
        let a = self.walk(left, context, true)?;
        let a = self.set_axis1176(a, start, edge_start, context, true)?;
        let right_start = self.roles.len();
        let edge_start = self.edges.len();
        let b = self.walk(right, context, true)?;
        let b = self.set_axis1176(b, right_start, edge_start, context, true)?;
        if a.codecs != b.codecs || a.equivalences != b.equivalences {
            return None;
        }
        let columns = a
            .codecs
            .iter()
            .zip(&a.equivalences)
            .map(|(codec, &eq)| Some((codec.clone(), codec.class_transform1144(context, eq)?)))
            .collect::<Option<Vec<_>>>()?;
        let width = 2 + columns.len();
        let role = self.role(
            StructuralRoleKind1134::SetDifference1176 {
                start,
                left: a.gate.0,
                right: b.gate.0,
                columns,
            },
            width,
            optional,
        );
        self.edges
            .extend([(a.gate, (role, 1)), (b.gate, (role, 1))]);
        self.rank_cut = true;
        self.anti = true;
        Some(Shape {
            gate: (role, 0),
            output: (2..width).map(|c| (role, c)).collect(),
            codecs: a.codecs,
            equivalences: a.equivalences,
        })
    }

    fn walk(&mut self, expr: &RelExpr, context: &SemanticContext, optional: bool) -> Option<Shape> {
        if matches!(expr, RelExpr::Project { .. } | RelExpr::Union { .. })
            && set_semantics1176(expr, context) == Some(true)
        {
            let start = self.roles.len();
            let edge_start = self.edges.len();
            let shape = self.walk_raw1176(expr, context, true)?;
            return self.quotient_shape1176(shape, start, edge_start, context, optional);
        }
        self.walk_raw1176(expr, context, optional)
    }

    fn walk_raw1176(
        &mut self,
        expr: &RelExpr,
        context: &SemanticContext,
        optional: bool,
    ) -> Option<Shape> {
        match expr {
            RelExpr::TopKWithTies {
                input,
                column,
                ordering,
                direction,
                k,
            } => self.top_k1178(input, *column, *ordering, *direction, *k, context, optional),
            RelExpr::Group {
                input,
                group_columns,
                group_equivalences,
                aggregate,
            } => self.reduction1171(
                input,
                group_columns,
                group_equivalences,
                Some(aggregate),
                context,
                optional,
            ),
            RelExpr::Distinct {
                input,
                column_equivalences,
            } => self.reduction1171(
                input,
                &(0..column_equivalences.len()).collect::<Vec<_>>(),
                column_equivalences,
                None,
                context,
                optional,
            ),
            RelExpr::PromoteToBag(input) => match input.as_ref() {
                RelExpr::Distinct {
                    input,
                    column_equivalences,
                } => self.first_witness1146(input, column_equivalences, context, optional),
                RelExpr::Group {
                    input,
                    group_columns,
                    group_equivalences,
                    aggregate,
                } => self.reduction1171(
                    input,
                    group_columns,
                    group_equivalences,
                    Some(aggregate),
                    context,
                    optional,
                ),
                _ => {
                    self.set_promotion = true;
                    self.walk(input, context, optional)
                }
            },
            RelExpr::Scan(relation) => {
                let def = context.schema.relation(*relation)?;
                let column_equivalences = match &def.semantics {
                    RelationSemantics::Bag {
                        column_equivalences,
                    } => column_equivalences,
                    RelationSemantics::Set {
                        column_equivalences,
                    } => {
                        self.physical_set = true;
                        column_equivalences
                    }
                };
                if def.columns.len() != column_equivalences.len() {
                    return None;
                }
                let codecs = def
                    .columns
                    .iter()
                    .zip(column_equivalences)
                    .map(|(t, &e)| {
                        let codec = ProductWord1142::from_type(t)?;
                        codec.class_transform1144(context, e)?;
                        Some(codec)
                    })
                    .collect::<Option<Vec<_>>>()?;
                self.typed |= codecs.iter().any(|c| *c != ProductWord1142::I64);
                let leaf = self.aliases.len();
                self.aliases.push((*relation, 0));
                let i = self.role(
                    StructuralRoleKind1134::Scan {
                        relation: *relation,
                        leaf,
                        codecs: codecs.clone(),
                        class_keys: Vec::new(),
                        first_witness: None,
                    },
                    def.columns.len() + 1,
                    optional,
                );
                Some(Shape {
                    gate: (i, 0),
                    output: (1..=def.columns.len()).map(|c| (i, c)).collect(),
                    codecs,
                    equivalences: column_equivalences.clone(),
                })
            }
            RelExpr::Project { input, columns } => {
                let mut s = self.walk(input, context, optional)?;
                s.output = columns
                    .iter()
                    .map(|&i| s.output.get(i).copied())
                    .collect::<Option<_>>()?;
                s.codecs = columns
                    .iter()
                    .map(|&i| s.codecs.get(i).cloned())
                    .collect::<Option<_>>()?;
                s.equivalences = columns
                    .iter()
                    .map(|&i| s.equivalences.get(i).copied())
                    .collect::<Option<_>>()?;
                Some(s)
            }
            RelExpr::JoinEq {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => {
                self.product = true;
                let mut a = self.walk(left, context, optional)?;
                let b = self.walk(right, context, optional)?;
                let codec = a.codecs.get(*left_column)?;
                if b.codecs.get(*right_column) != Some(codec) {
                    return None;
                }
                let l = self.equality_key1143(&a, *left_column, context, *equivalence, optional)?;
                let r =
                    self.equality_key1143(&b, *right_column, context, *equivalence, optional)?;
                self.edges.push((a.gate, b.gate));
                self.edges.push((l, r));
                a.output.extend(b.output);
                a.codecs.extend(b.codecs);
                a.equivalences.extend(b.equivalences);
                Some(a)
            }
            RelExpr::Difference { left, right } => {
                if set_semantics1176(left, context) == Some(true) {
                    if set_semantics1176(right, context) != Some(true) {
                        return None;
                    }
                    return self.set_difference1176(left, right, context, optional);
                }
                self.anti = true;
                let left_role = self.roles.len();
                let edge_start = self.edges.len();
                let a = self.walk(left, context, true)?;
                if a.codecs
                    .iter()
                    .zip(&a.equivalences)
                    .any(|(c, &e)| !c.exact(context, e))
                    || self.roles.len() != left_role + 1
                    || !matches!(
                        self.roles[left_role].kind,
                        StructuralRoleKind1134::Scan { .. }
                    )
                {
                    return self
                        .rank_difference(a, left_role, edge_start, right, context, optional);
                }
                let StructuralRoleKind1134::Scan {
                    leaf: left_leaf, ..
                } = self.roles[left_role].kind
                else {
                    return None;
                };
                let left_columns = a
                    .output
                    .iter()
                    .map(|&(r, c)| (r == left_role).then_some(c))
                    .collect::<Option<Vec<_>>>()?;
                let left_equalities = self.edges[edge_start..]
                    .iter()
                    .map(|&((l, lc), (r, rc))| {
                        (l == left_role && r == left_role).then_some((lc, rc))
                    })
                    .collect::<Option<Vec<_>>>()?;
                let probe_start = self.roles.len();
                let edge_start = self.edges.len();
                let b = self.walk(right, context, true)?;
                if a.codecs != b.codecs || a.equivalences != b.equivalences {
                    return None;
                }
                let width = left_columns.len() + 2;
                let probe_edges = self.edges[edge_start..].to_vec();
                let i = self.role(
                    StructuralRoleKind1134::Difference {
                        left_role,
                        left_leaf,
                        left_columns,
                        left_equalities,
                        right_output: b.output,
                        right_gate: b.gate,
                        probe_start,
                        probe_edges,
                    },
                    width,
                    optional,
                );
                self.edges.push((a.gate, (i, 1)));
                self.edges.push((b.gate, (i, 1)));
                Some(Shape {
                    gate: (i, 0),
                    output: (2..width).map(|c| (i, c)).collect(),
                    codecs: a.codecs,
                    equivalences: a.equivalences,
                })
            }
            RelExpr::AntiJoin {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => {
                self.anti = true;
                let a = self.walk(left, context, optional)?;
                let codec = a.codecs.get(*left_column)?;
                let left_key =
                    self.equality_key1143(&a, *left_column, context, *equivalence, optional)?;
                let probe_start = self.roles.len();
                let edge_start = self.edges.len();
                let b = self.walk(right, context, true)?;
                if b.codecs.get(*right_column) != Some(codec) {
                    return None;
                }
                let right_key =
                    self.equality_key1143(&b, *right_column, context, *equivalence, true)?;
                let probe_edges = self.edges[edge_start..].to_vec();
                let i = self.role(
                    StructuralRoleKind1134::Anti {
                        left_key,
                        right_key,
                        right_gate: b.gate,
                        probe_start,
                        probe_edges,
                    },
                    3,
                    optional,
                );
                self.edges.push((a.gate, (i, 0)));
                self.edges.push((left_key, (i, 1)));
                self.edges.push((b.gate, (i, 2)));
                Some(a)
            }
            RelExpr::Union { left, right } => {
                self.choice = true;
                let i = self.role(StructuralRoleKind1134::Choice, 3, optional);
                let a = self.walk(left, context, true)?;
                let b = self.walk(right, context, true)?;
                if a.codecs != b.codecs || a.equivalences != b.equivalences {
                    return None;
                }
                self.edges.push(((i, 1), a.gate));
                self.edges.push(((i, 2), b.gate));
                let mut output = Vec::with_capacity(a.output.len());
                let mut muxes = std::collections::BTreeMap::new();
                for (l, r) in a.output.into_iter().zip(b.output) {
                    let m = if let Some(&m) = muxes.get(&(l, r)) {
                        m
                    } else {
                        let m = self.role(
                            StructuralRoleKind1134::Mux { left: l, right: r },
                            6,
                            optional,
                        );
                        for c in 0..3 {
                            self.edges.push(((i, c), (m, c)));
                        }
                        self.edges.push((l, (m, 3)));
                        self.edges.push((r, (m, 4)));
                        muxes.insert((l, r), m);
                        m
                    };
                    output.push((m, 5));
                }
                Some(Shape {
                    gate: (i, 0),
                    output,
                    codecs: a.codecs,
                    equivalences: a.equivalences,
                })
            }
            RelExpr::FilterEqColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => {
                let s = self.walk(input, context, optional)?;
                let codec = s.codecs.get(*left_column)?;
                if s.codecs.get(*right_column) != Some(codec) {
                    return None;
                }
                let l = self.equality_key1143(&s, *left_column, context, *equivalence, optional)?;
                let r =
                    self.equality_key1143(&s, *right_column, context, *equivalence, optional)?;
                self.edges.push((l, r));
                Some(s)
            }
            RelExpr::FilterEqConst {
                input,
                column,
                value,
                equivalence,
            } => {
                let s = self.walk(input, context, optional)?;
                let codec = s.codecs.get(*column)?;
                let (r, c) = self.equality_key1143(&s, *column, context, *equivalence, optional)?;
                if let Some(word) = codec.encode(value) {
                    self.roles[r].predicates.push((c, word));
                } else {
                    let atom = codec.atom(
                        &codec
                            .class_transform1144(context, *equivalence)?
                            .normalize(value)?,
                    )?;
                    self.roles[r].atom_predicates.push((c, atom));
                }
                Some(s)
            }
            RelExpr::FilterOrderConst {
                input,
                column,
                value,
                ordering,
                comparison,
            } => {
                let s = self.walk(input, context, optional)?;
                let codec = s.codecs.get(*column)?.clone();
                let ordering = compile_product_ordering1185(
                    &codec,
                    context,
                    *ordering,
                    *s.equivalences.get(*column)?,
                )?;
                if codec.encode(value).is_none() && codec.atom(value).is_none() {
                    return None;
                }
                let bound = ordering.canonical_key(value).ok()?;
                let (r, c) = *s.output.get(*column)?;
                self.roles[r]
                    .order_predicates
                    .push(ProductOrderPredicate1185 {
                        column: c,
                        codec,
                        ordering,
                        bound,
                        comparison: *comparison,
                    });
                Some(s)
            }
            _ => None,
        }
    }
}

pub(crate) fn compile_structural_product1134(
    expr: &RelExpr,
    context: &SemanticContext,
    require_typed: bool,
) -> Option<KeyProductPlan1127> {
    let mut c = Compiler::default();
    let mut shape = if set_semantics1176(expr, context) == Some(true)
        && !matches!(
            expr,
            RelExpr::Group { .. }
                | RelExpr::Distinct { .. }
                | RelExpr::Project { .. }
                | RelExpr::Union { .. }
        ) {
        let shape = c.walk(expr, context, true)?;
        c.set_axis1176(shape, 0, 0, context, false)?
    } else {
        c.walk(expr, context, false)?
    };
    let zero_width =
        shape.output.is_empty() && (c.product || c.choice || c.anti || c.set_promotion);
    if (require_typed && !c.typed && !zero_width)
        || (!(c.product && (c.choice || c.typed || c.physical_set))
            && !c.anti
            && !c.set_promotion
            && !zero_width)
    {
        return None;
    }
    let mut classes = c.class_output1144(&shape, context, false)?;
    // Prune with both the observable representative and its quotient live.
    let width = shape.output.len();
    shape.output.append(&mut classes);
    c.prune_muxes(&mut shape.output);
    let output_classes = shape.output.split_off(width);
    let columns = c.roles.iter().map(|r| (0..r.width).collect()).collect();
    let branch_counts = c
        .roles
        .iter()
        .map(|r| {
            if matches!(
                r.kind,
                StructuralRoleKind1134::Scan { .. }
                    | StructuralRoleKind1134::Difference { .. }
                    | StructuralRoleKind1134::RankSlice { .. }
                    | StructuralRoleKind1134::WitnessSlice1170 { .. }
                    | StructuralRoleKind1134::BilateralRankSlice1145 { .. }
            ) && r.optional
                || matches!(
                    r.kind,
                    StructuralRoleKind1134::WitnessSlice1170 { leaf: Some(_), .. }
                        | StructuralRoleKind1134::TopKSlice1178 { leaf: Some(_), .. }
                )
            {
                2
            } else {
                1
            }
        })
        .collect();
    let output_width = shape.output.len();
    let structural = StructuralProduct1134 {
        roles: c.roles,
        output_codecs: shape.codecs,
        output_classes,
    };
    Some(KeyProductPlan1127 {
        aliases: c.aliases,
        role_sources: Vec::new(),
        output_width,
        left_output_columns: Vec::new(),
        payload_projection: Some(PayloadProductProjection1130 {
            columns,
            output: shape.output,
            tree_edges: c.edges,
            predicates: Vec::new(),
            branch_counts,
            structural: Some(structural),
        }),
    })
}

/// Result multiplicity from the same structural rules as pinned typechecking.
/// This only routes compilation; semantic validity is still checked separately.
pub(crate) fn set_semantics1176(expr: &RelExpr, context: &SemanticContext) -> Option<bool> {
    match expr {
        RelExpr::Scan(id) => Some(matches!(
            context.schema.relation(*id)?.semantics,
            RelationSemantics::Set { .. }
        )),
        RelExpr::Group { .. } | RelExpr::Distinct { .. } => Some(true),
        RelExpr::PromoteToBag(_) => Some(false),
        RelExpr::Project { input, .. }
        | RelExpr::FilterEqConst { input, .. }
        | RelExpr::FilterEqColumns { input, .. }
        | RelExpr::FilterOrderConst { input, .. }
        | RelExpr::TopKWithTies { input, .. } => set_semantics1176(input, context),
        RelExpr::AntiJoin { left, .. } => set_semantics1176(left, context),
        RelExpr::Union { left, right } | RelExpr::Difference { left, right } => {
            let l = set_semantics1176(left, context)?;
            (l == set_semantics1176(right, context)?).then_some(l)
        }
        RelExpr::JoinEq { left, right, .. } => {
            Some(set_semantics1176(left, context)? && set_semantics1176(right, context)?)
        }
        _ => None,
    }
}

pub(crate) fn requires_structural_product1134(expr: &RelExpr) -> bool {
    fn contains_zero_projection(e: &RelExpr) -> bool {
        match e {
            RelExpr::Project { input, columns } => {
                columns.is_empty() || contains_zero_projection(input)
            }
            RelExpr::JoinEq { left, right, .. }
            | RelExpr::Union { left, right }
            | RelExpr::Difference { left, right }
            | RelExpr::AntiJoin { left, right, .. } => {
                contains_zero_projection(left) || contains_zero_projection(right)
            }
            RelExpr::FilterEqColumns { input, .. }
            | RelExpr::FilterEqConst { input, .. }
            | RelExpr::FilterOrderConst { input, .. }
            | RelExpr::TopKWithTies { input, .. }
            | RelExpr::Distinct { input, .. }
            | RelExpr::Group { input, .. }
            | RelExpr::PromoteToBag(input) => contains_zero_projection(input),
            _ => false,
        }
    }
    if contains_zero_projection(expr) {
        return true;
    }
    fn contains_join(e: &RelExpr) -> bool {
        match e {
            RelExpr::JoinEq { .. } => true,
            RelExpr::Union { left, right } => contains_join(left) || contains_join(right),
            RelExpr::Distinct { input, .. } | RelExpr::PromoteToBag(input) => contains_join(input),
            RelExpr::Project { input, .. }
            | RelExpr::FilterEqColumns { input, .. }
            | RelExpr::FilterEqConst { input, .. }
            | RelExpr::FilterOrderConst { input, .. } => contains_join(input),
            _ => false,
        }
    }
    fn contains_top_k(e: &RelExpr) -> bool {
        match e {
            RelExpr::TopKWithTies { .. } => true,
            RelExpr::JoinEq { left, right, .. }
            | RelExpr::Union { left, right }
            | RelExpr::AntiJoin { left, right, .. }
            | RelExpr::Difference { left, right } => contains_top_k(left) || contains_top_k(right),
            RelExpr::Project { input, .. }
            | RelExpr::FilterEqColumns { input, .. }
            | RelExpr::FilterEqConst { input, .. }
            | RelExpr::FilterOrderConst { input, .. }
            | RelExpr::Distinct { input, .. }
            | RelExpr::Group { input, .. }
            | RelExpr::PromoteToBag(input) => contains_top_k(input),
            _ => false,
        }
    }
    fn contains_anti(e: &RelExpr) -> bool {
        match e {
            RelExpr::AntiJoin { .. } | RelExpr::Difference { .. } => true,
            RelExpr::PromoteToBag(_) => true,
            RelExpr::JoinEq { left, right, .. } | RelExpr::Union { left, right } => {
                contains_anti(left) || contains_anti(right)
            }
            RelExpr::Project { input, .. }
            | RelExpr::FilterEqColumns { input, .. }
            | RelExpr::FilterEqConst { input, .. }
            | RelExpr::FilterOrderConst { input, .. } => contains_anti(input),
            _ => false,
        }
    }
    if contains_top_k(expr) {
        return true;
    }
    if let RelExpr::AntiJoin { left, right, .. } | RelExpr::Difference { left, right } = expr {
        return !matches!(
            (left.as_ref(), right.as_ref()),
            (RelExpr::Scan(_), RelExpr::Scan(_))
        );
    }
    if contains_anti(expr) {
        return true;
    }
    match expr {
        RelExpr::Union { left, right } => contains_join(left) || contains_join(right),
        RelExpr::JoinEq { left, right, .. } => {
            requires_structural_product1134(left) || requires_structural_product1134(right)
        }
        RelExpr::FilterOrderConst { input, value, .. } => {
            !matches!(value, Value::I64(_)) && contains_join(input)
                || requires_structural_product1134(input)
        }
        RelExpr::Project { input, .. }
        | RelExpr::FilterEqColumns { input, .. }
        | RelExpr::FilterEqConst { input, .. } => requires_structural_product1134(input),
        _ => false,
    }
}

#[cfg(test)]
#[test]
fn cont1142_word_exact_order_oracle() {
    use std::cmp::Ordering;
    let mut bits = vec![
        0,
        1,
        0x7ff0000000000000,
        0x7ff8000000000000,
        0x7fffffffffffffff,
        0x8000000000000000,
        0x8000000000000001,
        0xfff0000000000000,
        0xfff8000000000000,
        u64::MAX,
    ];
    let mut rng = 0x172d_3f59_1234_5678u64;
    for _ in 0..20000 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        bits.push(rng);
    }
    let codec = ProductWord1142::F64;
    for &b in &bits {
        let value = Value::F64Bits(b);
        assert_eq!(codec.decode(codec.encode(&value).unwrap()), Some(value));
    }
    let mut sorted = bits.clone();
    sorted.sort_unstable_by(|a, b| f64::from_bits(*a).total_cmp(&f64::from_bits(*b)));
    let mut words = bits
        .iter()
        .map(|&b| codec.encode(&Value::F64Bits(b)).unwrap())
        .collect::<Vec<_>>();
    words.sort_unstable();
    assert_eq!(
        words
            .into_iter()
            .map(|w| match codec.decode(w).unwrap() {
                Value::F64Bits(b) => b,
                _ => unreachable!(),
            })
            .collect::<Vec<_>>(),
        sorted
    );
    assert_eq!(
        codec
            .encode(&Value::F64Bits(0))
            .unwrap()
            .cmp(&codec.encode(&Value::F64Bits(1u64 << 63)).unwrap()),
        Ordering::Greater
    );
    assert_eq!(ProductWord1142::Bool.encode(&Value::Bool(false)), Some(0));
    assert_eq!(ProductWord1142::Bool.decode(1), Some(Value::Bool(true)));
    assert_eq!(ProductWord1142::Bool.decode(2), None);
    assert_eq!(ProductWord1142::Unit.decode(-1), None);
    assert_eq!(ProductWord1142::Unit.decode(0), Some(Value::Unit));
    assert_eq!(ProductWord1142::Bool.encode(&Value::I64(1)), None);
    println!("CONT1142_WORD_ORACLE words={} PASS", bits.len());
}
