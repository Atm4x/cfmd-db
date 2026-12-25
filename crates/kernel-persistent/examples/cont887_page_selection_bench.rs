use kernel_persistent::PersistentVecWithPage;
use std::{
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};

static CLONES: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, PartialEq, Eq)]
struct Payload(String);

impl Clone for Payload {
    fn clone(&self) -> Self {
        CLONES.fetch_add(1, Ordering::Relaxed);
        Self(self.0.clone())
    }
}

fn positions_after_deletes(rows: usize, deletes: usize, pattern: &str) -> Vec<usize> {
    let removed = match pattern {
        "middle" => (rows / 2..rows / 2 + deletes).rev().collect::<Vec<_>>(),
        "random" => {
            let mut candidate = (0..rows).collect::<Vec<_>>();
            let mut picks = Vec::with_capacity(deletes);
            for i in 0..deletes {
                let index = (i * 577 + 17) % candidate.len();
                picks.push(candidate.swap_remove(index));
            }
            picks
        }
        "suffix" => (rows - deletes..rows).rev().collect::<Vec<_>>(),
        _ => panic!("unknown pattern"),
    };
    let mut current = (0..rows).collect::<Vec<_>>();
    let mut positions_by_original = (0..rows).collect::<Vec<_>>();
    for original in removed {
        let at = positions_by_original[original];
        let moved = *current.last().unwrap();
        current.swap_remove(at);
        positions_by_original[original] = usize::MAX;
        if at < current.len() {
            positions_by_original[moved] = at;
        }
    }
    current
}

fn main() {
    let rows: usize = std::env::var("CONT887_ROWS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8192);
    let deletes: usize = std::env::var("CONT887_DELETES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1024);
    let rounds: usize = std::env::var("CONT887_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(21);
    let pattern = std::env::var("CONT887_PATTERN").unwrap_or_else(|_| "middle".into());
    let mode = std::env::var("CONT887_MODE").unwrap_or_else(|_| "reuse".into());
    assert!(deletes < rows && rounds > 0);
    let source: PersistentVecWithPage<Payload, 32> = (0..rows)
        .map(|i| Payload(format!("{i:08}-{}", "λ".repeat(128))))
        .collect();
    let positions = positions_after_deletes(rows, deletes, &pattern);
    let mut times = Vec::new();
    let mut min_shared = usize::MAX;
    let mut clone_events = Vec::new();
    for run in 0..rounds {
        CLONES.store(0, Ordering::Relaxed);
        let start = Instant::now();
        let selected: PersistentVecWithPage<Payload, 32> = match mode.as_str() {
            "reuse" => source
                .select_positions_reusing_pages(&positions, 4)
                .unwrap_or_else(|| positions.iter().map(|&i| source[i].clone()).collect()),
            "baseline" => positions.iter().map(|&i| source[i].clone()).collect(),
            _ => panic!("invalid mode"),
        };
        let elapsed = start.elapsed().as_secs_f64() * 1e6;
        let cloned = CLONES.load(Ordering::Relaxed);
        let shared = source.shared_structural_node_count_with(&selected);
        min_shared = min_shared.min(shared);
        assert_eq!(selected.len(), positions.len());
        if run == 0 || run == rounds - 1 {
            for (i, &from) in positions.iter().enumerate() {
                assert_eq!(selected[i], source[from]);
            }
        }
        black_box(&selected);
        times.push(elapsed);
        clone_events.push(cloned);
    }
    times.sort_by(f64::total_cmp);
    println!(
        "CONT887|mode={mode}|rows={rows}|deletes={deletes}|pattern={pattern}|rounds={rounds}|p50_us={:.3}|p95_us={:.3}|p99_us={:.3}|min_shared_nodes={min_shared}|clone_events={:?}|times_us={times:?}",
        times[times.len() / 2],
        times[(times.len() * 95 / 100).min(times.len() - 1)],
        times[(times.len() * 99 / 100).min(times.len() - 1)],
        clone_events
    );
}
