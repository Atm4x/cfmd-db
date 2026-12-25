use kernel_persistent::{PersistentOrdMap, PersistentOrdSet};
use std::{collections::BTreeMap, hint::black_box, time::Instant};

type Row = u64;
type Class = u64;
type Rows = PersistentOrdMap<Row, Class>;
type Postings = PersistentOrdMap<Class, PersistentOrdSet<Row>>;

fn seed(rows: usize, distinct: usize) -> (Rows, Postings) {
    let entries = (0..rows as u64)
        .map(|row| (row, row % distinct as u64))
        .collect::<Vec<_>>();
    let mut postings = BTreeMap::<Class, Vec<Row>>::new();
    for &(row, class) in &entries {
        postings.entry(class).or_default().push(row);
    }
    (
        Rows::from_sorted_unique_owned(entries).unwrap(),
        Postings::from_sorted_unique_owned(
            postings
                .into_iter()
                .map(|(class, ids)| (class, PersistentOrdSet::from_sorted_unique(ids).unwrap()))
                .collect(),
        )
        .unwrap(),
    )
}

fn legacy(rows: &mut Rows, postings: &mut Postings, removed: &[Row]) {
    for row in removed {
        let class = rows.remove(row).unwrap();
        let empty = {
            let members = postings.get_mut(&class).unwrap();
            assert!(members.remove(row));
            members.is_empty()
        };
        if empty {
            postings.remove(&class);
        }
    }
}

fn batched(rows: &mut Rows, postings: &mut Postings, removed: &[Row]) {
    let mut by_row = removed
        .iter()
        .map(|row| (*row, *rows.get(row).unwrap()))
        .collect::<Vec<_>>();
    by_row.sort_unstable_by_key(|(row, _)| *row);
    let mut by_class = by_row
        .iter()
        .map(|(row, class)| (*class, *row))
        .collect::<Vec<_>>();
    by_class.sort_unstable();
    let mut groups = Vec::<(Class, Vec<Row>)>::new();
    for (class, row) in by_class {
        if let Some((last_class, ids)) = groups.last_mut() {
            if *last_class == class {
                ids.push(row);
                continue;
            }
        }
        groups.push((class, vec![row]));
    }
    let changes = by_row
        .iter()
        .map(|(row, _)| (*row, None))
        .collect::<Vec<_>>();
    assert!(rows.patch_sorted_unique_owned(&changes));
    assert!(
        postings
            .try_patch_sorted_by(&groups, |_, old, deleted| {
                let mut next = old.unwrap().clone();
                assert!(next.remove_sorted_unique(deleted));
                Ok::<_, ()>((!next.is_empty()).then_some(next))
            })
            .unwrap()
    );
}

fn measure(rows: usize, distinct: usize, count: usize, rounds: usize, flipped: bool) {
    let source = seed(rows, distinct);
    let removed = (0..count)
        .map(|i| ((i * 4093 + 17) % rows) as u64)
        .collect::<Vec<_>>();
    let mut samples = [Vec::<f64>::new(), Vec::<f64>::new()];
    for repeat in 0..(rounds + 2) {
        let order = if (repeat % 2 == 0) ^ flipped {
            [0, 1]
        } else {
            [1, 0]
        };
        for variant in order {
            let mut a = source.0.clone();
            let mut b = source.1.clone();
            let started = Instant::now();
            if variant == 0 {
                legacy(&mut a, &mut b, &removed);
            } else {
                batched(&mut a, &mut b, &removed);
            }
            let elapsed = started.elapsed().as_secs_f64() * 1e6;
            black_box((&a, &b));
            if repeat >= 2 {
                samples[variant].push(elapsed);
            }
            if repeat == 2 {
                let mut control_rows = source.0.clone();
                let mut control_posts = source.1.clone();
                legacy(&mut control_rows, &mut control_posts, &removed);
                assert_eq!(control_rows, a);
                assert_eq!(control_posts, b);
            }
        }
    }
    for row in samples.iter_mut() {
        row.sort_by(f64::total_cmp);
    }
    for (variant, row) in samples.iter().enumerate() {
        let q = |pct: usize| row[(row.len() - 1) * pct / 100];
        println!(
            "rows={rows},classes={distinct},removed={count},method={},p50_us={:.3},p95_us={:.3},p99_us={:.3}",
            if variant == 0 { "legacy" } else { "batch" },
            q(50),
            q(95),
            q(99)
        );
    }
}

fn node_allocation_probe(rows: usize, distinct: usize, count: usize) {
    let source = seed(rows, distinct);
    let removed = (0..count)
        .map(|i| ((i * 4093 + 17) % rows) as u64)
        .collect::<Vec<_>>();
    for variant in [0, 1] {
        let mut a = source.0.clone();
        let mut b = source.1.clone();
        kernel_persistent::reset_persistent_diagnostics();
        if variant == 0 {
            legacy(&mut a, &mut b, &removed);
        } else {
            batched(&mut a, &mut b, &removed);
        }
        let stats = kernel_persistent::take_persistent_diagnostics();
        println!(
            "nodes|rows={rows},classes={distinct},removed={count},method={},map_pages_allocated={},map_page_cows={},map_values_copied={}",
            if variant == 0 { "legacy" } else { "batch" },
            stats.map_pages_allocated,
            stats.map_page_cows,
            stats.map_values_copied
        );
    }
}

fn main() {
    let flipped = std::env::var("CONT890_ORDER").ok().as_deref() == Some("1");
    for (rows, distinct, count) in [
        (8192, 32, 1024),
        (8192, 8192, 1024),
        (8192, 32, 64),
        (32768, 32, 4096),
    ] {
        measure(rows, distinct, count, 15, flipped);
    }
    for (rows, distinct, count) in [(8192, 32, 1024), (8192, 8192, 1024), (32768, 32, 4096)] {
        node_allocation_probe(rows, distinct, count);
    }
}
