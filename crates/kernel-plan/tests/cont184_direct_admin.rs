use kernel_durability::DurablePhysicalArtifactSpec;
use kernel_model::Value;
use std::collections::BTreeMap;

use kernel_model::{DatabaseState, FiniteModel};
use kernel_plan::{
    DurableRuntime, I64IndexBinding, LayoutBinding, LayoutFamily, LayoutId, NativeColumn,
    NativeRelation, PhysicalArtifactAdvisorPolicy, PhysicalRecoveryPolicy, PhysicalRecoveryReport,
    PhysicalStore, Plan, RuntimeRevisionBundle, SemanticIndexWorkloadSample,
};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

fn fixture() -> (DurableRuntime, SemanticId, LayoutBinding, SemanticId) {
    let relation = SemanticId(1840);
    let equivalence = SemanticId(1841);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(184));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(184));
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
    let mut model = FiniteModel::default();
    let rows = (0..64)
        .map(|value| vec![Value::I64(value)])
        .collect::<Vec<_>>();
    model.relations.insert(relation, rows);
    let revision = kernel_revision::Revision::build(
        RevisionId::new(184),
        &context,
        &registry,
        DatabaseState {
            model,
            ..DatabaseState::default()
        },
    )
    .unwrap();
    let layout = LayoutBinding {
        id: LayoutId(1840),
        family: LayoutFamily::Columnar,
    };
    let mut physical = PhysicalStore::default();
    physical
        .install(
            relation,
            layout,
            NativeRelation::typed_columnar(vec![NativeColumn::I64(
                (0..64).collect::<Vec<_>>().into(),
            )])
            .unwrap(),
        )
        .unwrap();
    let root = RuntimeRevisionBundle::build(
        revision,
        physical,
        BTreeMap::from([(relation, layout)]),
        &[],
        &registry,
    )
    .unwrap();
    (
        DurableRuntime::create_volatile(root, &registry).unwrap(),
        relation,
        layout,
        equivalence,
    )
}

