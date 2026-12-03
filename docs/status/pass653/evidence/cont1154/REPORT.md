# CONT1154 — Original Stale Formation Retry
Canonical V4; Rust 1.100.0 offline locked. Initial inspection approximately 2026-11-29T20:01:19+00:00; recorded edit start 2026-11-29T20:05:31+00:00; package start 2026-11-29T20:20:03.049885+00:00 (1124s from inspection; 872s from recorded edits). PASS653 6/7, ZDM 13/17, I 11/13, H 5/10 unchanged.

## Native cutover
- New explicit `retry_original_stale_relation_intent1154` uses the existing source-native publication lane, not a new revision owner or a new journal format. It binds the original formation tag, semantic revision, exact client mutations and recovered unique PREPARE token. The tag is decoded and checked against the requested formation; it is not by itself authority. The exact descriptor is reissued and compared by the existing native publisher; CONT1153 REPREPARE remains the sole atomic replacement path. Fresh stale request without durable PREPARE is not admitted by the new path. Already committed exact intent uses existing idempotency semantics.
- Scoped original formation proof: same semantic epoch, ordinary unguarded relation-only scalar Bag (no object/owned relationship, explicit coordinates, migration preimages, guards, annotations or remote adoption). History must be contiguous ordinary relation-only Carrier effects; check exact original historical support and admissible delta, current class masses, raw B1 row witness and creation origins no later than formation. All old/new affected Carrier class keys in the intervening history must be disjoint from the requested touched classes, including absent-class ABA with equal endpoints. Missing history and inconsistent tags fail closed. This is not a proof for mixed or guarded transactions.
- Shared retained Carrier validation now offers a borrowed visitor; the historical adapter retains its prior materialized API. Bounded capture max 256 records and existing migration suffix budget. Validate off lock, recheck recovered token and existing root/birth authority under writer lock. Sorted allocator-aware HistoryScratch touched keys; input bytes/work, history bytes/work and raw current class traversal charged through existing admission. No new persistent owner, no new credit lane. Scope is a conservative sufficient condition, not necessary or universal bounded-pause proof.
- V4 tests include independently changed same-relation class, duplicate FIFO, cold reopen and idempotency, wrong intent/transaction/formation rejection, original before_prepare (no durable authority, reject), after_prepare, after_commit and four replacement interruption points. 21 scenarios on three profiles (33 process kills); six reactivated migration-lease cases (Building/Staged, one process kill each) verify wrong retry uses no credit, exact retry uses one ticket and duplicate uses none. Folded Text alias cases (three profiles, one kill each) verify raw A removed when requested a, remaining a retains its original handle. N4096 duplicate workload (one process kill) validates full ordered B1 sequence and cold reopen.

## V4 verification
Workspace check all targets exit 0; kernel-plan test compilation exit 0. New stale crash 21/21, lease 6/6, folded 3/3, N4096 PASS, separate negative frame oracle PASS (absent-class ABA, missing history, tag mismatch). Existing CONT1152/1153 retry filters, ingress I0001/I0009 crash filters, I0019 8 PASS/2 ignored, H runtime 28 PASS, cont508/714/716 PASS. See logs for exact completed parent filters. No full workspace suite run; CONT723 baseline defect from CONT1153 not re-investigated. Earlier check failures were compilation errors corrected before final build. No gates promoted.

N4096: one instrumented Directory workload, stale retry 9.298 ms, frame verification phase 6.001 ms, full test 0.56 s, peak RSS 71,768 KiB. HistoryScratch phase requested 128 bytes, three allocations and three frees; live bytes unchanged 32 -> 32. Other allocation domains recorded in evidence; not a measurement of all process allocations. No new SQLite comparison or universal writer latency claim.

## Remaining
Original stale formation remains open for mixed/guarded/cascade, explicit coordinates, non-scalar payload, schema crossing, before first PREPARE and signed/replicated publication. Test deeper retained histories, multi-relation and cap/exhaustion boundaries, active lease revocation, same-class ABA acceptance only with a stronger independent frame proof. The successful lease scenarios use a newly activated lease, not resurrection of process-local lease state. Historical destructive checkpoint guards unchanged; source-native B1 pin/transfer/release, selective FIFO erasure, streaming atomic group COMMIT, product proof owners, general crossing and relational Set/Group/Aggregate and universal bounded writer pause remain. Continue the exact combined I/H/Q checklist in NEXT_AGENT. No legacy/vendor modifications or compatibility shim.

## Changed source paths
- crates/kernel-durability/src/domain.rs
- crates/kernel-durability/src/domain/transaction.rs
- crates/kernel-durability/src/lib.rs
- crates/kernel-durability/src/store/causal_ledger.rs
- crates/kernel-durability/src/store/transition.rs
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/durable/historical_query1043.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/parallel_ingress_i0001.rs
- crates/kernel-query/src/relation_state.rs
- crates/kernel-query/src/relation_state/historical_gamma_support.rs

## Recorded exits
- build-v2: 0
- build-v3: 0
- build-v4: 0
- check-v2: 0
- check-v3: 101
- check-v4: 0
- v2-crash: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1482 filtered out; finished in 1.23s
- v3-cont1154_original_stale_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1484 filtered out; finished in 1.48s
- v3-cont1154_retained_frame_rejects_absent_class_aba_and_reserved_digest_mismatch: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1484 filtered out; finished in 0.03s
- v3-cont1154_stale_retry_after_reopen_under_migration_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1484 filtered out; finished in 0.28s
- v4-cont1154_folded_alias_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.09s
- v4-cont1154_original_stale_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 1.19s
- v4-cont1154_retained_frame_rejects_absent_class_aba_and_reserved_digest_mismatch: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.03s
- v4-cont1154_stale_retry_after_reopen_under_migration_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.26s
- v4-n4096: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.56s
- v4-reg-cont1152_mixed_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 1.27s
- v4-reg-cont1152_relation_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.97s
- v4-reg-cont1153_atomic_reprepare_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 4.60s
- v4-reg-cont508_: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.03s
- v4-reg-cont714_: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.05s
- v4-reg-cont716_: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.14s
- v4-reg-ingress_i0001_field_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 0.82s
- v4-reg-ingress_i0009_literal_cascade_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1486 filtered out; finished in 1.77s
- v4-reg-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1477 filtered out; finished in 17.70s
- v4-reg-parallel_history_: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1459 filtered out; finished in 17.19s
