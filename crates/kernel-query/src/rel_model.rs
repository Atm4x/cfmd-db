use std::collections::BTreeMap;

use kernel_model::Value;

pub type Row = Vec<Value>;

/// Borrowed scan from the published revision authority. A visitor does not
/// acquire a second row owner; its values remain scoped to the scan operation.
pub trait RelationReadSource {
    fn visit_rows(
        &self,
        relation: kernel_types::SemanticId,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
    ) -> Result<(), RelQueryError>;

    fn row_count(&self, relation: kernel_types::SemanticId) -> Result<usize, RelQueryError>;

    fn filter_equal(
        &self,
        relation: kernel_types::SemanticId,
        column: usize,
        value: &Value,
        equivalence: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<Row>, RelQueryError> {
        let mut output = Vec::new();
        self.visit_rows(relation, &mut |row| {
            let candidate = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            if registry.equivalent(context, equivalence, candidate, value)? {
                output.push(row.to_vec());
            }
            Ok(())
        })?;
        Ok(output)
    }
}

impl RelationReadSource for kernel_model::FiniteModel {
    fn visit_rows(
        &self,
        relation: kernel_types::SemanticId,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
    ) -> Result<(), RelQueryError> {
        if let Some(rows) = self.relations.get(&relation) {
            for row in rows.iter() {
                visitor(row)?;
            }
        }
        Ok(())
    }

