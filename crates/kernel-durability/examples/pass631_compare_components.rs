use std::hint::black_box;
use std::time::Instant;

use kernel_durability::DurableModelDelta;
use kernel_model::{DatabaseState, Value};
use kernel_types::{EntityId, SemanticId};

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn time_us(mut run: impl FnMut(), iterations: usize) -> f64 {
    let mut samples = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..iterations {
            run();
        }
        samples.push(
            start.elapsed().as_secs_f64() * 1e6
                / f64::from(u32::try_from(iterations).expect("bounded iterations")),
        );
    }
    median(samples)
}

fn hwm_kib() -> usize {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|data| {
            data.lines()
                .find(|line| line.starts_with("VmHWM:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|word| word.parse::<usize>().ok())
        })
        .unwrap_or(0)
}

#[allow(clippy::too_many_lines)]
fn main() {
    let n = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(10_000);
    let field = SemanticId::new(1);
    let class = SemanticId::new(2);
    let mut state = DatabaseState::default();
    for i in 1..=n {
        let id = EntityId::new(i as u128);
        state.lifecycle.entities.insert(id);
        state.lifecycle.roots.insert(id);
        state.model.fields.insert(
            (field, id),
            Value::I64(i64::try_from(i).expect("bounded fixture")),
        );
    }
    state
        .model
        .carriers
        .insert(class, state.lifecycle.entities.clone());
    let selected = (field, EntityId::new((n / 2) as u128));
    let warm = || black_box(state.model.fields.get(&selected));
    warm();
    let update_snapshot = || {
        let mut target = state.clone();
        target.model.fields.insert(selected, Value::I64(-1));
        black_box(target);
    };
    let candidate = {
        let mut target = state.clone();
        target.model.fields.insert(selected, Value::I64(-1));
        target
    };
    assert_eq!(
        DurableModelDelta::between(&state, &candidate).fields.len(),
        1
    );
    let points = (200_000 / n).clamp(4, 200);
    let read_us = time_us(
        || {
            black_box(state.model.fields.get(black_box(&selected)));
        },
        30_000,
    );
    let cloned_us = time_us(
        || {
            black_box(state.clone());
        },
        10_000,
    );
    let write_us = time_us(update_snapshot, points);
    let delta_us = time_us(
        || {
            black_box(DurableModelDelta::between(
                black_box(&state),
                black_box(&candidate),
            ));
        },
        points,
    );
    let scan_us = time_us(
        || {
            black_box(
                state
                    .model
                    .fields
                    .values()
                    .filter_map(|value| match value {
                        Value::I64(value) => Some(value),
                        _ => None,
                    })
                    .sum::<i64>(),
            );
        },
        (400_000 / n).clamp(4, 80),
    );
    let normalize_us = time_us(
        || {
            black_box(state.clone().normalize_certified().unwrap());
        },
        (200_000 / n).clamp(2, 30),
    );
    let obsolete_mutation_us = time_us(
        || {
            let mut source = state.clone();
            for carrier in source.model.carriers.values_mut() {
                carrier.retain(|id| source.lifecycle.entities.contains(id));
            }
            source
                .model
                .fields
                .retain(|(_, owner), _| source.lifecycle.entities.contains(owner));
            black_box(source);
        },
        (200_000 / n).clamp(2, 30),
    );
    let mutation_only_us = time_us(
        || {
            let mut source = state.clone();
            if source
                .model
                .carriers
                .values()
                .any(|carrier| !carrier.is_subset(&source.lifecycle.entities))
            {
                for carrier in source.model.carriers.values_mut() {
                    carrier.retain(|entity| source.lifecycle.entities.contains(entity));
                }
            }
            if source
                .model
                .fields
                .keys()
                .any(|(_, owner)| !source.lifecycle.entities.contains(owner))
            {
                source
                    .model
                    .fields
                    .retain(|(_, owner), _| source.lifecycle.entities.contains(owner));
            }
            black_box(source);
        },
        (200_000 / n).clamp(2, 30),
    );
    println!("engine,case,rows,median_us,peak_rss_kib,scope");
    for (name, time) in [
        ("indexed_point_read", read_us),
        ("snapshot_clone", cloned_us),
        ("point_update_snapshot_cow", write_us),
        ("model_forward_diff", delta_us),
        ("full_scan_sum", scan_us),
        ("normalize_live_snapshot", normalize_us),
        ("obsolete_unconditional_retain", obsolete_mutation_us),
        ("live_guarded_retain", mutation_only_us),
    ] {
        println!("CFMD,{name},{n},{time:.3},{},component", hwm_kib());
    }
}
