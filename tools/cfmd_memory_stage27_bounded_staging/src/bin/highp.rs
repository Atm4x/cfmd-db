use cfmd_memory_stage23_admission::Quota;
use cfmd_memory_stage26_multilevel_arena as old;
use cfmd_memory_stage27_bounded_staging as new;
use std::time::Instant;
fn quant(mut a: Vec<f64>) -> (f64, f64, f64) {
    a.sort_by(f64::total_cmp);
    let n = a.len();
    (a[n / 2], a[n * 95 / 100], a[n * 99 / 100])
}
fn main() {
    println!(
        "rows,page,pages,backend,mode,p50_us,p95_us,p99_us,attempts,peak_bytes,logical_copied_ids"
    );
    for (rows, page) in [(131072usize, 4usize), (524288, 4)] {
        let numbers: Vec<_> = (0..rows).map(|x| x as i64).collect();
        let texts: Vec<_> = (0..rows).map(|_| "λv".to_string()).collect();
        let max_pages = rows.div_ceil(page) * 2 + 64;
        let order = if std::env::var_os("STAGE27_AB_REVERSE").is_some() {
            ["stage27", "stage26"]
        } else {
            ["stage26", "stage27"]
        };
        for backend in order {
            for mode in ["abort", "commit"] {
                let quota = Quota::new(256_000_000);
                let mut samples = Vec::with_capacity(101);
                let mut copied = 0usize;
                if backend == "stage26" {
                    let refs: Vec<_> = numbers
                        .iter()
                        .zip(&texts)
                        .map(|(&number, text)| old::RowRef { number, text })
                        .collect();
                    let mut a = old::PageArena::try_new(&quota, page, max_pages, 8, &refs).unwrap();
                    let history = a.pin_current();
                    quota.fail_on_attempt(0);
                    for i in 0..101 {
                        let at = (i * 173 + 11) % a.rows();
                        let start = Instant::now();
                        let op = a.prepare_swap_remove(at).unwrap();
                        copied += op.copied().copied_directory_entries;
                        if mode == "commit" {
                            op.commit();
                        } else {
                            drop(op);
                        }
                        samples.push(start.elapsed().as_nanos() as f64 / 1000.0);
                    }
                    a.unpin(history).unwrap();
                } else {
                    let refs: Vec<_> = numbers
                        .iter()
                        .zip(&texts)
                        .map(|(&number, text)| new::RowRef { number, text })
                        .collect();
                    let mut a = new::PageArena::try_new(&quota, page, max_pages, 8, &refs).unwrap();
                    let history = a.pin_current();
                    quota.fail_on_attempt(0);
                    for i in 0..101 {
                        let at = (i * 173 + 11) % a.rows();
                        let start = Instant::now();
                        let op = a.prepare_swap_remove(at).unwrap();
                        copied += op.copied().copied_directory_entries;
                        if mode == "commit" {
                            op.commit();
                        } else {
                            drop(op);
                        }
                        samples.push(start.elapsed().as_nanos() as f64 / 1000.0);
                    }
                    a.unpin(history).unwrap();
                }
                let (p50, p95, p99) = quant(samples);
                println!(
                    "{rows},{page},{},{backend},{mode},{p50:.4},{p95:.4},{p99:.4},{},{},{}",
                    rows.div_ceil(page),
                    quota.attempts(),
                    quota.peak(),
                    copied
                );
                assert_eq!(quota.live(), 0);
            }
        }
    }
}
