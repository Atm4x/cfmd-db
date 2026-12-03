use cfmd_runtime::{
    FullRevisionDatabase as Database, EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationResult,
    RelationSchema, Schema, TransactionId, Type, Value,
};

#[test]
fn batched_bag_support_preserves_duplicates_order_and_cold_reopen() {
    let path = std::env::temp_dir().join(format!(
        "cfmd-rnd62-bag-{}-{}.cfmd",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let relation = RelationId::new(980_621);
    let eq = EquivalenceId::new(980_622);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::create(&path, schema).unwrap();
    let mut expected = Vec::new();
    let mut seed = db.plan().unwrap();
    for i in 0..2048 {
        let row = vec![Value::I64(((i * 31) % 37) as i64)];
        seed.insert(relation, row.clone());
        expected.push(row);
    }
    db.commit_plan(&seed, TransactionId::new(980_623)).unwrap();
    let retained = db.snapshot().unwrap();
    let mut second = db.plan().unwrap();
    for i in 0..256 {
        let row = vec![Value::I64(((i * 13) % 37) as i64)];
        second.insert(relation, row.clone());
        expected.push(row);
    }
    db.commit_plan(&second, TransactionId::new(980_624))
        .unwrap();
    assert_eq!(
        retained
            .execute(&Query::scan(relation))
            .unwrap()
            .rows()
            .len(),
        2048
    );
    assert_eq!(
        db.snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap(),
        RelationResult::Bag(expected.clone())
    );
    drop(second);
    drop(seed);
    drop(retained);
    drop(db);
    let reopened = Database::open(&path).unwrap();
    assert_eq!(
        reopened
            .snapshot()
            .unwrap()
            .execute(&Query::scan(relation))
            .unwrap(),
        RelationResult::Bag(expected)
    );
    drop(reopened);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn batched_set_support_accepts_sorted_map_updates_from_unsorted_input() {
    let relation = RelationId::new(980_625);
    let eq = EquivalenceId::new(980_626);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::set(relation, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::memory_from_schema(schema).unwrap();
    let mut seed = db.plan().unwrap();
    for i in 0..1024 {
        seed.insert(relation, vec![Value::I64(((i * 257) % 1024) as i64)]);
    }
    db.commit_plan(&seed, TransactionId::new(980_627)).unwrap();
    let result = db
        .snapshot()
        .unwrap()
        .execute(&Query::scan(relation))
        .unwrap();
    let values = result
        .rows()
        .iter()
        .map(|row| match row.as_slice() {
            [Value::I64(value)] => *value,
            _ => panic!("unexpected set row"),
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(values, (0..1024).collect());
}
