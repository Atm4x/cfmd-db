use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use kernel_model::{DatabaseState, FiniteModel, Value};
use kernel_plan::{
    DerivedRelationTransitionRequest, DurableRuntime, LayoutBinding, LayoutFamily, LayoutId,
    NativeRelation, PhysicalStore, RevisionRelationMutation, RuntimeDurabilityBackend,
    RuntimeRevisionBundle,
};
use kernel_query::{RelExpr, RelationDelta};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{ClientTransactionId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

#[test]
fn direct_cold_reopen_preserves_physical_generation_fifo_and_retained_semantics() {
    run_direct_cold_case(false, RuntimeDurabilityBackend::Directory);
}

#[test]
fn direct_checkpoint_rotation_preserves_physical_generation_fifo_and_next_wal_suffix() {
    run_direct_cold_case(true, RuntimeDurabilityBackend::Directory);
}

#[test]
fn single_file_checkpoint_rotation_preserves_physical_generation_fifo_and_next_wal_suffix() {
    run_direct_cold_case(true, RuntimeDurabilityBackend::SingleFile);
}

#[test]
fn backup_restore_preserves_exact_physical_identity_and_next_generation() {
    run_direct_cold_case_with_transfer(true, RuntimeDurabilityBackend::Directory, true);
}

fn run_direct_cold_case(rotate: bool, backend: RuntimeDurabilityBackend) {
    run_direct_cold_case_with_transfer(rotate, backend, false);
}

fn run_direct_cold_case_with_transfer(
    rotate: bool,
    backend: RuntimeDurabilityBackend,
    transfer: bool,
) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("cfmd-cont186-{nonce}-{}", std::process::id()));
    let relation = SemanticId(1860);
    let equivalence = SemanticId(1861);
    let layout = LayoutBinding {
        id: LayoutId(1860),
        family: LayoutFamily::RowStore,
    };
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(186));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(186));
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
    let rows = vec![
        vec![Value::I64(7)],
        vec![Value::I64(7)],
        vec![Value::I64(9)],
    ];
    let mut model = FiniteModel::default();
    model.relations.insert(relation, rows.clone());
    let revision = kernel_revision::Revision::build(
        RevisionId::new(1860),
        &context,
        &registry,
        DatabaseState {
            model,
            ..DatabaseState::default()
        },
    )
    .unwrap();
    let mut physical = PhysicalStore::default();
    physical
        .install(relation, layout, NativeRelation::row_store(rows))
        .unwrap();
    let root = RuntimeRevisionBundle::build(
        revision,
        physical,
        BTreeMap::from([(relation, layout)]),
        &[],
        &registry,
    )
    .unwrap();
    let runtime = DurableRuntime::create_with_backend(root, &dir, &registry, backend).unwrap();
    let source = runtime.snapshot().unwrap();
    let original = source
        .root()
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();

    let delta = RelationDelta {
        inserted: vec![vec![Value::I64(11)]],
        removed: vec![vec![Value::I64(7)]],
        result_type: RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap(),
    };
    let mutations = [RevisionRelationMutation {
        relation,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_derived_relation_data(
            ClientTransactionId::new(1861),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(1860),
                target_revision: RevisionId::new(1861),
                mutations: &mutations,
            },
        )
        .unwrap();
    let live = runtime.snapshot().unwrap();
    let before_reopen = live
        .root()
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    assert_eq!(
        source
            .root()
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap(),
        original
    );
    assert_ne!(before_reopen, original);
    drop(live);
    if rotate {
        runtime.checkpoint().unwrap();
    }
    drop(source);
    let backup_path = dir.with_extension("backup.cfmd");
    let restored_path = dir.with_extension("restored.cfmd");
    if transfer {
        runtime
            .backup_to_single_file(&backup_path, &kernel_durability::StorageEncryption::None)
            .unwrap();
        DurableRuntime::restore_single_file_backup(
            &backup_path,
            &kernel_durability::StorageEncryption::None,
            &restored_path,
            &kernel_durability::StorageEncryption::None,
        )
        .unwrap();
    }
    drop(runtime);
    let active_path = if transfer { &restored_path } else { &dir };
    let active_backend = if transfer {
        RuntimeDurabilityBackend::SingleFile
    } else {
        backend
    };
    let reopened = DurableRuntime::open_with_backend(active_path, active_backend).unwrap();
    let after_reopen = reopened.snapshot().unwrap();
    let recovered = after_reopen
        .root()
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    assert_eq!(after_reopen.revision_id(), RevisionId::new(1861));
    assert_eq!(
        recovered, before_reopen,
        "cold reopen must not renumber or recycle the authoritative physical FIFO"
    );
    drop(after_reopen);
    let next_delta = RelationDelta {
        inserted: vec![vec![Value::I64(13)]],
        removed: vec![vec![Value::I64(7)]],
        result_type: RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap(),
    };
    let next_mutations = [RevisionRelationMutation {
        relation,
        delta: &next_delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    reopened
        .commit_derived_relation_data(
            ClientTransactionId::new(1862),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(1861),
                target_revision: RevisionId::new(1862),
                mutations: &next_mutations,
            },
        )
        .unwrap();
    let second = reopened.snapshot().unwrap();
    let before_second_reopen = second
        .root()
        .physical_direct_root()
        .relation(relation)
        .unwrap()
        .ordered()
        .unwrap();
    assert!(
        before_second_reopen
            .iter()
            .any(|(id, row)| id.slot == 1 && id.generation == 1 && row == &vec![Value::I64(13)])
    );
    drop(second);
    drop(reopened);
    let opened_again = DurableRuntime::open_with_backend(active_path, active_backend).unwrap();
    let third = opened_again.snapshot().unwrap();
    assert_eq!(third.revision_id(), RevisionId::new(1862));
    assert_eq!(
        third
            .root()
            .physical_direct_root()
            .relation(relation)
            .unwrap()
            .ordered()
            .unwrap(),
        before_second_reopen
    );
    drop(third);
    drop(opened_again);
    match backend {
        RuntimeDurabilityBackend::Directory => std::fs::remove_dir_all(dir).unwrap(),
        RuntimeDurabilityBackend::SingleFile => std::fs::remove_file(dir).unwrap(),
    }
    if transfer {
        std::fs::remove_file(backup_path).unwrap();
        std::fs::remove_file(restored_path).unwrap();
    }
}
