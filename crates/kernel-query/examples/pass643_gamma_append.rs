use std::{hint::black_box, time::Instant};

use kernel_model::{SharedRelationRows, Value};
use kernel_query::{RelExpr, RelationDelta};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};

fn main() {
    let size: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "10000".into())
        .parse()
        .unwrap();
    let repeats: usize = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "25".into())
        .parse()
        .unwrap();
    let repeats_f64 = f64::from(u32::try_from(repeats).expect("repeat count exceeds u32"));
    let relation = SemanticId::new(9381);
    let gamma = SemanticId::new(9382);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    context.environment.pin_module(gamma, digest);
    context
        .schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![gamma],
            },
        })
        .unwrap();
    let source = SharedRelationRows::from(
        (0..size)
            .map(|index| vec![Value::Text(format!("row-{}", index % 257).into())])
            .collect::<Vec<_>>(),
    );
    let successor = source.append_persistent(vec![vec![Value::Text("ROW-1".into())]]);
    let result_type = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let oracle = RelationDelta::between_rows(
        source.iter(),
        successor.iter(),
        result_type,
        &context,
        &registry,
    )
    .unwrap();
    let fast = successor
        .certified_appended_suffix_from(&source)
        .expect("immutable append");
    assert_eq!(fast, oracle.inserted);
    assert!(oracle.removed.is_empty());
    for _ in 0..5 {
        black_box(
            RelationDelta::between_rows(
                source.iter(),
                successor.iter(),
                oracle.result_type.clone(),
                &context,
                &registry,
            )
            .unwrap(),
        );
        black_box(successor.certified_appended_suffix_from(&source));
    }
    let start = Instant::now();
    for _ in 0..repeats {
        black_box(
            RelationDelta::between_rows(
                source.iter(),
                successor.iter(),
                oracle.result_type.clone(),
                &context,
                &registry,
            )
            .unwrap(),
        );
    }
    let oracle_us = start.elapsed().as_secs_f64() * 1_000_000.0 / repeats_f64;
    let start = Instant::now();
    for _ in 0..repeats {
        black_box(successor.certified_appended_suffix_from(&source));
    }
    let witness_us = start.elapsed().as_secs_f64() * 1_000_000.0 / repeats_f64;
    println!("rows={size},repeats={repeats},oracle_us={oracle_us:.6},witness_us={witness_us:.6}");
}
