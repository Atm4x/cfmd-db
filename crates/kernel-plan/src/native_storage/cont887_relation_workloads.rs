use super::*;

#[test]
fn cont887_typed_nonprefix_batch_preserves_all_physical_identity_and_shared_text() {
    for (rows, deletes) in [(1024, 128), (8192, 1024)] {
        let initial = cont884_relation_workloads::relation(rows, 256);
        let removed = (rows / 2..rows / 2 + deletes)
            .rev().map(|position| initial.row_id_at(position).unwrap()).collect::<Vec<_>>();
        let pinned = initial.clone();
        let mut expected = initial.clone();
        let mut actual = initial;
        cont884_relation_workloads::sequential(&mut expected, &removed);
        actual.remove_rows_rebuild_once(&removed).unwrap();
        cont884_relation_workloads::compare_states(&expected, &actual);
        let (NativeRelation::TypedColumnar { columns: before, .. }, NativeRelation::TypedColumnar { columns: after, .. }) = (&pinned.data, &actual.data) else { panic!("typed columns required"); };
        let (NativeColumn::Text(source), NativeColumn::Text(result)) = (&before[2], &after[2]) else { panic!("text required"); };
        assert!(source.shared_structural_node_count_with(result) > 3);
        assert!(source.shares_page_with(result, 0));
        assert_ne!(actual.row_ids, pinned.row_ids);
        let inserted = vec![Value::I64(777), Value::Bool(true), Value::Text("new row".into()), Value::F64Bits(1_f64.to_bits())];
        assert_eq!(expected.push_row(&inserted).unwrap(), actual.push_row(&inserted).unwrap());
        cont884_relation_workloads::compare_states(&expected, &actual);
    }
}

#[test]
fn cont887_random_nonprefix_does_not_falsely_reuse_changed_pages() {
    let original = cont884_relation_workloads::relation(8192, 64);
    let deleted = cont884_relation_workloads::ids(&original, 1024);
    let saved = original.clone();
    let mut actual = original;
    let mut expected = saved.clone();
    cont884_relation_workloads::sequential(&mut expected, &deleted);
    actual.remove_rows_rebuild_once(&deleted).unwrap();
    cont884_relation_workloads::compare_states(&expected, &actual);
    assert_eq!(saved.row_ids.len(), 8192);
}
