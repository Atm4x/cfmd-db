use std::collections::BTreeMap;

use kernel_durability::{
    DurablePhysicalArtifactSpec, DurableRelationLayoutKind, SimulatedRevisionWal,
};
use kernel_model::{DatabaseState, FiniteModel, Value};
use kernel_plan::{
    LayoutBinding, LayoutFamily, LayoutId, RuntimeRevisionBundle, recover_runtime_bundle,
};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

fn fixture(
    rows: &[i64],
) -> (
    kernel_revision::Revision,
    SemanticRegistry,
    SemanticId,
    LayoutBinding,
) {
    let relation = SemanticId(1910);
    let equivalence = SemanticId(1911);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(191));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(191));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        })
        .unwrap();
    let mut model = FiniteModel::default();
    model.relations.insert(
        relation,
        rows.iter()
            .copied()
            .map(|value| vec![Value::I64(value)])
            .collect(),
    );
    let context = SemanticContext {
        schema,
        environment,
    };
    let revision = kernel_revision::Revision::build(
        RevisionId::new(191),
        &context,
        &registry,
        DatabaseState {
            model,
            ..DatabaseState::default()
        },
    )
    .unwrap();
    let layout = LayoutBinding {
        id: LayoutId(191),
        family: LayoutFamily::Columnar,
    };
    (revision, registry, relation, layout)
}

#[test]
fn direct_initial_bootstrap_preserves_typed_layout_and_no_native_owner() {
    let (revision, registry, relation, layout) = fixture(&[]);
    let bundle = RuntimeRevisionBundle::build_initial_direct191(
        revision,
        BTreeMap::from([(relation, layout)]),
        &registry,
    )
    .unwrap();
    let direct = bundle.physical_direct_root();
    let root = direct.relation(relation).unwrap();
    assert_eq!(root.layout(), layout);
    assert_eq!(
        root.durable_layout_kind176(),
        DurableRelationLayoutKind::TypedColumnar
    );
    assert!(root.ordered().unwrap().is_empty());
    assert_eq!(bundle.revision_id(), RevisionId::new(191));
}

#[test]
fn generic_logical_only_recovery_constructs_direct_root_with_layout_recipe() {
    let (revision, registry, relation, layout) = fixture(&[7, 7, 9]);
    let wal = SimulatedRevisionWal::new();
    let scan = kernel_durability::scan_wal(wal.crash_image(), revision.id()).unwrap();
    let recipe = DurablePhysicalArtifactSpec::RelationLayout {
        relation,
        layout_id: layout.id.0,
        kind: DurableRelationLayoutKind::I64Columnar,
    };
    let bundle = recover_runtime_bundle(&revision, &scan, &[], &[recipe], &registry).unwrap();
    let root = bundle.physical_direct_root().relation(relation).unwrap();
    assert_eq!(root.layout(), layout);
    assert_eq!(
        root.durable_layout_kind176(),
        DurableRelationLayoutKind::I64Columnar
    );
    assert_eq!(
        root.ordered()
            .unwrap()
            .into_iter()
            .map(|(_, row)| row)
            .collect::<Vec<_>>(),
        vec![
            vec![Value::I64(7)],
            vec![Value::I64(7)],
            vec![Value::I64(9)]
        ],
    );
}

#[test]
fn direct_bootstrap_supports_zero_relation_catalog() {
    let registry = SemanticRegistry::default();
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(192)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(192)),
    };
    let revision = kernel_revision::Revision::build(
        RevisionId::new(192),
        &context,
        &registry,
        DatabaseState::default(),
    )
    .unwrap();
    let bundle =
        RuntimeRevisionBundle::build_initial_direct191(revision, BTreeMap::new(), &registry)
            .unwrap();
    assert_eq!(bundle.physical_direct_root().relation_count(), 0);
}
