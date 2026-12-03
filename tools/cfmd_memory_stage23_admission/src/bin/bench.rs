use cfmd_memory_stage23_admission::{AdmittedRelation, InitialColumn, Quota};
use std::hint::black_box;
use std::time::Instant;

fn percentile(samples: &mut [f64], fraction: f64) -> f64 {
    samples.sort_by(|a, b| a.total_cmp(b));
    samples[((samples.len() - 1) as f64 * fraction).round() as usize]
}

fn scenario(rows: usize, text_len: usize, columns: usize, compact: bool, held: bool) {
    let ints: Vec<i64> = (0..rows).map(|i| i as i64).collect();
    let texts: Vec<String> = (0..rows).map(|i| {
        format!("{i:08}-{}", "λ".repeat(text_len / 2))
    }).collect();
    let text_refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let layout: Vec<InitialColumn<'_>> = (0..columns).map(|i| {
        if i % 2 == 0 { InitialColumn::I64(&ints) } else { InitialColumn::Text(&text_refs) }
    }).collect();
    let mut prep_times = Vec::new();
    let mut commit_times = Vec::new();
    let mut attempts = Vec::new();
    let mut peaks = Vec::new();
    for repeat in 0..41 {
        let quota = Quota::new(128 * 1024 * 1024);
        let mut relation = AdmittedRelation::try_new(&quota, &layout).unwrap();
        let snapshot = if held { Some(relation.try_snapshot().unwrap()) } else { None };
        quota.fail_on_attempt(0);
        let before = quota.live();
        let row = (repeat * 137 + 7) % rows;
        let begin = Instant::now();
        let pending = relation.prepare_swap_remove(row, compact).unwrap();
        let prepared = begin.elapsed();
        let calls = quota.attempts();
        let commit_begin = Instant::now();
        pending.commit();
        let committed = commit_begin.elapsed();
        assert_eq!(quota.attempts(), calls);
        assert_eq!(relation.rows(), rows - 1);
        assert_eq!(relation.i64_at(0, row).unwrap(), if row == rows - 1 { (rows - 2) as i64 } else { (rows - 1) as i64 });
        if let Some(snapshot) = &snapshot {
            assert_eq!(snapshot.rows(), rows);
            assert_eq!(snapshot.i64_at(0, row), Ok(row as i64));
        }
        black_box(&relation);
        prep_times.push(prepared.as_nanos() as f64 / 1000.0);
        commit_times.push(committed.as_nanos() as f64 / 1000.0);
        attempts.push(calls);
        peaks.push(quota.peak().saturating_sub(before));
        drop(snapshot);
        drop(relation);
        assert_eq!(quota.live(), 0);
    }
    let p50 = percentile(&mut prep_times, 0.5);
    let p95 = percentile(&mut prep_times, 0.95);
    let commit_p50 = percentile(&mut commit_times, 0.5);
    println!("{rows},{text_len},{columns},{compact},{held},{p50:.3},{p95:.3},{commit_p50:.3},{},{}",attempts[0],peaks[0]);
}

fn main() {
    println!("rows,text_bytes,columns,compact,held_snapshot,prepare_p50_us,prepare_p95_us,commit_p50_us,quota_alloc_attempts,peak_above_live_bytes");
    for (rows, text_len, columns) in [(512, 32, 2), (512, 256, 4), (2048, 64, 4)] {
        for compact in [false, true] {
            for held in [false, true] {
                scenario(rows, text_len, columns, compact, held);
            }
        }
    }
}
