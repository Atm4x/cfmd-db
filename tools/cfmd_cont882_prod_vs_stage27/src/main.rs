use cfmd_memory_stage23_admission::Quota;
use cfmd_memory_stage27_bounded_staging::{PageArena, RowRef};
use kernel_persistent::PersistentVecWithPage;
use std::{env, hint::black_box, time::Instant};

fn quantiles(mut values: Vec<f64>) -> (f64, f64, f64) {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    (values[n / 2], values[n * 95 / 100], values[n * 99 / 100])
}

fn rss_kib() -> usize {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:")?.split_whitespace().next()?.parse::<usize>().ok())
        .unwrap_or(0)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 5, "backend rows bytes steps");
    let backend = args[1].as_str();
    let rows = args[2].parse::<usize>().unwrap();
    let bytes = args[3].parse::<usize>().unwrap();
    let steps = args[4].parse::<usize>().unwrap();
    assert!(rows > steps + 1 && bytes >= 16);
    let original_numbers: Vec<i64> = (0..rows).map(|i| (i as i64).wrapping_mul(31).wrapping_sub(71)).collect();
    let original_texts: Vec<String> = (0..rows).map(|i| {
        let prefix = format!("λ{i:09}|");
        format!("{prefix}{}", "q".repeat(bytes.saturating_sub(prefix.len())))
    }).collect();
    let mut expected_numbers = original_numbers.clone();
    let mut expected_texts = original_texts.clone();
    let mut samples = Vec::with_capacity(steps);
    let base_rss = rss_kib();
    let (construction_us, pinned_rss, retained_estimate, final_rows) = match backend {
        "production" => {
            let started = Instant::now();
            let mut number: PersistentVecWithPage<i64, 32> = original_numbers.clone().into();
            let mut text: PersistentVecWithPage<String, 32> = original_texts.clone().into();
            let old_number = number.clone();
            let old_text = text.clone();
            let built = started.elapsed().as_secs_f64() * 1e6;
            let rss = rss_kib();
            let retained = number.estimated_heap_bytes() + text.estimated_heap_bytes()
                + text.iter().map(String::capacity).sum::<usize>();
            for step in 0..steps {
                let at = (step * 241 + 7) % expected_numbers.len();
                let start = Instant::now();
                let removed_num = black_box(number.swap_remove(at));
                let removed_text = black_box(text.swap_remove(at));
                samples.push(start.elapsed().as_secs_f64() * 1e6);
                assert_eq!(removed_num, expected_numbers.swap_remove(at));
                assert_eq!(removed_text, expected_texts.swap_remove(at));
                let index = (step * 13 + 5) % number.len();
                assert_eq!(number[index], expected_numbers[index]);
                assert_eq!(text[index], expected_texts[index]);
                assert_eq!(old_number[rows / 2], original_numbers[rows / 2]);
                assert_eq!(old_text[rows / 2], original_texts[rows / 2]);
            }
            (built, rss, retained, number.len())
        }
        "stage27" => {
            let input: Vec<_> = original_numbers.iter().zip(&original_texts)
                .map(|(&number, text)| RowRef { number, text }).collect();
            let quota = Quota::new(1_000_000_000);
            let started = Instant::now();
            let mut arena = PageArena::try_new(&quota, 32, rows.div_ceil(32) * 2 + 64, 8, &input).unwrap();
            let pinned = arena.pin_current();
            let built = started.elapsed().as_secs_f64() * 1e6;
            let rss = rss_kib();
            let retained = quota.live();
            for step in 0..steps {
                let at = (step * 241 + 7) % expected_numbers.len();
                let start = Instant::now();
                black_box(arena.prepare_swap_remove(at).unwrap().commit());
                samples.push(start.elapsed().as_secs_f64() * 1e6);
                expected_numbers.swap_remove(at);
                expected_texts.swap_remove(at);
                let index = (step * 13 + 5) % arena.rows();
                let item = arena.at(arena.current(), index).unwrap();
                assert_eq!((item.number, item.text), (expected_numbers[index], expected_texts[index].as_str()));
                let old = arena.at(pinned, rows / 2).unwrap();
                assert_eq!((old.number, old.text), (original_numbers[rows / 2], original_texts[rows / 2].as_str()));
            }
            arena.unpin(pinned).unwrap();
            (built, rss, retained, arena.rows())
        }
        _ => panic!("invalid backend"),
    };
    assert_eq!(final_rows, rows - steps);
    let (p50, p95, p99) = quantiles(samples);
    println!("{backend},{rows},{bytes},{steps},{construction_us:.3},{base_rss},{pinned_rss},{retained_estimate},{p50:.3},{p95:.3},{p99:.3}");
}
