use cfmd_runtime::{
    FullRevisionDatabase as Database, EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Schema,
    TransactionId, Type, Value,
};
use std::collections::BTreeMap;

fn frequencies(rows: &[Vec<Value>]) -> BTreeMap<i64, usize> {
    let mut frequencies = BTreeMap::new();
    for row in rows {
        let [Value::I64(value)] = row.as_slice() else {
            panic!("unexpected row type");
        };
        *frequencies.entry(*value).or_default() += 1;
    }
    frequencies
}

#[test]
fn source_bound_replay_preserves_bag_fifo_set_and_retained_snapshots() {
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont238-source-bound-{}.cfmd",
        std::process::id()
    ));
    let bag = RelationId::new(238_101);
    let set = RelationId::new(238_102);
    let eq = EquivalenceId::new(238_103);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(bag, [Type::i64()], [eq]))
        .relation(RelationSchema::set(set, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::create(&path, schema).unwrap();
    let mut seed = db.plan().unwrap();
    for value in [1, 1, 1, 2, 3] {
        seed.insert(bag, vec![Value::I64(value)]);
    }
    for value in [10, 20] {
        seed.insert(set, vec![Value::I64(value)]);
    }
    db.commit_plan(&seed, TransactionId::new(238_001)).unwrap();
    let retained = db.snapshot().unwrap();
    let seed_bag = retained.execute(&Query::scan(bag)).unwrap();
    let seed_set = retained.execute(&Query::scan(set)).unwrap();
    for (tx, remove_bag, insert_bag, remove_set, insert_set) in [
        (238_002, Some(1), Some(4), Some(10), Some(11)),
        (238_003, Some(1), Some(2), None, None),
        (238_004, Some(3), Some(4), Some(20), Some(21)),
        (238_005, Some(1), Some(4), None, None),
    ] {
        let mut plan = db.plan().unwrap();
        if let Some(value) = remove_bag {
            plan.remove(bag, vec![Value::I64(value)]);
        }
        if let Some(value) = insert_bag {
            plan.insert(bag, vec![Value::I64(value)]);
        }
        if let Some(value) = remove_set {
            plan.remove(set, vec![Value::I64(value)]);
        }
        if let Some(value) = insert_set {
            plan.insert(set, vec![Value::I64(value)]);
        }
        db.commit_plan(&plan, TransactionId::new(tx)).unwrap();
    }
    assert_eq!(retained.execute(&Query::scan(bag)).unwrap(), seed_bag);
    assert_eq!(retained.execute(&Query::scan(set)).unwrap(), seed_set);
    let final_snapshot = db.snapshot().unwrap();
    let expected_bag = frequencies(final_snapshot.execute(&Query::scan(bag)).unwrap().rows());
    let expected_set = frequencies(final_snapshot.execute(&Query::scan(set)).unwrap().rows());
    assert_eq!(expected_bag, BTreeMap::from([(2, 2), (4, 3)]));
    assert_eq!(expected_set, BTreeMap::from([(11, 1), (21, 1)]));
    drop(final_snapshot);
    drop(retained);
    drop(db);
    let reopened = Database::open(&path).unwrap();
    let read = reopened.snapshot().unwrap();
    assert_eq!(
        frequencies(read.execute(&Query::scan(bag)).unwrap().rows()),
        expected_bag
    );
    assert_eq!(
        frequencies(read.execute(&Query::scan(set)).unwrap().rows()),
        expected_set
    );
    drop(read);
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}
