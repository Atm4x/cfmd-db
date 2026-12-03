use kernel_model::Value;
use kernel_query::{RelExpr, RelationBaseWitness, RelationDelta, Row};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};
use std::time::Instant;

fn rss_kib() -> usize {
    std::fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find_map(|line| {
            line.strip_prefix("VmRSS:")
                .and_then(|n| n.split_whitespace().next())
                .and_then(|n| n.parse().ok())
        })
        .unwrap_or(0)
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    assert!(
        args.len() == 5,
        "usage: cont242_b1_owner_census N H CLASSES PIN_0_OR_1"
    );
    let n = args[1].parse::<usize>().unwrap();
    let h = args[2].parse::<usize>().unwrap();
    let classes = args[3].parse::<usize>().unwrap();
    let pin_history = args[4].parse::<u8>().unwrap() != 0;
    assert!(n > 0 && h > 0 && h <= n && classes > 0);

    let eq = SemanticId::new(9460);
    let relation = SemanticId::new(9461);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut env = SemanticEnvironment::new(SemanticEnvId::new(9460));
    env.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(9460));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment: env,
    };
    let ty = RelExpr::Scan(relation)
        .typecheck(&context, &registry)
        .unwrap();
    let started = Instant::now();
    let mut current = RelationBaseWitness::build(
        RevisionId::new(0),
        relation,
        &[],
        ty.clone(),
        &context,
        &registry,
    )
    .unwrap();
    let mut retained = Vec::with_capacity(h);
    let mut total_new_nodes = 0usize;
    let mut peak_new_nodes = 0usize;
    let initial_rss = rss_kib();
    for batch in 0..h {
        let begin = batch * n / h;
        let end = (batch + 1) * n / h;
        let inserted = (begin..end)
            .map(|i| vec![Value::I64((i % classes) as i64)])
            .collect::<Vec<Row>>();
        let advance = current
            .advance_with_source_positions_owned(
                RevisionId::new((batch + 1) as u64),
                RelationDelta {
                    removed: vec![],
                    inserted,
                    result_type: ty.clone(),
                },
                &registry,
            )
            .unwrap();
        let successor = advance.into_successor();
        let fresh_nodes = successor.structural_nodes_new_since(&current);
        total_new_nodes += fresh_nodes;
        peak_new_nodes = peak_new_nodes.max(fresh_nodes);
        if pin_history {
            retained.push(current);
        }
        current = successor;
    }
    let stats = current.storage_stats();
    let rss_before_trim = rss_kib();
    println!(
        "n={n} h={h} classes={classes} pin_history={pin_history} rss_base_kib={initial_rss} rss_live_kib={} elapsed_ms={:.3} occurrence_map_nodes={} ordered_map_nodes={} bucket_vector_nodes={} final_nodes={} cumulative_new_nodes={} max_batch_new_nodes={} pinned_witnesses={} canonical_key_inline_bytes={} canonical_atom_inline_bytes={} row_inline_bytes={}",
        rss_before_trim,
        started.elapsed().as_secs_f64() * 1000.0,
        stats.occurrence_map_nodes,
        stats.ordered_map_nodes,
        stats.bucket_vector_nodes,
        stats.total_nodes(),
        total_new_nodes,
        peak_new_nodes,
        retained.len(),
        std::mem::size_of::<kernel_query::CanonicalRowKey>(),
        std::mem::size_of::<kernel_semantics::CanonicalEqKey>(),
        std::mem::size_of::<Row>(),
    );
    std::hint::black_box((&current, &retained));
    drop(retained);
    drop(current);
    println!("phase=dropped rss_kib={}", rss_kib());
}
