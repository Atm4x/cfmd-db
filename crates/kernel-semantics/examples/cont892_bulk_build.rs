use kernel_semantics::support_atom::SemanticSupportFabric;
use kernel_types::{EqClassId, SchemaRevisionId, SemanticEnvId, SemanticRevision};
use std::hint::black_box;
use std::time::Instant;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: usize = args[1].parse().unwrap();
    let unique: usize = args[2].parse().unwrap();
    let arity: usize = args[3].parse().unwrap();
    let repeat: usize = args.get(4).map_or(9, |s| s.parse().unwrap());
    let rows = (0..n)
        .map(|i| (i as u64).wrapping_mul(7).wrapping_add(3))
        .collect::<Vec<_>>();
    let classes: Vec<_> = (0..n)
        .flat_map(|i| {
            (0..arity).map(move |j| EqClassId::new(1 + ((i % unique) * arity + j) as u128))
        })
        .collect();
    let revision = SemanticRevision::new(SchemaRevisionId::new(21), SemanticEnvId::new(21));
    let mut times = Vec::with_capacity(repeat);
    for r in 0..repeat + 2 {
        let input_rows = black_box(rows.clone());
        let input_classes = black_box(classes.clone());
        let begin = Instant::now();
        let fabric =
            SemanticSupportFabric::from_rows_bulk_flat(revision, arity, input_rows, input_classes)
                .unwrap();
        let us = begin.elapsed().as_secs_f64() * 1e6;
        assert_eq!(fabric.row_count(), n);
        assert_eq!(fabric.atom_count(), unique.min(n));
        black_box(fabric);
        if r >= 2 {
            times.push(us);
        }
    }
    times.sort_unstable_by(f64::total_cmp);
    println!(
        "n={n},unique={unique},arity={arity},p50_us={:.3},p95_us={:.3},samples={:?}",
        times[times.len() / 2],
        times[times.len() - 1],
        times
    );
}
