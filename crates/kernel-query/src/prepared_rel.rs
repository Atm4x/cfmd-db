use std::collections::{BTreeMap, BTreeSet};

use super::{
    RelExpr, RelQueryError, RelType, RelationOccurrenceCertificate, RelationScanOccurrenceSeed,
    RelationValue,
    rel_eval::{
        evaluate_prepared_expr, evaluate_prepared_expr_seeded,
        evaluate_prepared_expr_with_occurrence_certificate,
        evaluate_prepared_expr_with_occurrence_certificate_seeded,
        evaluate_prepared_expr_with_work1244,
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedRelExpr {
    expr: RelExpr,
    result_type: RelType,
    semantic_context: kernel_semantics::SchemaBinding,
    compiled_orderings: BTreeMap<kernel_types::SemanticId, kernel_semantics::CompiledOrdering>,
}

impl PreparedRelExpr {
    pub(super) fn new(
        expr: RelExpr,
        result_type: RelType,
        semantic_context: kernel_semantics::SchemaBinding,
        compiled_orderings: BTreeMap<kernel_types::SemanticId, kernel_semantics::CompiledOrdering>,
    ) -> Self {
        Self {
            expr,
            result_type,
            semantic_context,
            compiled_orderings,
        }
    }

    #[must_use]
    pub fn schema_binding(&self) -> &kernel_semantics::SchemaBinding {
        &self.semantic_context
    }

    #[must_use]
    pub fn result_type(&self) -> &RelType {
        &self.result_type
    }

    #[must_use]
    pub const fn expression(&self) -> &RelExpr {
        &self.expr
    }

    /// Cardinality of a native admitted source scan. Bag occurrences are
    /// counted with multiplicity; a validated Set source already has its
    /// exact set-shaped roster. Same semantic epoch, same certified source;
    /// projecting cardinality does not read or materialize each raw row.
    pub fn scan_cardinality1709(
        &self,
        source: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
    ) -> Result<usize, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        let RelExpr::Scan(relation) = &self.expr else {
            return Err(RelQueryError::TypeMismatch);
        };
        source.row_count(*relation)
    }

    pub fn evaluate(
        &self,
        model: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        evaluate_prepared_expr(
            &self.expr,
            model,
            context,
            registry,
            &self.compiled_orderings,
        )
    }

    pub fn evaluate_with_work1244(
        &self,
        model: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        work: &std::cell::RefCell<crate::OccurrenceWork1105>,
    ) -> Result<RelationValue, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        evaluate_prepared_expr_with_work1244(
            &self.expr,
            model,
            context,
            registry,
            &self.compiled_orderings,
            work,
        )
    }

    pub fn evaluate_with_occurrence_certificate(
        &self,
        model: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(RelationValue, RelationOccurrenceCertificate), RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        evaluate_prepared_expr_with_occurrence_certificate(
            &self.expr,
            model,
            context,
            &self.semantic_context,
            registry,
            &self.compiled_orderings,
        )
    }

    pub fn evaluate_with_occurrence_certificate_seeded(
        &self,
        model: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        scan_seeds: &BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>,
    ) -> Result<(RelationValue, RelationOccurrenceCertificate), RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        evaluate_prepared_expr_with_occurrence_certificate_seeded(
            &self.expr,
            model,
            context,
            &self.semantic_context,
            registry,
            &self.compiled_orderings,
            scan_seeds,
        )
    }

    pub fn evaluate_seeded(
        &self,
        model: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        scan_seeds: &BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>,
    ) -> Result<RelationValue, RelQueryError> {
        if context != self.semantic_context.context() {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        evaluate_prepared_expr_seeded(
            &self.expr,
            model,
            context,
            registry,
            &self.compiled_orderings,
            scan_seeds,
        )
    }

    #[must_use]
    pub fn scan_relations(&self) -> BTreeSet<kernel_types::SemanticId> {
        self.expr.scan_relations()
    }

    pub fn read_footprint(&self) -> Result<crate::RelReadFootprint, RelQueryError> {
        crate::access::read_footprint(
            &self.expr,
            &self.semantic_context,
            self.result_type.columns.len(),
        )
    }

    #[must_use]
    pub fn emits_occurrence_certificate_with_scan_seeds(
        &self,
        seeded_relations: &std::collections::BTreeSet<kernel_types::SemanticId>,
    ) -> bool {
        matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        ) && expr_emits_occurrence_certificate_with_scan_seeds(&self.expr, seeded_relations)
    }

    #[must_use]
    pub fn emits_occurrence_certificate(&self) -> bool {
        matches!(
            self.result_type.semantics,
            kernel_schema::RelationSemantics::Set { .. }
        ) && expr_emits_occurrence_certificate(&self.expr)
    }

    pub fn rebind_preserving_semantics(
        &self,
        target: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        if !registry.context_conservatively_extends(&self.semantic_context, target)? {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        self.expr.prepare(target, registry)
    }
}

