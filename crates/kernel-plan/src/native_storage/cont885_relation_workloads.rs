use super::*;

#[test]
fn compact_batch_mapping_preserves_reused_generation_ids_and_large_text() {
    let mut base = cont884_relation_workloads::relation(2048, 512);
    for _ in 0..1000 {
        base.remove_row(0).unwrap();
    }
    for i in 0..120 {
        base.push_row(&vec![
            Value::I64(90_000 + i),
            Value::Bool(i % 2 == 0),
            Value::Text(format!("lambda-{i}-{}", "a".repeat(1000)).into()),
            Value::F64Bits((i as f64).to_bits()),
        ]).unwrap();
    }
    let deleted = cont884_relation_workloads::ids(&base, 320);
    let old = base.clone();
    let mut expected = base.clone();
    let mut actual = base;
    cont884_relation_workloads::sequential(&mut expected, &deleted);
    actual.remove_rows_rebuild_once(&deleted).unwrap();
    cont884_relation_workloads::compare_states(&expected, &actual);
    assert_eq!(old.row_ids.len(), 1168);
    let mut duplicate = deleted;
    duplicate[150] = duplicate[149];
    let before = actual.clone();
    assert!(actual.remove_rows_rebuild_once(&duplicate).is_err());
    assert_eq!(actual, before);
}

#[test]
fn compact_batch_mapping_uses_original_source_positions_after_many_swap_moves() {
    for (rows, deletes) in [(97, 62), (4097, 3072), (8192, 4096)] {
        let original = cont884_relation_workloads::relation(rows, 8);
        let removed = cont884_relation_workloads::ids(&original, deletes);
        let snapshot = original.clone();
        let mut sequential = original.clone();
        let mut compact = original;
        cont884_relation_workloads::sequential(&mut sequential, &removed);
        compact.remove_rows_rebuild_once(&removed).unwrap();
        cont884_relation_workloads::compare_states(&sequential, &compact);
        assert_eq!(snapshot.row_ids.len(), rows);
    }
}