    fn row_count(&self, relation: kernel_types::SemanticId) -> Result<usize, RelQueryError> {
        Ok(self
            .relations
            .get(&relation)
            .map_or(0, kernel_model::SharedRelationRows::len))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelationValue {
    Bag(Vec<Row>),
    Set {
        rows: Vec<Row>,
        column_equivalences: Vec<kernel_types::SemanticId>,
    },
}

impl RelationValue {
    #[must_use]
    pub fn rows(&self) -> &[Row] {
        match self {
            Self::Bag(rows) | Self::Set { rows, .. } => rows,
        }
    }

    #[must_use]
    pub fn into_rows(self) -> Vec<Row> {
        match self {
            Self::Bag(rows) | Self::Set { rows, .. } => rows,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelQueryError {
    OccurrenceWorkBudgetExceeded1105,
    OccurrenceSharedBudgetBusy1252,
    UnsupportedOccurrenceOrder1105,
    UnknownRelation(kernel_types::SemanticId),
    ColumnOutOfBounds,
    EquivalenceArityMismatch,
    TypeMismatch,
    EquivalenceNotCongruentWithInputEquality,
    OrderingNotCongruentWithEquality,
    InconsistentIncrementalDelta,
    StructuralRewriteBaseMismatch,
    RewriteFootprintMismatch,
    SemanticRevisionMismatch,
    RevisionBindingMismatch,
    InvalidRevisionTransition,
    RevisionBoundMutationRequiresPreparedTransition,
    StalePreparedTransition,
    TransitionEpochExhausted,
    DerivedIdentityExhausted,
    CanonicalObservationUnavailable,
    RecursiveAtomOutsideCarrier,
    NonFiniteRecursiveMultiplicity,
    PositiveBagFixpoint(kernel_fixpoint::PositiveBagFixpointError),
    Semantic(kernel_semantics::SemanticError),
    SchemaAuthority(kernel_semantics::SchemaAuthorityError),
    Aggregate(kernel_aggregate::AggregateError),
}

impl From<kernel_aggregate::AggregateError> for RelQueryError {
    fn from(value: kernel_aggregate::AggregateError) -> Self {
        Self::Aggregate(value)
    }
}

impl From<kernel_fixpoint::PositiveBagFixpointError> for RelQueryError {
    fn from(value: kernel_fixpoint::PositiveBagFixpointError) -> Self {
        Self::PositiveBagFixpoint(value)
    }
}

impl From<kernel_semantics::SemanticError> for RelQueryError {
    fn from(value: kernel_semantics::SemanticError) -> Self {
        Self::Semantic(value)
    }
}

impl From<kernel_semantics::SchemaAuthorityError> for RelQueryError {
    fn from(value: kernel_semantics::SchemaAuthorityError) -> Self {
        Self::SchemaAuthority(value)
    }
}

pub type RelQueryResult = Result<RelationValue, RelQueryError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelType {
    pub columns: Vec<kernel_schema::TypeExpr>,
    pub semantics: kernel_schema::RelationSemantics,
}

pub(super) fn relation_column_equivalences(relation_type: &RelType) -> &[kernel_types::SemanticId] {
    match &relation_type.semantics {
        kernel_schema::RelationSemantics::Set {
            column_equivalences,
        }
        | kernel_schema::RelationSemantics::Bag {
            column_equivalences,
        } => column_equivalences,
    }
}

pub(super) fn relation_value_from_rows(rows: Vec<Row>, relation_type: &RelType) -> RelationValue {
    match &relation_type.semantics {
        kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(rows),
        kernel_schema::RelationSemantics::Set {
            column_equivalences,
        } => RelationValue::Set {
            rows,
            column_equivalences: column_equivalences.clone(),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AggregateSpec {
    Count {
        result_equivalence: kernel_types::SemanticId,
    },
    ExactF64Sum {
        value_column: usize,
        result_equivalence: kernel_types::SemanticId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OrderComparison {
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrderDirection {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RelExpr {
    Scan(kernel_types::SemanticId),
    FilterEqConst {
        input: Box<Self>,
        column: usize,
        value: Value,
        equivalence: kernel_types::SemanticId,
    },
    FilterOrderConst {
        input: Box<Self>,
        column: usize,
        value: Value,
        ordering: kernel_types::SemanticId,
        comparison: OrderComparison,
    },
    FilterEqColumns {
        input: Box<Self>,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
    },
    Project {
        input: Box<Self>,
        columns: Vec<usize>,
    },
    JoinEq {
        left: Box<Self>,
        right: Box<Self>,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
    },
    Difference {
        left: Box<Self>,
        right: Box<Self>,
    },
    Union {
        left: Box<Self>,
        right: Box<Self>,
    },
    AntiJoin {
        left: Box<Self>,
        right: Box<Self>,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
    },
    Distinct {
        input: Box<Self>,
        column_equivalences: Vec<kernel_types::SemanticId>,
    },
    Group {
        input: Box<Self>,
        group_columns: Vec<usize>,
        group_equivalences: Vec<kernel_types::SemanticId>,
        aggregate: AggregateSpec,
    },
    TopKWithTies {
        input: Box<Self>,
        column: usize,
        ordering: kernel_types::SemanticId,
        direction: OrderDirection,
        k: usize,
    },
    PromoteToBag(Box<Self>),
}

impl RelExpr {
    /// A source-identity certificate for Bag outputs whose rows are unmodified
    /// occurrences of physical input relations. It proves only row provenance,
    /// not chronological output order. A causal event witness is additionally
    /// required, and the caller must typecheck the compiled Bag query.
    #[must_use]
    pub fn causal_identity_sources414(&self) -> Option<Vec<kernel_types::SemanticId>> {
        match self {
            Self::AntiJoin { left, right, .. } | Self::Difference { left, right }
                if matches!(left.as_ref(), Self::Scan(_))
                    && matches!(right.as_ref(), Self::Scan(_)) =>
            {
                let Self::Scan(left) = left.as_ref() else {
                    unreachable!()
                };
                Some(vec![*left])
            }
            Self::Union { left, right }
                if matches!(left.as_ref(), Self::Scan(_))
                    && matches!(right.as_ref(), Self::Scan(_)) =>
            {
                let (Self::Scan(left), Self::Scan(right)) = (left.as_ref(), right.as_ref()) else {
                    unreachable!()
                };
                Some(vec![*left, *right])
            }
            _ => None,
        }
    }

    /// Retargets every scan coordinate through one exact relation map while
    /// preserving the relational operator tree verbatim.
    ///
    /// Callers must independently prove row-representation identity and
    /// typecheck the rewritten expression in the target semantic context.
    pub fn retarget_scan_relations_exact(
        &self,
        relation_map: &BTreeMap<kernel_types::SemanticId, kernel_types::SemanticId>,
    ) -> Result<Self, RelQueryError> {
        let mut retargeted = self.clone();
        match &mut retargeted {
            Self::Scan(relation) => {
                *relation = *relation_map
                    .get(relation)
                    .ok_or(RelQueryError::UnknownRelation(*relation))?;
            }
            Self::FilterEqConst { input, .. }
            | Self::FilterOrderConst { input, .. }
            | Self::FilterEqColumns { input, .. }
            | Self::Project { input, .. }
            | Self::Distinct { input, .. }
            | Self::Group { input, .. }
            | Self::TopKWithTies { input, .. }
            | Self::PromoteToBag(input) => {
                **input = input.retarget_scan_relations_exact(relation_map)?;
            }
            Self::JoinEq { left, right, .. }
            | Self::Difference { left, right }
            | Self::Union { left, right }
            | Self::AntiJoin { left, right, .. } => {
                **left = left.retarget_scan_relations_exact(relation_map)?;
                **right = right.retarget_scan_relations_exact(relation_map)?;
            }
        }
        Ok(retargeted)
    }
}
