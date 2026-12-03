use cfmd_memory_stage23_admission::Quota;
use cfmd_memory_stage26_multilevel_arena as old;
use cfmd_memory_stage27_bounded_staging as new;
use std::time::Instant;

fn data(rows: usize, bytes: usize) -> (Vec<i64>, Vec<String>) {
    let numbers = (0..rows)
        .map(|i| (i as i64).wrapping_mul(313) - 73)
        .collect();
    let strings = (0..rows)
        .map(|i| {
            let prefix = format!("λ{i:08}|");
            format!("{prefix}{}", "q".repeat(bytes.saturating_sub(prefix.len())))
        })
        .collect();
    (numbers, strings)
}

fn quantiles(mut n: Vec<f64>) -> (f64, f64, f64) {
    n.sort_by(|a, b| a.total_cmp(b));
    let len = n.len();
    (n[len / 2], n[len * 95 / 100], n[len * 99 / 100])
}

fn verify() {
    let mut states: usize = 0;
    let mut updates: usize = 0;
    let mut trials: usize = 0;
    for (rows, page, text_bytes, steps) in [
        (520, 8, 20, 500),
        (2048, 32, 256, 1200),
        (4128, 8, 64, 1400),
        (8192, 32, 64, 1600),
        (33000, 256, 32, 600),
        (66000, 32, 20, 400),
    ] {
        let (mut nums, mut strings) = data(rows, text_bytes);
        let pinned_nums = nums.clone();
        let pinned_strings = strings.clone();
        let quota_old = Quota::new(256_000_000);
        let quota_new = Quota::new(256_000_000);
        let old_input: Vec<_> = nums
            .iter()
            .zip(&strings)
            .map(|(&number, text)| old::RowRef { number, text })
            .collect();
        let new_input: Vec<_> = nums
            .iter()
            .zip(&strings)
            .map(|(&number, text)| new::RowRef { number, text })
            .collect();
        let max_pages = rows.div_ceil(page) * 2 + 40;
        let mut baseline =
            old::PageArena::try_new(&quota_old, page, max_pages, 8, &old_input).unwrap();
        let mut candidate =
            new::PageArena::try_new(&quota_new, page, max_pages, 8, &new_input).unwrap();
        let old_pin = baseline.pin_current();
        let new_pin = candidate.pin_current();
        for step in 0..steps {
            let index = ((step * 1709 + step * step * 13 + 19) ^ (step * 173)) % nums.len();
            if step % 23 == 0 {
                let original_old = quota_old.live();
                let original_new = quota_new.live();
                drop(baseline.prepare_swap_remove(index).unwrap());
                drop(candidate.prepare_swap_remove(index).unwrap());
                assert_eq!(quota_old.live(), original_old);
                assert_eq!(quota_new.live(), original_new);
                trials += 1;
            }
            baseline.prepare_swap_remove(index).unwrap().commit();
            candidate.prepare_swap_remove(index).unwrap().commit();
            nums.swap_remove(index);
            strings.swap_remove(index);
            updates += 1;
            for at in [
                0,
                index.min(nums.len() - 1),
                nums.len() / 2,
                nums.len() - 1,
                (step * 313) % nums.len(),
            ] {
                let a = baseline.at(baseline.current(), at).unwrap();
                let b = candidate.at(candidate.current(), at).unwrap();
                assert_eq!(
                    (a.number, a.text),
                    (nums[at], strings[at].as_str()),
                    "baseline at {at}"
                );
                assert_eq!((b.number, b.text), (a.number, a.text), "candidate at {at}");
                states += 1;
            }
            if step % 37 == 0 {
                for at in [0, rows / 2, rows - 1] {
                    let a = baseline.at(old_pin, at).unwrap();
                    let b = candidate.at(new_pin, at).unwrap();
                    assert_eq!(
                        (a.number, a.text),
                        (pinned_nums[at], pinned_strings[at].as_str())
                    );
                    assert_eq!((b.number, b.text), (a.number, a.text));
                    states += 1;
                }
            }
        }
        baseline.unpin(old_pin).unwrap();
        candidate.unpin(new_pin).unwrap();
        drop(baseline);
        drop(candidate);
        assert_eq!(quota_old.live(), 0);
        assert_eq!(quota_new.live(), 0);
        println!("verify case rows={rows} page={page} steps={steps} PASS");
    }
    println!(
        "VERIFY PASS: {states} compared observed rows, {updates} exact updates, {trials} cancellations, historical isolation"
    );
}

