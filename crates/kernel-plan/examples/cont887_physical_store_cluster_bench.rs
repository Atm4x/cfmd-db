use std::hint::black_box;
use std::time::Instant;

use kernel_model::Value;
use kernel_plan::{LayoutBinding, LayoutFamily, LayoutId, NativeColumn, NativeRelation, PhysicalStore};
use kernel_query::{RelExpr, RelationDelta};
use kernel_schema::{RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment, TypeExpr};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};

fn main() {
    let rows = std::env::var("CONT886_ROWS").ok().and_then(|v| v.parse().ok()).unwrap_or(8192_usize);
    let deletes = std::env::var("CONT886_DELETES").ok().and_then(|v| v.parse().ok()).unwrap_or(1024_usize);
    let rounds = std::env::var("CONT886_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(7_usize);
    let pattern = std::env::var("CONT886_PATTERN").unwrap_or_else(|_| "suffix".into());
    let mixed = std::env::var("CONT886_MIXED").ok().as_deref() == Some("1");
    let text_chars:usize = std::env::var("CONT887_TEXT_CHARS").ok().and_then(|s|s.parse().ok()).unwrap_or(32);
    assert!(rows >= deletes && deletes > 0 && rounds > 0);
    let relation = SemanticId::new(88601);
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(886));
    let types_and_modules = if mixed {
        vec![
            (ScalarType::I64, EquivalenceModule::I64Exact),
            (ScalarType::Bool, EquivalenceModule::BoolExact),
            (ScalarType::Text, EquivalenceModule::TextExact),
            (ScalarType::F64, EquivalenceModule::F64Bitwise),
        ]
    } else {
        vec![(ScalarType::I64, EquivalenceModule::I64Exact)]
    };
    let mut equivalences = Vec::new();
    let mut types = Vec::new();
    for (idx,(ty,module)) in types_and_modules.into_iter().enumerate() {
        let eq = SemanticId::new(88610 + idx as u128);
        environment.pin_module(eq, registry.install_equivalence(module));
        equivalences.push(eq);
        types.push(TypeExpr::Scalar(ty));
    }
    let mut schema = Schema::new(SchemaRevisionId::new(886));
    schema.define_relation(RelationDef { id: relation, columns: types, semantics: RelationSemantics::Bag {column_equivalences: equivalences} }).unwrap();
    let context = SemanticContext { schema, environment };
    let binding = LayoutBinding { id: LayoutId(886), family: LayoutFamily::Columnar };
    let native = if mixed {
        NativeRelation::typed_columnar(vec![
            NativeColumn::I64((0..rows).map(|i| i as i64).collect::<Vec<_>>().into()),
            NativeColumn::Bool((0..rows).map(|i| i % 3 == 0).collect::<Vec<_>>().into()),
            NativeColumn::Text((0..rows).map(|i| format!("entry-{i:08}-{}", "λ".repeat(text_chars))).collect::<Vec<_>>().into()),
            NativeColumn::F64Bits((0..rows).map(|i| (i as f64 / 5.0).to_bits()).collect::<Vec<_>>().into()),
        ]).unwrap()
    } else {
        NativeRelation::typed_columnar(vec![NativeColumn::I64((0..rows).map(|i| i as i64).collect::<Vec<_>>().into())]).unwrap()
    };
    let removed_positions = if pattern == "suffix" {
        (rows-deletes..rows).rev().collect::<Vec<_>>()
    } else if pattern == "middle" {
        (rows/2..rows/2+deletes).rev().collect::<Vec<_>>()
    } else if pattern == "random" {
        let mut available = (0..rows).collect::<Vec<_>>();
        let mut positions = Vec::with_capacity(deletes);
        for i in 0..deletes {let at = (i * 577 + 17) % available.len(); positions.push(available.swap_remove(at));}
        positions
    } else {panic!("unknown pattern");};
    let make_row = |i:usize| -> Vec<Value> {
        if mixed {vec![Value::I64(i as i64), Value::Bool(i % 3 == 0), Value::Text(format!("entry-{i:08}-{}", "λ".repeat(text_chars))), Value::F64Bits((i as f64 / 5.0).to_bits())]}
        else {vec![Value::I64(i as i64)]}
    };
    let delta = RelationDelta { inserted: Vec::new(), removed: removed_positions.iter().map(|&i| make_row(i)).collect(), result_type: RelExpr::Scan(relation).typecheck(&context, &registry).unwrap() };
    let mut times = Vec::with_capacity(rounds);
    for run in 0..rounds {
        let mut store = PhysicalStore::default();
        store.install(relation,binding,native.clone()).unwrap();
        let historical = store.clone();
        let start = Instant::now();
        store.apply_relation_delta(relation,binding,black_box(&delta),&context,&registry).unwrap();
        times.push(start.elapsed().as_secs_f64()*1e6);
        let current = store.logical_rows_with_handles(relation,binding).unwrap();
        assert_eq!(current.len(), rows-deletes);
        assert_eq!(historical.logical_rows_with_handles(relation,binding).unwrap().len(), rows);
        if run == 0 {
            let removed = removed_positions.iter().copied().collect::<std::collections::BTreeSet<_>>();
            let expected = (0..rows).filter(|i| !removed.contains(i)).map(make_row).collect::<Vec<_>>();
            assert_eq!(current.iter().map(|(_,row)| row.clone()).collect::<Vec<_>>(),expected);
            assert!(current.iter().all(|(id,_)| id.generation==0));
        }
        black_box((current,store,historical));
    }
    times.sort_by(f64::total_cmp);
    println!("CONT886|rows={rows}|deletes={deletes}|pattern={pattern}|mixed={mixed}|rounds={rounds}|p50_us={:.3}|p95_us={:.3}|times_us={times:?}",times[times.len()/2],times[(times.len()*95/100).min(times.len()-1)]);
}
