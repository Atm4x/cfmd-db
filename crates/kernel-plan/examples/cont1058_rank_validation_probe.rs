use cfmd_allocator::{HeapProbe, KernelAllocationCensus, MetadataAllocation};
use kernel_model::{DatabaseState, Value};
use kernel_plan::{DirectRelationSetRoot, PinnedDirectRelationRead};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};
use kernel_validation::RelationRuleSource;
use std::time::Instant;
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n: usize = args[2].parse().unwrap();
    assert!(n >= 128);
    let relation = SemanticId::new(105801);
    let eq = SemanticId::new(105802);
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![
                TypeExpr::Scalar(ScalarType::I64),
                TypeExpr::Scalar(ScalarType::I64),
            ],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq, eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let mut state = DatabaseState::default();
    state.model.relations.insert(
        relation,
        (0..n)
            .map(|i| vec![Value::I64((i % 13) as i64), Value::I64(i as i64)])
            .collect::<Vec<_>>(),
    );
    let revision =
        kernel_revision::Revision::build(RevisionId::new(1), &context, &registry, state).unwrap();
    let root = DirectRelationSetRoot::install_from_revision(&revision, &registry).unwrap();
    let reader = PinnedDirectRelationRead::bind(root.as_ref(), revision.id()).unwrap();
    let mut ranks = Vec::with_capacity_in(16, MetadataAllocation);
    ranks.extend((0..16).map(|i| i * (n - 1) / 15));
    if args[1] == "rank-warm" {
        reader
            .visit_rule_ranks1058(relation, &mut [n - 1].into_iter(), &mut |_, _| Ok(()))
            .unwrap();
    }
    let mut observed = 0usize;
    let before = HeapProbe::snapshot();
    let domains = KernelAllocationCensus::snapshot();
    let start = Instant::now();
    let mut verify = |rank: usize, row: &[Value]| {
        assert_eq!(rank, ranks[observed]);
        assert_eq!(
            row,
            &[Value::I64((rank % 13) as i64), Value::I64(rank as i64)]
        );
        observed += 1;
        Ok(())
    };
    match args[1].as_str() {
        "scan" => {
            let mut rank = 0usize;
            let mut next = ranks.iter().copied().peekable();
            reader
                .visit_rule_rows(relation, &mut |row| {
                    if next.peek() == Some(&rank) {
                        verify(rank, row)?;
                        next.next();
                    }
                    rank += 1;
                    Ok(())
                })
                .unwrap();
            assert!(next.next().is_none());
        }
        "rank" | "rank-warm" => reader
            .visit_rule_ranks1058(relation, &mut ranks.iter().copied(), &mut verify)
            .unwrap(),
        _ => panic!("scan or rank"),
    }
    let ns = start.elapsed().as_nanos();
    let after = HeapProbe::snapshot();
    let after_domains = KernelAllocationCensus::snapshot();
    let emit = |domain: &str,
                a: cfmd_allocator::AllocationSnapshot,
                b: cfmd_allocator::AllocationSnapshot| {
        println!(
            "METRIC,{domain},{ns},{},{},{},{},{},{},{},{}",
            b.allocations - a.allocations,
            b.grows - a.grows,
            b.shrinks - a.shrinks,
            b.frees - a.frees,
            b.requested_bytes - a.requested_bytes,
            a.live_bytes,
            b.live_bytes,
            b.peak_live_bytes
        )
    };
    emit("heap", before, after);
    macro_rules! domains { ($($d:ident),*) => { $( emit(stringify!($d),domains.$d,after_domains.$d); )* } }
    domains!(
        persistent,
        native,
        physical,
        metadata,
        history,
        history_scratch,
        journal,
        codec,
        value
    );
    assert_eq!(observed, ranks.len());
    println!("ORACLE,PASS");
}