fn bench(churn: bool) {
    println!(
        "operation,rows,bytes,page,held,backend,steps,p50_us,p95_us,p99_us,alloc_attempts,peak_bytes,dir_entries_copied"
    );
    for (rows, bytes, page, held, steps) in [
        (512usize, 32usize, 32usize, false, 151usize),
        (2048, 256, 32, true, 151),
        (8192, 64, 32, true, 151),
        (8192, 64, 8, true, 151),
        (8192, 256, 256, true, 151),
        (65536, 32, 32, true, 151),
        (65536, 32, 8, true, 151),
    ] {
        let (nums, texts) = data(rows, bytes);
        let order = if std::env::var_os("STAGE27_AB_REVERSE").is_some() {
            ["stage27", "stage26"]
        } else {
            ["stage26", "stage27"]
        };
        for backend in order {
            let quota = Quota::new(256_000_000);
            let mut elapsed = Vec::with_capacity(steps);
            let mut copied_dirs = 0usize;
            let max_pages = rows.div_ceil(page) * 2 + 50;
            if backend == "stage26" {
                let rows_ref: Vec<_> = nums
                    .iter()
                    .zip(&texts)
                    .map(|(&number, text)| old::RowRef { number, text })
                    .collect();
                let mut arena =
                    old::PageArena::try_new(&quota, page, max_pages, 8, &rows_ref).unwrap();
                let history = held.then(|| arena.pin_current());
                quota.fail_on_attempt(0);
                for step in 0..steps {
                    let at = (step * 383 + 17) % if churn { arena.rows() } else { rows };
                    let start = Instant::now();
                    let pending = arena.prepare_swap_remove(at).unwrap();
                    copied_dirs += pending.copied().copied_directory_entries;
                    if churn {
                        pending.commit();
                    } else {
                        drop(pending);
                    }
                    elapsed.push(start.elapsed().as_nanos() as f64 / 1000.0);
                }
                if let Some(id) = history {
                    arena.unpin(id).unwrap();
                }
            } else {
                let rows_ref: Vec<_> = nums
                    .iter()
                    .zip(&texts)
                    .map(|(&number, text)| new::RowRef { number, text })
                    .collect();
                let mut arena =
                    new::PageArena::try_new(&quota, page, max_pages, 8, &rows_ref).unwrap();
                let history = held.then(|| arena.pin_current());
                quota.fail_on_attempt(0);
                for step in 0..steps {
                    let at = (step * 383 + 17) % if churn { arena.rows() } else { rows };
                    let start = Instant::now();
                    let pending = arena.prepare_swap_remove(at).unwrap();
                    copied_dirs += pending.copied().copied_directory_entries;
                    if churn {
                        pending.commit();
                    } else {
                        drop(pending);
                    }
                    elapsed.push(start.elapsed().as_nanos() as f64 / 1000.0);
                }
                if let Some(id) = history {
                    arena.unpin(id).unwrap();
                }
            }
            let attempts = quota.attempts();
            let peak = quota.peak();
            let (p50, p95, p99) = quantiles(elapsed);
            println!(
                "{},{rows},{bytes},{page},{held},{backend},{steps},{p50:.4},{p95:.4},{p99:.4},{attempts},{peak},{copied_dirs}",
                if churn { "commit" } else { "abort" }
            );
        }
    }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("verify") => verify(),
        Some("bench") => bench(false),
        Some("churn") => bench(true),
        _ => panic!("select verify, bench, or churn"),
    }
}
