use super::*;
use std::time::Instant;

pub(super) fn relation(rows: usize, text_bytes: usize) -> InstalledRelation {
    let native = NativeRelation::typed_columnar(vec![
        NativeColumn::I64((0..rows).map(|i| i as i64 * 7).collect::<Vec<_>>().into()),
        NativeColumn::Bool((0..rows).map(|i| i % 3 == 0).collect::<Vec<_>>().into()),
        NativeColumn::Text((0..rows).map(|i| format!("{i:08}{}", "λ".repeat(text_bytes / 2))).collect::<Vec<_>>().into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into()),
        NativeColumn::F64Bits((0..rows).map(|i| (i as f64 / 3.0).to_bits()).collect::<Vec<_>>().into()),
    ]).unwrap();
    InstalledRelation::new(native)
}

pub(super) fn ids(base: &InstalledRelation, count: usize) -> Vec<PhysicalRowId> {
    let len = base.row_ids.len();
    let mut current = (0..len).collect::<Vec<_>>();
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let at = (i * 577 + 17) % current.len();
        out.push(base.row_id_at(current.swap_remove(at)).unwrap());
    }
    out
}

pub(super) fn sequential(base: &mut InstalledRelation, removed: &[PhysicalRowId]) {
    for &id in removed {
        let position = base.position(id).unwrap();
        assert_eq!(base.remove_row(position).unwrap(), id);
    }
}

pub(super) fn compare_states(a: &InstalledRelation, b: &InstalledRelation) {
    assert_eq!(a.row_ids, b.row_ids);
    assert_eq!(a.slots, b.slots);
    assert_eq!(a.free_slots, b.free_slots);
    assert_eq!(a.logical_head, b.logical_head);
    assert_eq!(a.logical_tail, b.logical_tail);
    let ia = a.ordered_rows_with_positions().collect::<Result<Vec<_>, _>>().unwrap();
    let ib = b.ordered_rows_with_positions().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(ia, ib);
    for i in 0..a.row_ids.len() {
        assert_eq!(native_relation::materialize_native_row(&a.data, i).unwrap(),
                   native_relation::materialize_native_row(&b.data, i).unwrap());
    }
}

#[test]
fn cont884_batch_rebuild_matches_actual_typed_relation_row_removals() {
    for (n, batch) in [(35, 1), (35, 8), (256, 48), (1031, 130), (4097, 1024)] {
        let base = relation(n, 34);
        let original_ids = ids(&base, batch);
        let pinned = base.clone();
        let mut a = base.clone();
        let mut b = base;
        sequential(&mut a, &original_ids);
        b.remove_rows_rebuild_once(&original_ids).unwrap();
        compare_states(&a, &b);
        assert_eq!(pinned.row_ids.len(), n);
        let new_row = vec![Value::I64(991), Value::Bool(true), Value::Text("updated λ".into()), Value::F64Bits(1.25_f64.to_bits())];
        assert_eq!(a.push_row(&new_row).unwrap(), b.push_row(&new_row).unwrap());
        compare_states(&a, &b);
        assert_eq!(native_relation::native_row_count(&pinned.data), n);
    }
}

#[test]
fn cont884_shared_cow_batch_dispatch_preserves_primitive_relation_state() {
    for (n, removed) in [(8192, 1024), (32768, 4096)] {
        let base = relation(n, 128);
        let deletion = ids(&base, removed);
        let pinned = base.clone();
        let mut reference = base.clone();
        let mut candidate = base;
        assert!(candidate.row_ids.has_shared_root());
        sequential(&mut reference, &deletion);
        candidate.remove_rows(&deletion).unwrap();
        compare_states(&reference, &candidate);
        assert_eq!(pinned.row_ids.len(), n);
        assert_eq!(candidate.row_ids.len(), n - removed);
        let new_row = vec![Value::I64(992), Value::Bool(false), Value::Text("новое".into()), Value::F64Bits(3.5_f64.to_bits())];
        assert_eq!(reference.push_row(&new_row).unwrap(), candidate.push_row(&new_row).unwrap());
        compare_states(&reference, &candidate);
    }
}

#[test]
fn cont884_batch_invalid_or_aba_ids_fail_without_publication() {
    let mut relation = relation(8192, 16);
    let pinned = relation.clone();
    let mut deletion = ids(&relation, 1024);
    deletion[511] = deletion[510];
    assert!(relation.remove_rows(&deletion).is_err());
    assert_eq!(relation, pinned);
    let mut stale = ids(&relation, 1024);
    stale[777].generation += 1;
    assert!(relation.remove_rows(&stale).is_err());
    assert_eq!(relation, pinned);
}

#[test]
#[ignore = "explicit Release physical relation benchmark"]
fn cont884_installed_relation_batch_benchmark() {
    let shapes = [(8192, 64, 64), (8192, 1024, 64), (32768, 512, 128), (32768, 4096, 128)];
    let rounds = std::env::var("CONT884_ROUNDS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(10);
    let strategy = std::env::var("CONT884_STRATEGY").unwrap_or_else(|_| "both".into());
    for (n, deletes, text_bytes) in shapes {
        for pinned in [false, true] {
            let source = relation(n, text_bytes);
            let removed = ids(&source, deletes);
            for path in ["sequential", "batch"] {
                if strategy != "both" && strategy != path { continue; }
                let mut samples = Vec::with_capacity(rounds);
                for _ in 0..rounds {
                    let original = relation(n, text_bytes);
                    let snapshot = pinned.then(|| original.clone());
                    let mut current = original;
                    let now = Instant::now();
                    if path == "sequential" { sequential(&mut current, &removed); }
                    else { current.remove_rows_rebuild_once(&removed).unwrap(); }
                    samples.push(now.elapsed().as_secs_f64() * 1e6);
                    std::hint::black_box(current.row_ids.len());
                    drop(snapshot);
                }
                samples.sort_by(f64::total_cmp);
                let p50 = samples[samples.len()/2];
                let p95 = samples[(samples.len() * 95 / 100).min(samples.len()-1)];
                eprintln!("CONT884_ACTUAL_RELATION|path={path}|n={n}|deletes={deletes}|text={text_bytes}|pinned={pinned}|rounds={rounds}|p50_us={p50:.3}|p95_us={p95:.3}");
            }
        }
    }
}
