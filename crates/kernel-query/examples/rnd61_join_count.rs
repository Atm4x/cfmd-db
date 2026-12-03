use kernel_model::{FiniteModel, Value};
use kernel_query::{AggregateSpec, RelExpr, RelationValue};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
use std::{hint::black_box, time::Instant};

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "20000".into())
        .parse()
        .unwrap();
    let keys: usize = std::env::args()
        .nth(2)
        .unwrap_or_else(|| n.to_string())
        .parse()
        .unwrap();
    let reps: usize = std::env::args()
        .nth(3)
        .unwrap_or_else(|| "5".into())
        .parse()
        .unwrap();
    assert!(keys != 0);
    let left = SemanticId::new(63001);
    let right = SemanticId::new(63002);
    let eq = SemanticId::new(63003);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut env = SemanticEnvironment::new(SemanticEnvId::new(63001));
    env.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(63001));
    for relation in [left, right] {
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq, eq],
                },
            })
            .unwrap();
    }
    let context = SemanticContext {
        schema,
        environment: env,
    };
    let mut model = FiniteModel::default();
    for rel in [left, right] {
        model.relations.insert(
            rel,
            (0..n)
                .map(|i| vec![Value::I64((i % keys) as i64), Value::I64(i as i64)])
                .collect(),
        );
    }
    let query = RelExpr::Group {
        input: Box::new(RelExpr::JoinEq {
            left: Box::new(RelExpr::Scan(left)),
            right: Box::new(RelExpr::Scan(right)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        }),
        group_columns: vec![],
        group_equivalences: vec![],
        aggregate: AggregateSpec::Count {
            result_equivalence: eq,
        },
    };
    let prepared = query.prepare(&context, &registry).unwrap();
    let mut times = Vec::new();
    for _ in 0..reps {
        let started = Instant::now();
        let result = prepared.evaluate(&model, &context, &registry).unwrap();
        let elapsed = started.elapsed().as_secs_f64() * 1000.0;
        let expected = (0..keys)
            .map(|k| {
                let amount = n / keys + usize::from(k < n % keys);
                amount * amount
            })
            .sum::<usize>();
        assert_eq!(
            result,
            RelationValue::Set {
                rows: vec![vec![Value::I64(expected as i64)]],
                column_equivalences: vec![eq]
            }
        );
        black_box(result);
        times.push(elapsed);
    }
    times.sort_by(f64::total_cmp);
    println!(
        "n={n},keys={keys},reps={reps},p50_ms={:.3},samples_ms={times:?}",
        times[reps / 2]
    );
}
