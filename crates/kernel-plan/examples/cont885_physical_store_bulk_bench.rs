use std::hint::black_box;
use std::time::Instant;

use kernel_model::Value;
use kernel_plan::{LayoutBinding, LayoutFamily, LayoutId, NativeColumn, NativeRelation, PhysicalStore};
use kernel_query::{RelExpr, RelationDelta};
use kernel_schema::{RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment, TypeExpr};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};

fn main() {
    let rows = std::env::var("CONT885_ROWS").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(8192);
    let deletes = std::env::var("CONT885_DELETES").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(1024);
    let rounds = std::env::var("CONT885_ROUNDS").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(5);
    assert!(deletes <= rows && rows > 0 && rounds > 0);
    let relation = SemanticId::new(88501);
    let equivalence = SemanticId::new(88502);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(885));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(885));
    schema.define_relation(RelationDef {
        id: relation,
        columns: vec![TypeExpr::Scalar(ScalarType::I64)],
        semantics: RelationSemantics::Bag { column_equivalences: vec![equivalence] },
    }).unwrap();
    let context = SemanticContext { schema, environment };
    let binding = LayoutBinding { id: LayoutId(885), family: LayoutFamily::Columnar };
    let native = NativeRelation::typed_columnar(vec![NativeColumn::I64((0..rows).map(|i| i as i64).collect::<Vec<_>>().into())]).unwrap();
    let result_type = RelExpr::Scan(relation).typecheck(&context, &registry).unwrap();
    let removed = (0..deletes).map(|i| vec![Value::I64(((i * 577 + 17) % rows) as i64)]).collect::<Vec<_>>();
    let delta = RelationDelta { inserted: Vec::new(), removed, result_type };
    let mut timings = Vec::with_capacity(rounds);
    for run in 0..rounds {
        let mut store = PhysicalStore::default();
        store.install(relation, binding, native.clone()).unwrap();
        let pinned = store.clone();
        let start = Instant::now();
        store.apply_relation_delta(relation, binding, black_box(&delta), &context, &registry).unwrap();
        let elapsed = start.elapsed().as_secs_f64() * 1e6;
        timings.push(elapsed);
        let current = store.logical_rows_with_handles(relation, binding).unwrap();
        assert_eq!(current.len(), rows - deletes);
        let historical = pinned.logical_rows_with_handles(relation, binding).unwrap();
        assert_eq!(historical.len(), rows);
        if run == 0 {
            let expected = (0..rows).filter(|idx| !((0..deletes).any(|i| (i * 577 + 17) % rows == *idx))).map(|idx| vec![Value::I64(idx as i64)]).collect::<Vec<_>>();
            assert_eq!(current.iter().map(|(_,row)|row.clone()).collect::<Vec<_>>(), expected);
        }
        black_box((current, historical, store, pinned));
    }
    timings.sort_by(f64::total_cmp);
    let p50 = timings[timings.len()/2];
    let p95 = timings[(timings.len()*95/100).min(timings.len()-1)];
    println!("CONT885_PHYSICAL_STORE|rows={rows}|deletes={deletes}|rounds={rounds}|p50_us={p50:.3}|p95_sample_us={p95:.3}|times_us={timings:?}");
}