fn expr_emits_occurrence_certificate(expr: &RelExpr) -> bool {
    match expr {
        RelExpr::Union { .. }
        | RelExpr::Difference { .. }
        | RelExpr::Distinct { .. }
        | RelExpr::Project { .. } => true,
        RelExpr::AntiJoin { left, .. } => expr_emits_occurrence_certificate(left),
        RelExpr::JoinEq { left, right, .. } => {
            expr_emits_occurrence_certificate(left) && expr_emits_occurrence_certificate(right)
        }
        RelExpr::Scan(_)
        | RelExpr::FilterEqConst { .. }
        | RelExpr::FilterOrderConst { .. }
        | RelExpr::FilterEqColumns { .. }
        | RelExpr::Group { .. }
        | RelExpr::TopKWithTies { .. }
        | RelExpr::PromoteToBag(_) => false,
    }
}

fn expr_emits_occurrence_certificate_with_scan_seeds(
    expr: &RelExpr,
    seeded_relations: &std::collections::BTreeSet<kernel_types::SemanticId>,
) -> bool {
    match expr {
        RelExpr::Scan(relation) => seeded_relations.contains(relation),
        RelExpr::Union { .. }
        | RelExpr::Difference { .. }
        | RelExpr::Distinct { .. }
        | RelExpr::Project { .. } => true,
        RelExpr::AntiJoin { left, .. } => {
            expr_emits_occurrence_certificate_with_scan_seeds(left, seeded_relations)
        }
        RelExpr::JoinEq { left, right, .. } => {
            expr_emits_occurrence_certificate_with_scan_seeds(left, seeded_relations)
                && expr_emits_occurrence_certificate_with_scan_seeds(right, seeded_relations)
        }
        RelExpr::FilterEqConst { .. }
        | RelExpr::FilterOrderConst { .. }
        | RelExpr::FilterEqColumns { .. }
        | RelExpr::Group { .. }
        | RelExpr::TopKWithTies { .. }
        | RelExpr::PromoteToBag(_) => false,
    }
}

#[cfg(test)]
mod schema_binding_tests {
    use super::*;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SchemaAuthority, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};

    #[test]
    fn prepared_scan_reuses_source_epoch_and_rejects_same_number_foreign_schema() {
        let relation = SemanticId::new(9201);
        let equivalence = SemanticId::new(9202);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9203));
        environment.pin_module(equivalence, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(9204));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equivalence],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let source = SchemaAuthority::certify(&context, &registry).unwrap();
        let query = RelExpr::Scan(relation);
        let prepared = query.prepare_bound(&source, &registry).unwrap();
        assert!(prepared.schema_binding().same_authority(&source));
        assert!(prepared.clone().schema_binding().same_authority(&source));
        assert_eq!(
            prepared.read_footprint().unwrap(),
            query
                .prepare(&context, &registry)
                .unwrap()
                .read_footprint()
                .unwrap()
        );

        let mut other = context.clone();
        other
            .schema
            .define_type(SemanticId::new(9205), TypeExpr::Scalar(ScalarType::I64))
            .unwrap();
        assert_eq!(other.revision(), context.revision());
        let foreign = SchemaAuthority::certify(&other, &registry).unwrap();
        assert!(!prepared.schema_binding().same_authority(&foreign));
        assert!(matches!(
            prepared.evaluate(&kernel_model::FiniteModel::default(), &other, &registry),
            Err(RelQueryError::SemanticRevisionMismatch)
        ));
    }
}
