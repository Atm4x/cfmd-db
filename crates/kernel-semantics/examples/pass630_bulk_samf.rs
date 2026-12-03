use std::hint::black_box;
use std::time::Instant;

use kernel_semantics::support_atom::SemanticSupportFabric;
use kernel_types::{EqClassId, SchemaRevisionId, SemanticEnvId, SemanticRevision};

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        4,
        "usage: pass630_bulk_samf incremental|bulk rows classes"
    );
    let n = args[2].parse::<usize>().expect("rows");
    let class_count = args[3].parse::<usize>().expect("classes");
    assert!(class_count > 0);
    let rows = (0..n)
        .map(|row| {
            (
                u64::try_from(row).unwrap(),
                vec![EqClassId::new(
                    u128::try_from(row % class_count + 1).unwrap(),
                )],
            )
        })
        .collect::<Vec<_>>();
    let revision = SemanticRevision::new(SchemaRevisionId::new(1), SemanticEnvId::new(1));
    let start = Instant::now();
    let fabric = if args[1] == "bulk" {
        SemanticSupportFabric::from_rows_bulk(revision, 1, rows).unwrap()
    } else {
        assert_eq!(args[1], "incremental");
        let mut state = SemanticSupportFabric::new(revision, 1);
        for (row, signature) in rows {
            state.insert(row, &signature).unwrap();
        }
        state
    };
    let elapsed = start.elapsed().as_secs_f64() * 1_000.0;
    println!(
        "mode={} rows={} classes={} build_ms={elapsed:.3} atoms={}",
        args[1],
        n,
        class_count,
        black_box(fabric.atom_count())
    );
}