#[test]
fn direct_deferred_resume_enforces_budget_and_single_root_publication() {
    let (runtime, relation, layout, equivalence) = fixture();
    let spec = DurablePhysicalArtifactSpec::I64Index {
        relation,
        key_column: 0,
        equivalence,
        advisor_managed: true,
    };
    let prior = PhysicalRecoveryReport {
        skipped_key_evaluation_budget: vec![spec.clone()],
        ..PhysicalRecoveryReport::default()
    };
    let before = runtime.snapshot().unwrap();
    let initial_version = before.root_version().raw();
    assert!(
        !before
            .root()
            .durable_physical_artifact_specs()
            .contains(&spec)
    );
    let rejected = runtime
        .resume_deferred_physical_recovery(
            &prior,
            PhysicalRecoveryPolicy {
                max_advisor_rebuild_key_evaluations: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        )
        .unwrap();
    assert_eq!(rejected.skipped_key_evaluation_budget, vec![spec.clone()]);
    assert_eq!(
        runtime.snapshot().unwrap().root_version().raw(),
        initial_version
    );
    let result = runtime
        .resume_deferred_physical_recovery(&prior, PhysicalRecoveryPolicy::default())
        .unwrap();
    assert_eq!(result.rebuilt, vec![spec.clone()]);
    let after = runtime.snapshot().unwrap();
    assert_eq!(after.root_version().raw(), initial_version + 1);
    assert_eq!(after.revision_id(), before.revision_id());
    assert!(
        after
            .root()
            .durable_physical_artifact_specs()
            .contains(&spec)
    );
    assert!(
        !before
            .root()
            .durable_physical_artifact_specs()
            .contains(&spec)
    );
    let _ = layout;
}

#[test]
fn direct_i64_advisor_admits_and_evicts_under_one_root_version() {
    let (runtime, relation, layout, equivalence) = fixture();
    let plan = Plan::FilterEqConst {
        input: Box::new(Plan::Scan { relation, layout }),
        column: 0,
        value: Value::I64(999),
        equivalence,
    };
    let index = I64IndexBinding {
        relation,
        layout,
        key_column: 0,
        equivalence,
    };
    let sample = [SemanticIndexWorkloadSample {
        plan,
        expected_executions: 100,
    }];
    let before = runtime.snapshot().unwrap();
    let report = runtime
        .advise_i64_indexes(
            &sample,
            PhysicalArtifactAdvisorPolicy {
                max_managed_estimated_bytes: usize::MAX,
                max_total_estimated_bytes: usize::MAX,
            },
        )
        .unwrap();
    assert_eq!(report.created, vec![index]);
    let after = runtime.snapshot().unwrap();
    assert_eq!(after.revision_id(), before.revision_id());
    assert_eq!(after.root_version().raw(), before.root_version().raw() + 1);
    assert!(after.root().durable_physical_artifact_specs().contains(
        &DurablePhysicalArtifactSpec::I64Index {
            relation,
            key_column: 0,
            equivalence,
            advisor_managed: true,
        }
    ));
    let eviction = runtime
        .advise_i64_indexes(
            &[],
            PhysicalArtifactAdvisorPolicy {
                max_managed_estimated_bytes: 0,
                max_total_estimated_bytes: usize::MAX,
            },
        )
        .unwrap();
    assert_eq!(eviction.evicted, vec![index]);
    assert_eq!(
        runtime.snapshot().unwrap().root_version().raw(),
        after.root_version().raw() + 1
    );
    assert_eq!(
        before.root_version().raw() + 2,
        runtime.snapshot().unwrap().root_version().raw()
    );
}

#[test]
fn direct_resume_rejects_semantic_work_and_memory_limits_without_publication() {
    let (runtime, relation, _layout, equivalence) = fixture();
    let spec = DurablePhysicalArtifactSpec::I64Index {
        relation,
        key_column: 0,
        equivalence,
        advisor_managed: true,
    };
    let prior = PhysicalRecoveryReport {
        skipped_semantic_work_budget: vec![spec.clone()],
        ..PhysicalRecoveryReport::default()
    };
    let initial = runtime.snapshot().unwrap().root_version().raw();
    let semantic = runtime
        .resume_deferred_physical_recovery(
            &prior,
            PhysicalRecoveryPolicy {
                max_advisor_rebuild_semantic_work_units: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        )
        .unwrap();
    assert_eq!(semantic.skipped_semantic_work_budget, vec![spec.clone()]);
    assert_eq!(runtime.snapshot().unwrap().root_version().raw(), initial);
    let memory = runtime
        .resume_deferred_physical_recovery(
            &prior,
            PhysicalRecoveryPolicy {
                max_total_estimated_bytes: 0,
                ..PhysicalRecoveryPolicy::default()
            },
        )
        .unwrap();
    assert_eq!(memory.skipped_estimated_byte_budget, vec![spec]);
    assert_eq!(runtime.snapshot().unwrap().root_version().raw(), initial);
}

#[test]
fn direct_unified_observable_advisor_admits_and_evicts_without_shadow() {
    use kernel_plan::{
        PhysicalPressurePolicy, PhysicalPressureSample, TelemetryDecayPolicy,
        UnifiedAdvisorController, UnifiedAdvisorPolicy,
    };
    let (runtime, relation, layout, equivalence) = fixture();
    let binding = kernel_plan::SemanticIndexBinding::single(relation, layout, 0, equivalence);
    let sample = [SemanticIndexWorkloadSample {
        plan: Plan::FilterEqConst {
            input: Box::new(Plan::Scan { relation, layout }),
            column: 0,
            value: Value::I64(999),
            equivalence,
        },
        expected_executions: 100,
    }];
    let mut controller = UnifiedAdvisorController::new(
        TelemetryDecayPolicy::default(),
        UnifiedAdvisorPolicy::default(),
        PhysicalPressurePolicy::default(),
    );
    let before = runtime.snapshot().unwrap();
    let report = controller
        .maintenance_tick(&runtime, &sample, PhysicalPressureSample::default())
        .unwrap();
    assert_eq!(report.created, vec![binding.clone()]);
    let after = runtime.snapshot().unwrap();
    assert_eq!(after.root_version().raw(), before.root_version().raw() + 1);
    assert_eq!(after.revision_id(), before.revision_id());
    let expected = DurablePhysicalArtifactSpec::ObservableAtom {
        relation,
        key_parts: vec![kernel_durability::DurableSemanticKeyPart {
            column: 0,
            equivalence,
        }],
        advisor_managed: true,
    };
    assert!(
        after
            .root()
            .durable_physical_artifact_specs()
            .contains(&expected)
    );
    assert!(
        !before
            .root()
            .durable_physical_artifact_specs()
            .contains(&expected)
    );
    let mut evict = UnifiedAdvisorController::new(
        TelemetryDecayPolicy::default(),
        UnifiedAdvisorPolicy {
            max_managed_units: 0,
            ..UnifiedAdvisorPolicy::default()
        },
        PhysicalPressurePolicy::default(),
    );
    let report = evict
        .maintenance_tick(&runtime, &[], PhysicalPressureSample::default())
        .unwrap();
    assert_eq!(report.evicted, vec![binding]);
    assert_eq!(
        runtime.snapshot().unwrap().root_version().raw(),
        after.root_version().raw() + 1
    );
    assert!(
        !runtime
            .snapshot()
            .unwrap()
            .root()
            .durable_physical_artifact_specs()
            .contains(&expected)
    );
    assert!(
        after
            .root()
            .durable_physical_artifact_specs()
            .contains(&expected)
    );
}

#[test]
fn direct_unified_observable_advisor_pressure_rejects_without_publication() {
    use kernel_plan::{
        PhysicalPressurePolicy, PhysicalPressureSample, TelemetryDecayPolicy,
        UnifiedAdvisorController, UnifiedAdvisorPolicy,
    };
    let (runtime, relation, layout, equivalence) = fixture();
    let binding = kernel_plan::SemanticIndexBinding::single(relation, layout, 0, equivalence);
    let sample = [SemanticIndexWorkloadSample {
        plan: Plan::FilterEqConst {
            input: Box::new(Plan::Scan { relation, layout }),
            column: 0,
            value: Value::I64(999),
            equivalence,
        },
        expected_executions: 100,
    }];
    let mut controller = UnifiedAdvisorController::new(
        TelemetryDecayPolicy::default(),
        UnifiedAdvisorPolicy::default(),
        PhysicalPressurePolicy {
            max_process_rss_bytes: Some(100),
            min_available_memory_bytes: None,
        },
    );
    let version = runtime.snapshot().unwrap().root_version().raw();
    let report = controller
        .maintenance_tick(
            &runtime,
            &sample,
            PhysicalPressureSample {
                process_rss_bytes: Some(101),
                available_memory_bytes: None,
            },
        )
        .unwrap();
    assert_eq!(report.rejected_pressure, vec![binding]);
    assert_eq!(runtime.snapshot().unwrap().root_version().raw(), version);
}
