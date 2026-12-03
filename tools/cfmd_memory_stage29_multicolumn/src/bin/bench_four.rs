use cfmd_memory_stage23_admission::Quota;
use cfmd_memory_stage25_radix_arena as stage25;
use cfmd_memory_stage27_bounded_staging as stage27;
use cfmd_memory_stage28_multicolumn as stage28;
use cfmd_memory_stage29_multicolumn as stage29;
use std::time::Instant;

fn percentiles(mut samples: Vec<f64>) -> (f64, f64, f64) {
    samples.sort_by(f64::total_cmp);
    let n = samples.len();
    (samples[n / 2], samples[n * 95 / 100], samples[n * 99 / 100])
}

fn run_paired_25(
    q: &Quota,
    page: usize,
    max_pages: usize,
    nums: &[i64],
    texts: &[String],
    mode: &str,
) -> (Vec<f64>, usize) {
    let mut refs = Vec::new_in(q);
    refs.try_reserve_exact(nums.len()).unwrap();
    for (&number, text) in nums.iter().zip(texts) {
        refs.push(stage25::RowRef { number, text });
    }
    let mut a = stage25::PageArena::try_new(q, page, max_pages, 8, &refs).unwrap();
    drop(refs);
    let pin = a.pin_current();
    let retained = q.live();
    q.fail_on_attempt(0);
    let mut samples = Vec::with_capacity(101);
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
    drop(a);
    (samples, retained)
}

fn run_paired_27(
    q: &Quota,
    page: usize,
    max_pages: usize,
    nums: &[i64],
    texts: &[String],
    mode: &str,
) -> (Vec<f64>, usize) {
    let mut refs = Vec::new_in(q);
    refs.try_reserve_exact(nums.len()).unwrap();
    for (&number, text) in nums.iter().zip(texts) {
        refs.push(stage27::RowRef { number, text });
    }
    let mut a = stage27::PageArena::try_new(q, page, max_pages, 8, &refs).unwrap();
    drop(refs);
    let pin = a.pin_current();
    let retained = q.live();
    q.fail_on_attempt(0);
    let mut samples = Vec::with_capacity(101);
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
    drop(a);
    (samples, retained)
}

fn run_table28(
    q: &Quota,
    page: usize,
    max_pages: usize,
    nums: &[i64],
    texts: &[String],
    mode: &str,
) -> (Vec<f64>, usize) {
    let refs: Vec<_> = texts.iter().map(String::as_str).collect();
    let mut a = stage28::Table::try_new(q, page, max_pages, 8, nums, &refs).unwrap();
    let pin = a.pin_current();
    let retained = q.live();
    q.fail_on_attempt(0);
    let mut samples = Vec::with_capacity(101);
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
    drop(a);
    (samples, retained)
}

fn run_table29(
    q: &Quota,
    page: usize,
    max_pages: usize,
    nums: &[i64],
    texts: &[String],
    mode: &str,
) -> (Vec<f64>, usize) {
    let refs: Vec<_> = texts.iter().map(String::as_str).collect();
    let mut a = stage29::Table::try_new(q, page, max_pages, 8, nums, &refs).unwrap();
    let pin = a.pin_current();
    let retained = q.live();
    q.fail_on_attempt(0);
    let mut samples = Vec::with_capacity(101);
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
    drop(a);
    (samples, retained)
}

fn main() {
    println!(
        "rows,page,text_bytes,backend,mode,p50_us,p95_us,p99_us,attempts,live_bytes_at_pin,peak_quota_bytes"
    );
    let rotate: usize = std::env::var("STAGE29_ROTATE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    for (rows, page, text_bytes) in [
        (512usize, 32usize, 32usize),
        (2048, 32, 256),
        (8192, 8, 32),
        (8192, 32, 128),
        (65_536, 32, 64),
        (131_072, 4, 16),
    ] {
        let nums: Vec<_> = (0..rows).map(|i| i as i64 * 17).collect();
        let texts: Vec<_> = (0..rows)
            .map(|i| format!("λ{i:08}{}", "v".repeat(text_bytes.saturating_sub(10))))
            .collect();
        let mut backends = ["stage25", "stage27", "stage28", "stage29"];
        backends.rotate_left(rotate % 4);
        for backend in backends {
            for mode in ["abort", "commit"] {
                let q = Quota::new(900_000_000);
                let max_pages = rows.div_ceil(page) * 2 + 64;
                let (samples, retained) = match backend {
                    "stage25" => run_paired_25(&q, page, max_pages, &nums, &texts, mode),
                    "stage27" => run_paired_27(&q, page, max_pages, &nums, &texts, mode),
                    "stage28" => run_table28(&q, page, max_pages, &nums, &texts, mode),
                    "stage29" => run_table29(&q, page, max_pages, &nums, &texts, mode),
                    _ => unreachable!(),
                };
                let (p50, p95, p99) = percentiles(samples);
                println!(
                    "{rows},{page},{text_bytes},{backend},{mode},{p50:.5},{p95:.5},{p99:.5},{},{retained},{}",
                    q.attempts(),
                    q.peak()
                );
                assert_eq!(q.live(), 0);
            }
        }
    }
}
