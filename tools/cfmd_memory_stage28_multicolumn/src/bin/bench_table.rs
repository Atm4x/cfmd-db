use cfmd_memory_stage23_admission::Quota;
use cfmd_memory_stage27_bounded_staging as old;
use cfmd_memory_stage28_multicolumn as new;
use std::time::Instant;
fn stat(mut a: Vec<f64>) -> (f64, f64, f64) {
    a.sort_by(f64::total_cmp);
    let n = a.len();
    (a[n / 2], a[n * 95 / 100], a[n * 99 / 100])
}
fn main() {
    println!("rows,page,text_bytes,backend,mode,p50_us,p95_us,p99_us,attempts,peak_bytes");
    for (rows, page, text_bytes) in [
        (512usize, 32usize, 32usize),
        (2048, 32, 256),
        (8192, 8, 32),
        (8192, 32, 128),
        (65536, 32, 64),
    ] {
        let nums: Vec<_> = (0..rows).map(|i| i as i64 * 17).collect();
        let texts: Vec<_> = (0..rows)
            .map(|i| format!("λ{i:08}{}", "v".repeat(text_bytes.saturating_sub(10))))
            .collect();
        let string_refs: Vec<_> = texts.iter().map(String::as_str).collect();
        let mut order = ["single", "atomic_two"];
        if std::env::var_os("STAGE28_REVERSE").is_some() {
            order.reverse();
        }
        for backend in order {
            for mode in ["abort", "commit"] {
                let q = Quota::new(300_000_000);
                let mut samples = Vec::with_capacity(101);
                let max_pages = rows.div_ceil(page) * 2 + 64;
                if backend == "single" {
                    let refs: Vec<_> = nums
                        .iter()
                        .zip(&texts)
                        .map(|(&number, text)| old::RowRef { number, text })
                        .collect();
                    let mut a = old::PageArena::try_new(&q, page, max_pages, 8, &refs).unwrap();
                    let pin = a.pin_current();
                    q.fail_on_attempt(0);
                    for i in 0..101 {
                        let at = (i * 241 + 7) % a.rows();
                        let now = Instant::now();
                        let p = a.prepare_swap_remove(at).unwrap();
                        if mode == "commit" {
                            p.commit();
                        } else {
                            drop(p);
                        }
                        samples.push(now.elapsed().as_nanos() as f64 / 1000.0);
                    }
                    a.unpin(pin).unwrap();
                } else {
                    let mut a =
                        new::Table::try_new(&q, page, max_pages, 8, &nums, &string_refs).unwrap();
                    let pin = a.pin_current();
                    q.fail_on_attempt(0);
                    for i in 0..101 {
                        let at = (i * 241 + 7) % a.rows();
                        let now = Instant::now();
                        let p = a.prepare_swap_remove(at).unwrap();
                        if mode == "commit" {
                            p.commit();
                        } else {
                            drop(p);
                        }
                        samples.push(now.elapsed().as_nanos() as f64 / 1000.0);
                    }
                    a.unpin(pin).unwrap();
                }
                let (p50, p95, p99) = stat(samples);
                println!(
                    "{rows},{page},{text_bytes},{backend},{mode},{p50:.5},{p95:.5},{p99:.5},{},{}",
                    q.attempts(),
                    q.peak()
                );
                assert_eq!(q.live(), 0);
            }
        }
    }
}
