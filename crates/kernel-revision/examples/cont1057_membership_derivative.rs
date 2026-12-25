use cfmd_allocator::{HeapProbe, KernelAllocationCensus};
use kernel_model::{DatabaseState, Value};
use kernel_revision::RowlessRevisionCandidate;
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{EntityId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};
use std::time::Instant;
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n: u128 = args[2].parse().unwrap();
    assert!(n >= 32);
    let (left, right, parent, relation, eq) = (
        SemanticId::new(105701),
        SemanticId::new(105702),
        SemanticId::new(105703),
        SemanticId::new(105704),
        SemanticId::new(105705),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema.include(left, parent).unwrap();
    schema.include(right, parent).unwrap();
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::LiveEntityIdExact(parent)),
    );
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::LiveEntityRef(parent))],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let mut source = DatabaseState::default();
    source.lifecycle.entities.extend((1..=n).map(EntityId::new));
    source.lifecycle.roots.extend((1..=n).map(EntityId::new));
    source
        .model
        .carriers
        .insert(left, (1..=n).map(EntityId::new).collect());
    source
        .model
        .carriers
        .insert(right, (1..=n).map(EntityId::new).collect());
    source.model.relations.insert(
        relation,
        (1..=n)
            .map(|id| {
                vec![Value::LiveEntityRef {
                    entity_type: parent,
                    id: EntityId::new(id),
                }]
            })
            .collect::<Vec<_>>(),
    );
    let admitted = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
        RevisionId::new(1),
        &context,
        &registry,
        source.clone_non_relation_state(),
        &source,
    )
    .unwrap();
    let mut target = source.clone();
    for id in 1..=16 {
        target
            .model
            .carriers
            .get_mut(&left)
            .unwrap()
            .remove(&EntityId::new(id));
    }
    let target_state = target.clone_non_relation_state();
    let before = HeapProbe::snapshot();
    let domains = KernelAllocationCensus::snapshot();
    let start = Instant::now();
    let result = match args[1].as_str() {
        "old" => {
            let rebuilt = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                RevisionId::new(2),
                &context,
                &registry,
                target_state.clone(),
                &target,
            )
            .unwrap();
            assert!(
                kernel_validation::dynamic_violation_measure(
                    &context,
                    &registry,
                    &target,
                    rebuilt.dense_type_extents()
                )
                .unwrap()
                .is_zero()
            );
            rebuilt
        }
        "new" => admitted
            .derive_flat_mixed_successor1052(
                RevisionId::new(2),
                &registry,
                &target_state,
                &[],
                &target,
            )
            .unwrap()
            .unwrap(),
        _ => panic!("unknown mode"),
    };
    let ns = start.elapsed().as_nanos();
    let after = HeapProbe::snapshot();
    let after_domains = KernelAllocationCensus::snapshot();
    let emit = |domain: &str,
                a: cfmd_allocator::AllocationSnapshot,
                b: cfmd_allocator::AllocationSnapshot| {
        println!(
            "METRIC,{domain},{ns},{},{},{},{},{},{},{},{}",
            b.allocations - a.allocations,
            b.grows - a.grows,
            b.shrinks - a.shrinks,
            b.frees - a.frees,
            b.requested_bytes - a.requested_bytes,
            a.live_bytes,
            b.live_bytes,
            b.peak_live_bytes
        )
    };
    emit("heap", before, after);
    macro_rules! domains { ($($d:ident),*) => { $( emit(stringify!($d),domains.$d,after_domains.$d); )* } }
    domains!(
        persistent,
        native,
        physical,
        metadata,
        history,
        history_scratch,
        journal,
        codec,
        value
    );
    let oracle = RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
        RevisionId::new(2),
        &context,
        &registry,
        target_state,
        &target,
    )
    .unwrap();
    assert!(
        result
            .dense_type_extents()
            .equivalent_memberships1052(oracle.dense_type_extents())
    );
    for id in (1..=n).map(EntityId::new) {
        assert_eq!(
            result.dense_type_extents().contains(id, left),
            id.raw() > 16
        );
        assert!(result.dense_type_extents().contains(id, parent));
        let actual = result
            .dense_entity_ids()
            .local(id)
            .and_then(|local| result.live_ref_sensitivity().consumers(local));
        let expected = oracle
            .dense_entity_ids()
            .local(id)
            .and_then(|local| oracle.live_ref_sensitivity().consumers(local));
        assert_eq!(actual, expected);
    }
    assert!(
        kernel_validation::dynamic_violation_measure(
            &context,
            &registry,
            &target,
            result.dense_type_extents()
        )
        .unwrap()
        .is_zero()
    );
    println!("ORACLE,PASS");
}
