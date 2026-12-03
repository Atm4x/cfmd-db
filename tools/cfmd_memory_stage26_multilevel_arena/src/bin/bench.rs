use cfmd_memory_stage23_admission::{AdmittedRelation, InitialColumn, Quota};
use cfmd_memory_stage26_multilevel_arena::{PageArena, RowRef};
use std::time::Instant;

fn summary(mut x: Vec<u128>) -> (f64, f64, f64) {
    x.sort_unstable();
    let n = x.len();
    (
        x[n / 2] as f64 / 1000.0,
        x[(n * 95 / 100).min(n - 1)] as f64 / 1000.0,
        x[(n * 99 / 100).min(n - 1)] as f64 / 1000.0,
    )
}

fn main() {
    println!(
        "rows,text_bytes,page_size,held,implementation,p50_us,p95_us,p99_us,quota_alloc_calls,peak_extra_bytes"
    );
    for (rows, bytes, page_size, held) in [
        (512, 32, 32, false),
        (512, 32, 32, true),
        (512, 256, 32, true),
        (2048, 64, 32, true),
        (2048, 256, 32, true),
        (2048, 256, 256, true),
        (8192, 64, 32, true),
        (8192, 256, 256, true),
    ] {
        let numbers: Vec<i64> = (0..rows as i64).collect();
        let texts: Vec<String> = (0..rows)
            .map(|i| {
                let prefix = format!("{i:07}|");
                format!("{}{}", prefix, "x".repeat(bytes - prefix.len()))
            })
            .collect();
        let borrowed: Vec<&str> = texts.iter().map(String::as_str).collect();
        let refs: Vec<_> = numbers
            .iter()
            .zip(&texts)
            .map(|(&number, text)| RowRef { number, text })
            .collect();
        let count = 151;
        let index = rows / 3;
        for mode in ["stage23_deep", "stage24_page"] {
            let quota = Quota::new(256_000_000);
            let mut durations = Vec::with_capacity(count);
            let alloc_calls;
            let extra_peak;
            if mode == "stage23_deep" {
                let mut relation = AdmittedRelation::try_new(
                    &quota,
                    &[InitialColumn::I64(&numbers), InitialColumn::Text(&borrowed)],
                )
                .unwrap();
                let _historical = if held {
                    Some(relation.try_snapshot().unwrap())
                } else {
                    None
                };
                let before = quota.live();
                quota.fail_on_attempt(0);
                drop(relation.prepare_swap_remove(index, false).unwrap());
                alloc_calls = quota.attempts();
                extra_peak = quota.peak().saturating_sub(before);
                for _ in 0..count {
                    let start = Instant::now();
                    drop(relation.prepare_swap_remove(index, false).unwrap());
                    durations.push(start.elapsed().as_nanos());
                }
            } else {
                let mut arena =
                    PageArena::try_new(&quota, page_size, rows.div_ceil(page_size) + 4, 4, &refs)
                        .unwrap();
                let _historical = if held {
                    Some(arena.pin_current())
                } else {
                    None
                };
                let before = quota.live();
                quota.fail_on_attempt(0);
                drop(arena.prepare_swap_remove(index).unwrap());
                alloc_calls = quota.attempts();
                extra_peak = quota.peak().saturating_sub(before);
                for _ in 0..count {
                    let start = Instant::now();
                    drop(arena.prepare_swap_remove(index).unwrap());
                    durations.push(start.elapsed().as_nanos());
                }
            }
            let (p50, p95, p99) = summary(durations);
            println!(
                "{rows},{bytes},{page_size},{held},{mode},{p50:.4},{p95:.4},{p99:.4},{alloc_calls},{extra_peak}"
            );
        }
    }
}
