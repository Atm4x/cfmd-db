use cfmd_memory_stage23_admission::{AdmittedRelation, InitialColumn, Quota};
use cfmd_memory_stage26_multilevel_arena::{PageArena, RowRef};
use std::time::Instant;

fn metric(mut n: Vec<f64>) -> (f64, f64, f64) {
    n.sort_by(|a, b| a.total_cmp(b));
    let len = n.len();
    (n[len / 2], n[len * 95 / 100], n[len * 99 / 100])
}

fn main() {
    println!(
        "rows,bytes,page,held,mode,steps,p50_us,p95_us,p99_us,quota_attempts,quota_peak_bytes"
    );
    for (rows, bytes, page_size, held, steps) in [
        (2048usize, 32usize, 32usize, false, 512usize),
        (2048, 256, 32, true, 512),
        (2048, 256, 256, true, 512),
        (8192, 64, 32, true, 512),
    ] {
        let numbers: Vec<i64> = (0..rows as i64).collect();
        let text: Vec<String> = (0..rows)
            .map(|i| {
                let prefix = format!("{i:07}|");
                format!("{}{}", prefix, "y".repeat(bytes - prefix.len()))
            })
            .collect();
        let string_slices: Vec<&str> = text.iter().map(String::as_str).collect();
        let refs: Vec<RowRef<'_>> = numbers
            .iter()
            .zip(&text)
            .map(|(&number, text)| RowRef { number, text })
            .collect();
        let mut oracle = numbers.clone();
        let indices: Vec<usize> = (0..steps)
            .map(|s| {
                let index = (s * 913 + 179) % oracle.len();
                oracle.swap_remove(index);
                index
            })
            .collect();
        for mode in ["stage23_deep", "stage24_page"] {
            let quota = Quota::new(512_000_000);
            let mut nanos = Vec::with_capacity(steps);
            quota.fail_on_attempt(0);
            if mode == "stage23_deep" {
                let mut relation = AdmittedRelation::try_new(
                    &quota,
                    &[
                        InitialColumn::I64(&numbers),
                        InitialColumn::Text(&string_slices),
                    ],
                )
                .unwrap();
                let historical = if held {
                    Some(relation.try_snapshot().unwrap())
                } else {
                    None
                };
                quota.fail_on_attempt(0);
                for &index in &indices {
                    let start = Instant::now();
                    relation.prepare_swap_remove(index, false).unwrap().commit();
                    nanos.push(start.elapsed().as_nanos() as f64 / 1000.0);
                }
                assert_eq!(relation.rows(), rows - steps);
                for (i, &expected) in oracle.iter().enumerate() {
                    assert_eq!(relation.i64_at(0, i).unwrap(), expected);
                    assert_eq!(relation.text_at(1, i).unwrap(), text[expected as usize]);
                }
                if let Some(old) = historical {
                    assert_eq!(old.i64_at(0, 0).unwrap(), 0);
                }
            } else {
                let mut arena = PageArena::try_new(
                    &quota,
                    page_size,
                    rows.div_ceil(page_size) * 2 + 32,
                    8,
                    &refs,
                )
                .unwrap();
                let historical = if held {
                    Some(arena.pin_current())
                } else {
                    None
                };
                quota.fail_on_attempt(0);
                for &index in &indices {
                    let start = Instant::now();
                    arena.prepare_swap_remove(index).unwrap().commit();
                    nanos.push(start.elapsed().as_nanos() as f64 / 1000.0);
                }
                assert_eq!(arena.rows(), rows - steps);
                for (i, &expected) in oracle.iter().enumerate() {
                    assert_eq!(arena.at(arena.current(), i).unwrap().number, expected);
                    assert_eq!(
                        arena.at(arena.current(), i).unwrap().text,
                        text[expected as usize]
                    );
                }
                if let Some(old) = historical {
                    assert_eq!(arena.at(old, 0).unwrap().number, 0);
                    arena.unpin(old).unwrap();
                }
            }
            let count = quota.attempts();
            let peak = quota.peak();
            let (p50, p95, p99) = metric(nanos);
            println!(
                "{rows},{bytes},{page_size},{held},{mode},{steps},{p50:.4},{p95:.4},{p99:.4},{count},{peak}"
            );
        }
    }
}
