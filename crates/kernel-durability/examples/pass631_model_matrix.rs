use kernel_durability::DurableModelDelta;
use kernel_model::{DatabaseState, Value};
use kernel_types::{EntityId, SemanticId};
use std::hint::black_box;
use std::time::Instant;

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn measure(mut f: impl FnMut(), reps: usize) -> f64 {
    let mut timings = Vec::with_capacity(5);
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            f();
        }
        timings.push(
            start.elapsed().as_secs_f64() * 1e6
                / f64::from(u32::try_from(reps).expect("bounded benchmark repetitions")),
        );
    }
    median(timings)
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "8192".into())
        .parse()
        .expect("integer N");
    assert!(n > 0);
    let owner = EntityId::new(1);
    let mut source = DatabaseState::default();
    source.lifecycle.entities.insert(owner);
    source.lifecycle.roots.insert(owner);
    for i in 0..n {
        source.model.fields.insert(
            (SemanticId::new(i as u128 + 1), owner),
            Value::I64(i64::try_from(i).expect("benchmark row fits i64")),
        );
    }
    let key = (SemanticId::new(n as u128 / 2 + 1), owner);
    let mut target = source.clone();
    target.model.fields.insert(key, Value::I64(-1));
    assert_eq!(DurableModelDelta::between(&source, &target).fields.len(), 1);
    assert_eq!(
        DurableModelDelta::between(&source, &target).complement_from_source(&source),
        DurableModelDelta::between(&target, &source)
    );
    run_measurements(n, &source, &target, key);
}

fn run_measurements(
    n: usize,
    source: &DatabaseState,
    target: &DatabaseState,
    key: (SemanticId, EntityId),
) {
    let read_reps = 5000;
    let clone_reps = 5000;
    let write_reps = (400_000 / n).clamp(6, 250);
    let diff_reps = (600_000 / n).clamp(8, 800);
    let norm_reps = (140_000 / n).clamp(4, 80);
    let read_us = measure(
        || {
            black_box(source.model.fields.get(black_box(&key)));
        },
        read_reps,
    );
    let clone_us = measure(
        || {
            black_box(source.clone());
        },
        clone_reps,
    );
    let write_us = measure(
        || {
            let mut candidate = source.clone();
            candidate
                .model
                .fields
                .insert(key, black_box(Value::I64(-1)));
            black_box(candidate);
        },
        write_reps,
    );
    let diff_us = measure(
        || {
            black_box(DurableModelDelta::between(
                black_box(source),
                black_box(target),
            ));
        },
        diff_reps,
    );
    let normalize_us = measure(
        || {
            black_box(target.clone().normalize().expect("valid model"));
        },
        norm_reps,
    );
    let full_us = measure(
        || {
            let mut candidate = source.clone();
            candidate
                .model
                .fields
                .insert(key, black_box(Value::I64(-1)));
            let forward = DurableModelDelta::between(source, &candidate);
            let complement = forward.complement_from_source(source);
            assert_eq!(forward.fields.len(), 1);
            assert_eq!(complement.fields.len(), 1);
            black_box((candidate, forward, complement));
        },
        write_reps,
    );
    print_measurements(
        n,
        &[
            (
                "point_lookup",
                read_us,
                read_reps,
                "BTreeMap indexed lookup",
            ),
            (
                "snapshot_clone",
                clone_us,
                clone_reps,
                "immutable root snapshot clone",
            ),
            (
                "point_write_snapshot",
                write_us,
                write_reps,
                "Arc::make_mut cloned BTreeMap + one field mutation",
            ),
            (
                "forward_delta",
                diff_us,
                diff_reps,
                "exact whole-model diff of one field",
            ),
            (
                "normalize_snapshot",
                normalize_us,
                norm_reps,
                "complete model lifecycle + semantic normalization",
            ),
            (
                "write_and_certificate",
                full_us,
                write_reps,
                "clone + one field write + forward + inverse",
            ),
        ],
    );
}

fn print_measurements(n: usize, values: &[(&str, f64, usize, &str); 6]) {
    println!("engine,operation,rows,median_us,reps,unit,scope");
    for &(name, us, reps, scope) in values {
        println!("CFMD,{name},{n},{us:.4},{reps},microsecond,{scope}");
    }
}
