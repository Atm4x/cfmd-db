use cfmd_runtime::{
    Database, EquivalenceId, Plan, PrimitiveEquivalence, Query, RelationId, RelationResult,
    RelationSchema, Schema, TransactionId, Type, Value,
};

const RELATION: RelationId = RelationId::new(83_501);
const EQ: EquivalenceId = EquivalenceId::new(83_502);

#[derive(Clone, Copy, Debug)]
enum Mutation {
    Insert(i64),
    Remove(i64),
}

fn batch_oracle(source: &[i64], mutations: &[Mutation]) -> Option<Vec<i64>> {
    let mut result = source.to_vec();
    for mutation in mutations {
        if let Mutation::Remove(value) = mutation {
            let index = result.iter().position(|candidate| candidate == value)?;
            result.remove(index);
        }
    }
    for mutation in mutations {
        if let Mutation::Insert(value) = mutation {
            result.push(*value);
        }
    }
    Some(result)
}

fn sequences<T: Clone>(alphabet: &[T], length: usize) -> Vec<Vec<T>> {
    let mut result = vec![Vec::new()];
    let mut level = vec![Vec::new()];
    for _ in 0..length {
        level = level
            .into_iter()
            .flat_map(|prefix| {
                alphabet.iter().cloned().map(move |item| {
                    let mut next = prefix.clone();
                    next.push(item);
                    next
                })
            })
            .collect();
        result.extend(level.clone());
    }
    result
}

fn exercise(plan: &mut Plan, mutation: Mutation) {
    match mutation {
        Mutation::Insert(value) => {
            plan.insert(RELATION, vec![Value::I64(value)]);
        }
        Mutation::Remove(value) => {
            plan.remove(RELATION, vec![Value::I64(value)]);
        }
    }
}

#[test]
fn actual_cfmd_candidates_match_source_relative_batch_first_unused() {
    let schema = Schema::builder()
        .equivalence(EQ, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(RELATION, [Type::i64()], [EQ]))
        .build()
        .unwrap();
    let mutations = [
        Mutation::Insert(1),
        Mutation::Insert(2),
        Mutation::Remove(1),
        Mutation::Remove(2),
    ];
    let mut checked = 0;
    for source in sequences(&[1_i64, 2_i64], 2) {
        let database = Database::memory_from_schema(schema.clone()).unwrap();
        if !source.is_empty() {
            let mut seed = database.plan().unwrap();
            for item in &source {
                seed.insert(RELATION, vec![Value::I64(*item)]);
            }
            database
                .commit_plan(&seed, TransactionId::new(83_500 + source.len() as u128))
                .unwrap();
        }
        for trace in sequences(&mutations, 3) {
            if trace.is_empty() {
                continue;
            }
            let mut plan = database.plan().unwrap();
            for &step in &trace {
                exercise(&mut plan, step);
            }
            let expected = batch_oracle(&source, &trace);
            let result = plan.candidate();
            assert_eq!(
                result.is_ok(),
                expected.is_some(),
                "source={source:?}, trace={trace:?}, result={result:?}"
            );
            if let Some(expected) = expected {
                let actual = result.unwrap().execute(&Query::scan(RELATION)).unwrap();
                let expected = RelationResult::Bag(
                    expected.into_iter().map(|v| vec![Value::I64(v)]).collect(),
                );
                assert_eq!(actual, expected, "source={source:?}, trace={trace:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > 100);
}
