use cfmd_runtime::{
    Database, EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationResult,
    RelationSchema, Schema, TransactionId, Type, Value,
};

#[test]
fn public_bag_join_count_matches_join_rows_and_retained_revision() {
    let left = RelationId::new(98701);
    let right = RelationId::new(98702);
    let eq = EquivalenceId::new(98703);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(left, [Type::i64()], [eq]))
        .relation(RelationSchema::bag(right, [Type::i64()], [eq]))
        .build()
        .unwrap();
    let db = Database::memory_from_schema(schema).unwrap();
    let mut plan = db.plan().unwrap();
    for i in 0..120 {
        plan.insert(left, vec![Value::I64(i % 3)]);
        plan.insert(right, vec![Value::I64(i % 3)]);
    }
    db.commit_plan(&plan, TransactionId::new(98704)).unwrap();
    let retained = db.snapshot().unwrap();
    let join = Query::scan(left).join_eq(Query::scan(right), 0, 0, eq);
    let count = join.clone().group_count(vec![], vec![], eq);
    assert_eq!(
        retained.execute(&count).unwrap(),
        RelationResult::Set {
            rows: vec![vec![Value::I64(4800)]],
            column_equivalences: vec![eq]
        }
    );
    let pairs = retained.execute(&join).unwrap();
    assert_eq!(pairs.rows().len(), 4800);

    let mut next = db.plan().unwrap();
    next.insert(left, vec![Value::I64(0)]);
    db.commit_plan(&next, TransactionId::new(98705)).unwrap();
    assert_eq!(
        retained.execute(&count).unwrap(),
        RelationResult::Set {
            rows: vec![vec![Value::I64(4800)]],
            column_equivalences: vec![eq]
        }
    );
    assert_eq!(
        db.snapshot().unwrap().execute(&count).unwrap(),
        RelationResult::Set {
            rows: vec![vec![Value::I64(4840)]],
            column_equivalences: vec![eq]
        }
    );
}
