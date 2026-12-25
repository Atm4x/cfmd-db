use cfmd_allocator::{AllocationSnapshot, HeapProbe, KernelAllocationCensus, MetadataAllocation};
use kernel_identity::DenseEntityIds;
use kernel_model::{FiniteModel, LiveRefSensitivityIndex, Value};
use kernel_types::{EntityId, SemanticId};
use std::time::Instant;
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;

fn measure<T>(f: impl FnOnce() -> T) -> T {
    let a = HeapProbe::snapshot();
    let d = KernelAllocationCensus::snapshot();
    let start = Instant::now();
    let result = f();
    let ns = start.elapsed().as_nanos();
    let b = HeapProbe::snapshot();
    let e = KernelAllocationCensus::snapshot();
    let emit = |name: &str, a: AllocationSnapshot, b: AllocationSnapshot| {
        println!(
            "METRIC,{name},{ns},{},{},{},{},{},{},{},{}",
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
    emit("heap", a, b);
    macro_rules! domains { ($($field:ident),*) => { $(emit(stringify!($field), d.$field,e.$field);)* } }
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
    result
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mode = args[1].as_str();
    let n: usize = args[2].parse().unwrap();
    assert!(n >= 128);
    if mode.starts_with("identity-") {
        let ids = (1..=n)
            .map(|i| EntityId::new(2 * i as u128))
            .collect::<Vec<_>>();
        if mode == "identity-cold" {
            let result = measure(|| DenseEntityIds::compile_ordered(ids.iter()).unwrap());
            assert_eq!(result.len(), n);
            for (i, &id) in ids.iter().enumerate() {
                assert_eq!(result.local(id).unwrap().index(), i);
                assert_eq!(result.external_at(i), Some(id));
            }
        } else {
            let source = DenseEntityIds::compile_ordered(ids.iter()).unwrap();
            let extra = match mode {
                "identity-suffix" => (1..=128)
                    .map(|i| EntityId::new(2 * (n + i) as u128))
                    .collect::<Vec<_>>(),
                "identity-interleaved" => (0..128)
                    .map(|i| EntityId::new(2 * (i * n / 128) as u128 + 1))
                    .collect::<Vec<_>>(),
                "identity-one" => vec![EntityId::new(2 * n as u128 + 1)],
                _ => panic!("invalid mode"),
            };
            let result = measure(|| {
                source
                    .with_retained_sorted_additions1059(extra.iter().copied(), MetadataAllocation)
                    .unwrap()
            });
            assert_eq!(source.len(), n);
            assert_eq!(result.len(), n + extra.len());
            for (i, &id) in ids.iter().chain(extra.iter()).enumerate() {
                assert_eq!(result.local(id).unwrap().index(), i);
                assert_eq!(result.external_at(i), Some(id));
            }
            for (i, &id) in ids.iter().enumerate() {
                assert_eq!(source.local(id).unwrap().index(), i);
            }
            for id in extra {
                assert!(source.local(id).is_none());
            }
        }
    } else {
        let entity_ids = (1..=64).map(EntityId::new).collect::<Vec<_>>();
        let ids = DenseEntityIds::compile_ordered(entity_ids.iter()).unwrap();
        let relation = SemanticId::new(1059);
        let kind = SemanticId::new(1);
        let make_row = |i: usize, payload: i64, shift: usize| -> Vec<Value> {
            if mode == "refs-empty" {
                return vec![Value::I64(payload)];
            }
            let reference = |k: usize| Value::LiveEntityRef {
                entity_type: kind,
                id: entity_ids[k % 64],
            };
            vec![
                Value::I64(payload),
                reference(i + shift),
                Value::Seq(vec![reference(i + shift + 1), reference(i + shift)].into()),
            ]
        };
        let source_rows = (0..n).map(|i| make_row(i, i as i64, 0)).collect::<Vec<_>>();
        let mut model = FiniteModel::default();
        model.relations.insert(relation, source_rows.clone());
        if mode == "refs-cold" {
            let index = measure(|| LiveRefSensitivityIndex::compile(&model, &ids));
            for (i, id) in entity_ids.iter().enumerate() {
                let expected = (0..n)
                    .filter(|p| p % 64 == i || (p + 1) % 64 == i)
                    .collect::<std::collections::BTreeSet<_>>();
                let actual = index.consumers(ids.local(*id).unwrap()).unwrap();
                assert_eq!(actual.relation_rows().get(&relation), Some(&expected));
            }
        } else {
            let source = LiveRefSensitivityIndex::compile(&model, &ids);
            let pinned = source.clone();
            let count = if mode == "refs-one" || mode == "refs-empty" {
                1
            } else {
                128
            };
            let removed = (0..count).map(|i| i * n / count).collect::<Vec<_>>();
            let shift = if mode == "refs-same" { 0 } else { 17 };
            let inserted = removed
                .iter()
                .map(|&i| make_row(i, -(i as i64) - 1, shift))
                .collect::<Vec<_>>();
            let replacements = removed
                .iter()
                .enumerate()
                .filter_map(|(i, &p)| (mode != "refs-mixed" || i % 2 == 0).then_some((p, i)))
                .collect::<Vec<_>>();
            let result = measure(|| {
                source
                    .with_relation_finite_delta1052(
                        relation,
                        &removed,
                        &inserted,
                        &replacements,
                        &ids,
                    )
                    .unwrap()
            });
            let mut target_rows = Vec::new();
            for (p, row) in source_rows.into_iter().enumerate() {
                if let Some(&(_, i)) = replacements.iter().find(|(pos, _)| *pos == p) {
                    target_rows.push(inserted[i].clone());
                } else if removed.binary_search(&p).is_err() {
                    target_rows.push(row);
                }
            }
            for (i, row) in inserted.into_iter().enumerate() {
                if !replacements.iter().any(|(_, j)| *j == i) {
                    target_rows.push(row);
                }
            }
            model.relations.insert(relation, target_rows);
            let oracle = LiveRefSensitivityIndex::compile(&model, &ids);
            assert!(result.observationally_equivalent832(&oracle, &ids));
            assert_eq!(source, pinned);
        }
    }
    println!("ORACLE,PASS");
}
