use cfmd::dynamic::{
    CompiledI64Pair, EquivalenceId, PrimitiveEquivalence, RelationId, RelationSchema, Type, Value,
};
use cfmd::{RevisionId, Schema};

#[test]
fn application_can_publish_source_native_registered_effects() {
    let left = RelationId::new(94001);
    let right = RelationId::new(94002);
    let eq = EquivalenceId::new(94003);
    let schema = Schema::builder()
        .equivalence(eq, PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(left, vec![Type::i64()], vec![eq]))
        .relation(RelationSchema::bag(right, vec![Type::i64()], vec![eq]))
        .build()
        .unwrap();
    let db = CompiledI64Pair::install(
        schema,
        left,
        right,
        eq,
        vec![vec![Value::I64(0)], vec![Value::I64(1)]],
        vec![vec![Value::I64(1)]],
    )
    .unwrap();
    let old = db.snapshot();
    assert_eq!(old.gamma_count(), 1);
    assert_eq!(old.anti_rows().unwrap(), vec![vec![Value::I64(0)]]);
    let outcome = db
        .commit_from(&old, right, vec![vec![Value::I64(0)]], vec![])
        .unwrap();
    assert_eq!(outcome.revision, RevisionId::new(1));
    assert_eq!(outcome.anti.removed, vec![vec![Value::I64(0)]]);
    assert_eq!(outcome.gamma.inserted, vec![vec![Value::I64(2)]]);
    assert_eq!(old.anti_count(), 1);
    assert_eq!(db.snapshot().anti_count(), 0);
    assert!(
        db.commit_from(&old, right, vec![vec![Value::I64(4)]], vec![])
            .is_err()
    );
}
