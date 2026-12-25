use kernel_persistent::{
    PersistentVecWithPage, reset_persistent_diagnostics, take_persistent_diagnostics,
};
use std::{hint::black_box, time::Instant};

fn main() {
    let rows = std::env::var("CONT888_ROWS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8192_usize);
    let removed = std::env::var("CONT888_DELETES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1024_usize);
    let pattern = std::env::var("CONT888_PATTERN").unwrap_or_else(|_| "middle".into());
    let rounds = std::env::var("CONT888_ROUNDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(71_usize);
    let initial = (0..rows)
        .map(|i| format!("key-{i:07}-{}", "ν".repeat(128)))
        .collect::<Vec<_>>();
    let source: PersistentVecWithPage<String, 32> = initial.into();
    let snapshot = source.clone();
    let positions = if pattern == "middle" {
        (0..rows / 2)
            .chain(rows / 2 + removed..rows)
            .collect::<Vec<_>>()
    } else if pattern == "suffix" {
        (0..rows - removed).collect::<Vec<_>>()
    } else if pattern == "random" {
        let mut indices = (0..rows).collect::<Vec<_>>();
        for i in 0..removed {
            let at = (i * 577 + 17) % indices.len();
            indices.swap_remove(at);
        }
        indices
    } else {
        panic!("unknown pattern")
    };
    let expected_len = positions.len();
    let mut micros = Vec::with_capacity(rounds);
    for round in 0..rounds {
        let start = Instant::now();
        let selected = source
            .select_positions_reusing_pages(black_box(&positions), 4)
            .unwrap();
        let us = start.elapsed().as_secs_f64() * 1e6;
        assert_eq!(selected.len(), expected_len);
        if round == 0 {
            assert!(selected.iter().eq(positions.iter().map(|&i| &source[i])));
            assert!(snapshot.iter().eq(source.iter()));
        }
        black_box(selected);
        micros.push(us);
    }
    micros.sort_by(f64::total_cmp);
    reset_persistent_diagnostics();
    let selected = source
        .select_positions_reusing_pages(&positions, 4)
        .unwrap();
    let count = take_persistent_diagnostics();
    println!(
        "CONT888|rows={rows}|removed={removed}|pattern={pattern}|rounds={rounds}|p50_us={:.4}|p95_us={:.4}|p99_us={:.4}|node_total={}|node_shared={}|new_branches={}|new_leaves={}",
        micros[rounds / 2],
        micros[(rounds * 95 / 100).min(rounds - 1)],
        micros[(rounds * 99 / 100).min(rounds - 1)],
        selected.structural_node_count(),
        selected.shared_structural_node_count_with(&source),
        count.vec_branch_nodes_allocated,
        count.vec_leaf_nodes_allocated
    );
}
