use std::collections::BTreeSet;
use std::hint::black_box;
use std::time::Instant;

use kernel_durability::{DurableFieldPatch, DurableModelDelta};
use kernel_model::{DatabaseState, Value};
use kernel_types::{EntityId, SemanticId};

fn legacy_field_projection(
    source: &DatabaseState,
    target: &DatabaseState,
) -> Vec<DurableFieldPatch> {
    let keys = source
        .model
        .fields
        .keys()
        .chain(target.model.fields.keys())
        .copied()
        .collect::<BTreeSet<_>>();
    let mut fields = Vec::new();
    for (field, owner) in keys {
        if source.model.fields.get(&(field, owner)) == target.model.fields.get(&(field, owner)) {
            continue;
        }
        fields.push(DurableFieldPatch {
            field,
            owner,
            value: target.model.fields.get(&(field, owner)).cloned(),
        });
    }
    fields
}

fn median(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn sample(mut run: impl FnMut(), iterations: usize) -> f64 {
    let mut samples = Vec::with_capacity(7);
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..iterations {
            run();
        }
        samples.push(
            start.elapsed().as_secs_f64() * 1e6
                / f64::from(u32::try_from(iterations).expect("sample count fits u32")),
        );
    }
    median(samples)
}

fn main() {
    let field = SemanticId::new(9001);
    println!("fields,iterations,legacy_field_us,ordered_union_full_delta_us,ratio");
    for &n in &[32_usize, 128, 512, 2048, 8192, 32768] {
        let mut source = DatabaseState::default();
        for row in 0..n {
            source.model.fields.insert(
                (field, EntityId::new(row as u128 + 1)),
                Value::I64(i64::try_from(row).expect("row fits i64")),
            );
        }
        let mut target = source.clone();
        target
            .model
            .fields
            .insert((field, EntityId::new((n / 2) as u128 + 1)), Value::I64(-1));
        let expected = legacy_field_projection(&source, &target);
        assert_eq!(
            DurableModelDelta::between(&source, &target).fields,
            expected
        );
        let iterations = (200_000 / n).clamp(8, 2000);
        let baseline = sample(
            || {
                black_box(legacy_field_projection(
                    black_box(&source),
                    black_box(&target),
                ));
            },
            iterations,
        );
        let current = sample(
            || {
                black_box(DurableModelDelta::between(
                    black_box(&source),
                    black_box(&target),
                ));
            },
            iterations,
        );
        println!(
            "{n},{iterations},{baseline:.4},{current:.4},{:.4}",
            baseline / current
        );
    }
}
