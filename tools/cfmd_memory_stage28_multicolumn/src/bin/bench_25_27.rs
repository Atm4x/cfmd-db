use cfmd_memory_stage23_admission::Quota;
use cfmd_memory_stage25_radix_arena as old;
use cfmd_memory_stage27_bounded_staging as new;
use std::time::Instant;

fn stats(mut samples: Vec<f64>) -> (f64, f64, f64) {
    samples.sort_by(f64::total_cmp);
    let n = samples.len();
    (samples[n / 2], samples[n * 95 / 100], samples[n * 99 / 100])
}

fn main() {
    println!(
        "rows,page,backend,mode,p50_us,p95_us,p99_us,attempts,peak_bytes,copy_entries,copy_nodes"
    );
    for (rows, page, bytes) in [
        (512usize, 32usize, 32usize),
        (2048, 32, 64),
        (8192, 8, 32),
        (8192, 256, 256),
        (65536, 8, 32),
        (65536, 32, 64),
        (131072, 4, 8),
        (524288, 4, 8),
    ] {
        let nums: Vec<_> = (0..rows).map(|i| (i as i64) * 31 - 7).collect();
        let texts: Vec<_> = (0..rows)
            .map(|i| format!("λ{i:08}{}", "x".repeat(bytes.saturating_sub(10))))
            .collect();
        let max_pages = rows.div_ceil(page) * 2 + 48;
        let mut order = ["stage25", "stage27"];
        if std::env::var_os("STAGE28_REVERSE").is_some() {
            order.reverse();
        }
        for backend in order {
            for mode in ["abort", "commit"] {
                let q = Quota::new(400_000_000);
                let mut samples = Vec::with_capacity(121);
                let mut copies = 0;
                let mut nodes = 0;
                if backend == "stage25" {
                    let input: Vec<_> = nums
                        .iter()
                        .zip(&texts)
                        .map(|(&number, text)| old::RowRef { number, text })
                        .collect();
                    let mut a = old::PageArena::try_new(&q, page, max_pages, 8, &input).unwrap();
                    let history = a.pin_current();
                    q.fail_on_attempt(0);
                    for i in 0..121usize {
                        let index = (i * 173 + 11) % a.rows();
                        let start = Instant::now();
                        let op = a.prepare_swap_remove(index).unwrap();
                        let w = op.copied();
                        copies += w.copied_directory_entries;
                        nodes += w.copied_directory_chunks;
                        if mode == "commit" {
                            op.commit();
                        } else {
                            drop(op);
                        }
                        samples.push(start.elapsed().as_nanos() as f64 / 1000.0);
                    }
                    a.unpin(history).unwrap();
                } else {
                    let input: Vec<_> = nums
                        .iter()
                        .zip(&texts)
                        .map(|(&number, text)| new::RowRef { number, text })
                        .collect();
                    let mut a = new::PageArena::try_new(&q, page, max_pages, 8, &input).unwrap();
                    let history = a.pin_current();
                    q.fail_on_attempt(0);
                    for i in 0..121usize {
                        let index = (i * 173 + 11) % a.rows();
                        let start = Instant::now();
                        let op = a.prepare_swap_remove(index).unwrap();
                        let w = op.copied();
                        copies += w.copied_directory_entries;
                        nodes += w.copied_directory_nodes;
                        if mode == "commit" {
                            op.commit();
                        } else {
                            drop(op);
                        }
                        samples.push(start.elapsed().as_nanos() as f64 / 1000.0);
                    }
                    a.unpin(history).unwrap();
                }
                let (p50, p95, p99) = stats(samples);
                println!(
                    "{rows},{page},{backend},{mode},{p50:.5},{p95:.5},{p99:.5},{},{},{copies},{nodes}",
                    q.attempts(),
                    q.peak()
                );
                assert_eq!(q.live(), 0);
            }
        }
    }
}
