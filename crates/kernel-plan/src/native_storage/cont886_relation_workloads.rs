use super::*;

#[test]
fn cont886_shared_prefix_pages_survive_typed_batch_suffix_removal() {
    for (rows, deletes) in [(97, 33), (1024, 500), (8192, 4096)] {
        let base = cont884_relation_workloads::relation(rows, 128);
        let removal = (rows - deletes..rows)
            .rev()
            .map(|index| base.row_id_at(index).unwrap())
            .collect::<Vec<_>>();
        let pinned = base.clone();
        let mut expected = base.clone();
        let mut actual = base;
        cont884_relation_workloads::sequential(&mut expected, &removal);
        actual.remove_rows_rebuild_once(&removal).unwrap();
        cont884_relation_workloads::compare_states(&expected, &actual);
        let (NativeRelation::TypedColumnar { columns: original, .. }, NativeRelation::TypedColumnar { columns: result, .. }) = (&pinned.data, &actual.data) else { panic!("typed source and destination expected"); };
        let (NativeColumn::Text(left), NativeColumn::Text(right)) = (&original[2], &result[2]) else { panic!("text columns expected"); };
        assert!(left.shares_page_with(right, 0));
        if rows - deletes > 32 {
            assert!(left.shares_page_with(right, 32));
        }
        assert_eq!(pinned.row_ids.len(), rows);
        assert_eq!(actual.row_ids.len(), rows - deletes);
        let inserted = vec![Value::I64(77_777), Value::Bool(true), Value::Text("reused-slot".into()), Value::F64Bits(4_f64.to_bits())];
        assert_eq!(expected.push_row(&inserted).unwrap(), actual.push_row(&inserted).unwrap());
        cont884_relation_workloads::compare_states(&expected, &actual);
    }
}

#[test]
fn cont886_nonprefix_selection_has_no_false_cow_sharing_and_invalid_index_rejected() {
    let original = (0..130).map(|i| format!("length-{i:04}-{}", "x".repeat(64))).collect::<Vec<_>>();
    let source = PersistentPhysicalVec::from(original);
    let reversed = (0..130).rev().collect::<Vec<_>>();
    let selected = select_persistent_positions(&source, &reversed).unwrap();
    assert_ne!(source[0], selected[0]);
    assert!(!source.shares_page_with(&selected, 0));
    assert_eq!(selected.len(), 130);
    assert!(select_persistent_positions(&source, &[0, 1, 130]).is_err());
    let prefix = select_persistent_positions(&source, &(0..65).collect::<Vec<_>>()).unwrap();
    assert!(source.shares_page_with(&prefix, 0));
    assert!(source.shares_page_with(&prefix, 32));
    assert_eq!(source.len(), 130);
    assert_eq!(prefix.len(), 65);
}

#[test]
fn cont886_compact_i64_prefix_uses_original_selection_not_extra_root_cow() {
    let values = PersistentPhysicalVec::from((0..1024_i64).collect::<Vec<_>>());
    let selected = select_persistent_positions(&values, &(0..512).collect::<Vec<_>>()).unwrap();
    assert_eq!(selected.len(), 512);
    assert!(!values.shares_page_with(&selected, 0));
    assert_eq!(values[511], selected[511]);
}
