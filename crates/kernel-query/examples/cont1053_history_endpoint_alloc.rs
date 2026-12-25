use cfmd_allocator::{HeapProbe, HistoryScratchAllocation};
use kernel_model::{Carrier, CarrierOwner, Value};
use kernel_query::{
    RelExpr, RelationBaseWitness, SourceCarrierEndpoint1053, SourceCarrierLineage714,
    SourceCarrierOrder715, SourceGammaSupportImage662, SourceOccurrenceValueWitness713,
};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{
    CarrierCommitEffect, CarrierMutation, EquivalenceModule, SemanticRegistry,
    SourceOccurrenceHandle,
};
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId, StableRowHandle};
use std::sync::Arc;
use std::time::Instant;
#[global_allocator]
static ALLOCATOR: HeapProbe = HeapProbe;

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let mode = &args[1];
    let n = args[2].parse::<usize>().unwrap();
    let steps = args[3].parse::<usize>().unwrap();
    assert!(n >= steps * 2 && steps > 0);
    let relation = SemanticId::new(1053001);
    let eq = SemanticId::new(1053002);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1053));
    environment.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(1053));
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let handle = |slot| StableRowHandle {
        slot,
        generation: 0,
    };
    let row = |slot: usize, changed: bool| {
        vec![Value::Text(
            format!("{}-{slot:08}", if changed { "alpha" } else { "Alpha" }).into(),
        )]
    };
    let mut effects = Vec::with_capacity(steps);
    for s in 0..steps {
        let r0 = RevisionId::new(s as u64 + 1);
        let r1 = RevisionId::new(s as u64 + 2);
        let c = |slot, value, rev| {
            Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(value),
                rev,
                handle(slot),
                Arc::from([]),
            ))
        };
        let owner = CarrierOwner::Relation(relation);
        effects.push(CarrierCommitEffect::new(
            r0,
            r1,
            vec![
                CarrierMutation::Delete {
                    source: SourceOccurrenceHandle::new(r0, owner, handle(s)),
                    old: c(s, row(s, false), RevisionId::new(1)),
                },
                CarrierMutation::Update {
                    source: SourceOccurrenceHandle::new(r0, owner, handle(steps + s)),
                    old: c(steps + s, row(steps + s, false), RevisionId::new(1)),
                    new: c(steps + s, row(steps + s, true), r1),
                },
                CarrierMutation::Create {
                    new: c(n + s, row(n + s, false), r1),
                },
            ],
        ));
    }
    effects.reverse();
    let head_rev = RevisionId::new(steps as u64 + 1);
    let handles = (steps..n + steps).map(handle).collect::<Vec<_>>();
    let head_rows = (steps..n + steps)
        .map(|s| row(s, s < 2 * steps))
        .collect::<Vec<_>>();
    let base = RelationBaseWitness::build_with_occurrence_handles(
        head_rev,
        relation,
        &head_rows,
        &handles,
        RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap(),
        &context,
        &registry,
    )
    .unwrap();
    let support = SourceGammaSupportImage662::issue(&base.support_witness()).unwrap();
    let head = SourceOccurrenceValueWitness713::bind_source(
        &support,
        &handles,
        &context,
        &registry,
        |h| Some(head_rows[h.slot - steps].clone()),
    )
    .unwrap();
    drop((head_rows, handles, support, base));
    let before = HeapProbe::snapshot();
    let scratch_before = HistoryScratchAllocation::snapshot();
    let t = Instant::now();
    let check = |rows: &mut dyn Iterator<Item = (StableRowHandle, &Vec<Value>)>| {
        let mut count = 0;
        for (h, v) in rows {
            assert_eq!(h, handle(count));
            assert_eq!(*v, row(count, false));
            count += 1;
        }
        assert_eq!(count, n);
    };
    let (elapsed, owned) = match mode.as_str() {
        "old" => {
            let lineage = SourceCarrierLineage714::reverse_from_committed_chain(
                &head,
                RevisionId::new(1),
                &effects,
            )
            .unwrap();
            let order = SourceCarrierOrder715::certify(&head, lineage).unwrap();
            let elapsed = t.elapsed();
            let owned = HeapProbe::snapshot();
            check(
                &mut order.lineage().states()[&RevisionId::new(1)]
                    .iter()
                    .map(|(h, r)| (*h, r)),
            );
            drop(order);
            (elapsed, owned)
        }
        "new" => {
            let endpoint = SourceCarrierEndpoint1053::reverse_from_committed_chain(
                &head,
                RevisionId::new(1),
                &effects,
            )
            .unwrap();
            let elapsed = t.elapsed();
            let owned = HeapProbe::snapshot();
            assert_eq!(endpoint.len(), n);
            check(&mut endpoint.rows());
            drop(endpoint);
            (elapsed, owned)
        }
        _ => panic!("old/new expected"),
    };
    let after = HeapProbe::snapshot();
    let scratch = HistoryScratchAllocation::snapshot();
    assert_eq!(after.live_bytes, before.live_bytes);
    assert_eq!(scratch.live_bytes, scratch_before.live_bytes);
    println!(
        "mode={mode} n={n} steps={steps} elapsed_ns={} allocations={} grows={} requested_bytes={} live_result_bytes={} process_peak_bytes={} scratch_allocations={} scratch_grows={} scratch_requested_bytes={} scratch_peak_bytes={} after_drop_delta={} oracle=PASS",
        elapsed.as_nanos(),
        owned.allocations - before.allocations,
        owned.grows - before.grows,
        owned.requested_bytes - before.requested_bytes,
        owned.live_bytes - before.live_bytes,
        owned.peak_live_bytes,
        scratch.allocations - scratch_before.allocations,
        scratch.grows - scratch_before.grows,
        scratch.requested_bytes - scratch_before.requested_bytes,
        scratch.peak_live_bytes,
        after.live_bytes - before.live_bytes
    );
}
