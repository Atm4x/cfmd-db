use kernel_model::{FiniteModel, Value};
use kernel_query::{AggregateSpec, RelExpr, RelationValue};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};

fn run_oracle(
    left_set: bool,
    right_set: bool,
    rows_left: &[&str],
    rows_right: &[&str],
    reuse_relation: bool,
) {
    let left = SemanticId::new(8101);
    let right = if reuse_relation {
        left
    } else {
        SemanticId::new(8102)
    };
    let eq = SemanticId::new(8103);
    let count_eq = SemanticId::new(8104);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let count_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut env = SemanticEnvironment::new(SemanticEnvId::new(8101));
    env.pin_module(eq, digest);
    env.pin_module(count_eq, count_digest);
    let mut schema = Schema::new(SchemaRevisionId::new(8101));
    for (id, set) in [(left, left_set), (right, right_set)] {
        if schema.relation(id).is_some() {
            continue;
        }
        schema
            .define_relation(RelationDef {
                id,
                columns: vec![TypeExpr::Scalar(ScalarType::Text)],
                semantics: if set {
                    RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    }
                } else {
                    RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    }
                },
            })
            .unwrap();
    }
    let context = SemanticContext {
        schema,
        environment: env,
    };
    let mut model = FiniteModel::default();
    model.relations.insert(
        left,
        rows_left
            .iter()
            .map(|s| vec![Value::Text((*s).into())])
            .collect(),
    );
    if !reuse_relation {
        model.relations.insert(
            right,
            rows_right
                .iter()
                .map(|s| vec![Value::Text((*s).into())])
                .collect(),
        );
    }
    let join = RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(left)),
        right: Box::new(RelExpr::Scan(right)),
        left_column: 0,
        right_column: 0,
        equivalence: eq,
    };
    let group = RelExpr::Group {
        input: Box::new(join.clone()),
        group_columns: vec![],
        group_equivalences: vec![],
        aggregate: AggregateSpec::Count {
            result_equivalence: count_eq,
        },
    };
    let pairs = join.evaluate(&model, &context, &registry).unwrap();
    let result = group.evaluate(&model, &context, &registry).unwrap();
    assert_eq!(
        result,
        RelationValue::Set {
            rows: vec![vec![Value::I64(pairs.rows().len() as i64)]],
            column_equivalences: vec![count_eq],
        }
    );
}

#[test]
fn bag_join_count_matches_eager_pairs_on_empty_skew_and_casefold() {
    run_oracle(false, false, &[], &[], false);
    run_oracle(false, false, &[], &["a", "A"], false);
    run_oracle(false, false, &["b", "B"], &[], false);
    run_oracle(false, false, &["A", "a", "b"], &["a", "A", "B", "c"], false);
    run_oracle(false, false, &["x", "X", "x", "y"], &["Y", "X", "x"], false);
    run_oracle(false, false, &["a", "A", "b"], &[], true);
}

#[test]
fn set_and_mixed_join_count_preserve_existing_semantics() {
    run_oracle(true, true, &["a", "b"], &["A", "c"], false);
    run_oracle(false, true, &["a", "A", "b"], &["A", "B"], false);
    run_oracle(true, false, &["a", "b"], &["A", "a", "c"], false);
    run_oracle(true, true, &["a", "b"], &[], true);
}
