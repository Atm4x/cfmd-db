use std::{collections::BTreeMap, sync::Arc};

use crate::AggregateSpec;

use super::{
    FactorProgram, MaterializedRelPlanState, RelCausalCapsule, RelCausalCapsulePayload, RelExpr,
    RelObservationForest, RelQueryError, RelationReadSource,
};

/// Source-issued, revision-bound bridge for a two-input bag equijoin COUNT.
///
/// A Plan and a factorized Forest must both be built independently from the
/// *same pinned relation source* at issuance. The certificate retains both
/// complete transition states, not sampled outputs or a reconstructed bridge
/// inferred after recovery. Caller authentication of the source revision is
/// mandatory, as with the other bound relational constructors.
#[derive(Debug, Clone)]
pub struct SourcePlanFactorCountWitness699 {
    source_plan: Arc<MaterializedRelPlanState>,
    source_factor: RelCausalCapsule,
}

impl SourcePlanFactorCountWitness699 {
    /// Issues only for a certified two-scan equijoin COUNT whose independent
    /// Plan and single-owner Factor builds exactly match their retained states.
    /// A non-initial transition epoch, shared multi-root family or alternative
    /// physical representation is not admitted by this narrow proof.
    pub fn issue_from_pinned_source699(
        plan: &MaterializedRelPlanState,
        factor: &RelObservationForest,
        source: &impl RelationReadSource,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RelQueryError> {
        let revision = plan
            .revision
            .ok_or(RelQueryError::RevisionBindingMismatch)?;
        let RelExpr::Group {
            input,
            aggregate: AggregateSpec::Count { .. },
            ..
        } = &plan.query
        else {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        };
        let RelExpr::JoinEq { left, right, .. } = input.as_ref() else {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        };
        if !matches!(left.as_ref(), RelExpr::Scan(_))
            || !matches!(right.as_ref(), RelExpr::Scan(_))
            || plan.transition_epoch != 1
            || factor.transition_epoch != 1
            || factor.world_revision != Some(revision)
            || factor.roots.len() != 1
            || factor.root_revisions[0] != Some(revision)
            || factor.root_expressions[0] != plan.query
            || factor.root_result_types[0] != plan.result_type
            || factor.semantic_context != plan.semantic_context
            || factor.factor_nodes.len() != 1
            || factor.factor_owner_routes[0] != Some(0)
            || !factor.certifies_factorized_source_topology698(registry)
            || FactorProgram::compile(&plan.query, plan.semantic_context.context(), registry)
                .is_none()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        let mut expected_plan =
            MaterializedRelPlanState::build_with_source_and_scan_seeds_and_schema_binding(
                &plan.query,
                source,
                &plan.semantic_context,
                registry,
                &BTreeMap::new(),
            )?;
        expected_plan.bind_revision(revision)?;
        if expected_plan != *plan {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let (mut expected_factor, stats) = RelObservationForest::build_with_stats_source_bound(
            std::slice::from_ref(&plan.query),
            source,
            &plan.semantic_context,
            registry,
        )?;
        expected_factor.bind_revision(revision)?;
        if stats.factor_workload_selected_owners != 1 || expected_factor != *factor {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }

        Ok(Self {
            source_plan: Arc::new(plan.clone()),
            source_factor: RelCausalCapsule::capture_forest_root(Arc::new(factor.clone()), 0)?,
        })
    }

    /// Checks the independently recovered Factor state against the *issued*
    /// Factor half of the typed Plan/Factor simulation, including its full
    /// owner, program, dispatch, schema, revision and transition epoch.
    #[must_use]
    pub fn certifies_recovered_factor699(
        &self,
        recovered: &RelCausalCapsule,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        if self.source_plan.revision != Some(self.source_factor.revision())
            || self.source_plan.transition_epoch != self.source_factor.source_transition_epoch692()
            || self.source_plan.query != *self.source_factor.query()
        {
            return false;
        }
        if !matches!(&recovered.payload, RelCausalCapsulePayload::Forest { .. }) {
            return false;
        }
        self.source_factor
            .certifies_exact_shared_continuation691(recovered, registry)
    }

    /// The issued original Plan and both independently source-built states
    /// must still match the pinned B1 reader before durable proof formation.
    #[must_use]
    pub fn certifies_issued_plan_source700(
        &self,
        original: &RelCausalCapsule,
        source: &impl RelationReadSource,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        if !matches!(&original.payload, RelCausalCapsulePayload::Plan(plan)
            if plan.as_ref() == self.source_plan.as_ref())
        {
            return false;
        }
        let RelCausalCapsulePayload::Forest { forest, root: 0 } = &self.source_factor.payload
        else {
            return false;
        };
        Self::issue_from_pinned_source699(&self.source_plan, forest, source, registry).is_ok_and(
            |issued| {
                issued.source_plan == self.source_plan && issued.source_factor == self.source_factor
            },
        )
    }
}
