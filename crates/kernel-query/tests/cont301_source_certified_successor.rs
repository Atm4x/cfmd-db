use kernel_model::Value;
use kernel_query::{RelExpr, RelationBaseWitness, RelationDelta};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId, StableRowHandle};

fn witness_fixture(set: bool) -> (SemanticContext, SemanticRegistry, SemanticId) {
    let relation = SemanticId::new(30101);
    let equivalence = SemanticId::new(30102);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(30103));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(30104));
    let semantics = if set {
        RelationSemantics::Set {
            column_equivalences: vec![equivalence],
        }
    } else {
        RelationSemantics::Bag {
            column_equivalences: vec![equivalence],
        }
    };
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics,
        })
        .unwrap();
    (
        SemanticContext {
            schema,
            environment,
        },
        registry,
        relation,
    )
}

fn row(value: &str) -> Vec<Value> {
    vec![Value::Text(value.into())]
}

#[test]
fn cont301_bag_certified_successor_rejects_equal_value_foreign_authority() {
    let (context, registry, relation) = witness_fixture(false);
    let result_type = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let source = RelationBaseWitness::build(
        RevisionId::new(30110),
        relation,
        &[row("A"), row("a"), row("B")],
        result_type.clone(),
        &context,
        &registry,
    )
    .unwrap();
    let delta = RelationDelta {
        removed: vec![row("a")],
        inserted: vec![row("C")],
        result_type: result_type.clone(),
    };
    let receipt = source
        .advance_with_source_positions(RevisionId::new(30111), &delta, &registry)
        .unwrap();
    assert_eq!(
        receipt.removed_handles(),
        &[StableRowHandle {
            slot: 0,
            generation: 0
        }]
    );
    assert_eq!(
        receipt.inserted_handles(),
        &[StableRowHandle {
            slot: 3,
            generation: 0
        }]
    );
    assert!(receipt.certifies_transition(&source, RevisionId::new(30111), &delta));
    assert!(
        receipt
            .successor()
            .clone()
            .certifies_same_base(receipt.successor())
    );

    let independent = RelationBaseWitness::build(
        RevisionId::new(30111),
        relation,
        &[row("a"), row("B"), row("C")],
        result_type,
        &context,
        &registry,
    )
    .unwrap();
    assert!(!independent.certifies_same_base(receipt.successor()));
    assert!(!receipt.certifies_transition(&independent, RevisionId::new(30111), &delta,));
}

#[test]
fn cont301_set_certified_successor_is_exact_source_bound() {
    let (context, registry, relation) = witness_fixture(true);
    let result_type = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let source = RelationBaseWitness::build(
        RevisionId::new(30120),
        relation,
        &[row("A"), row("B")],
        result_type.clone(),
        &context,
        &registry,
    )
    .unwrap();
    let delta = RelationDelta {
        removed: vec![row("a")],
        inserted: vec![row("C")],
        result_type,
    };
    let receipt = source
        .advance_with_source_positions(RevisionId::new(30121), &delta, &registry)
        .unwrap();
    assert_eq!(
        receipt.removed_handles(),
        &[StableRowHandle {
            slot: 0,
            generation: 0
        }]
    );
    assert!(
        receipt
            .successor()
            .clone()
            .certifies_same_base(receipt.successor())
    );
    assert!(!receipt.certifies_transition(&source, RevisionId::new(30122), &delta));
    let foreign_source = RelationBaseWitness::build(
        RevisionId::new(30120),
        relation,
        &[row("A"), row("B")],
        RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap(),
        &context,
        &registry,
    )
    .unwrap();
    assert!(!receipt.certifies_transition(&foreign_source, RevisionId::new(30121), &delta,));
}
