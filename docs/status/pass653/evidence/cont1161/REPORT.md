# CONT1161 — Native cohort charge, historical B1 replay and managed Uniform query pin retirement

Canonical V6; input CONT1160 V4. Rust 1.100.0 offline locked jobs 2. Investigation start approximately 2026-11-29T22:40:54+00:00, edits start 2026-11-29T22:43:00+00:00, pre-packaging UTC 2026-11-29T23:01:22.379408+00:00; elapsed from edit start 0:18:22.379408, approximate overall 0:20:28.379408. PASS653 6/7; zero downtime 13/17; I local 11/13, strict 2/10; H 5/10, H06 5/6 scoped, H09 7/8, H10 11/14. No broad gate promotion.

## I: source-native Forest cohort ingress (I nonlinear/composite, I-credit, I-historical)

CONT1161 shared-owner cohort charge and HEAD rolling admission (4/5 PFC3 roots, 12 cases, two consecutive source-issued commits, no extra retry charge, malformed/stale rejected without revoking lease); original Physical/B1 cold reconstruction of this epoch after migration, no model-only native fallback. Remaining arbitrary stale formation, later observation epochs, prefixes, multi-graph/mixed grammar fixtures, actual large-credit/work and guarded/mixed/cascade/group.

`NativeCohortMeter1161` charges reconstructed canonical factor route once per forest+owner+graph, sorted-key oracle per graph, per grouping exact sum accumulator budget, B1 roster per forest+relation, per-root receipt/projection costs. The canonical rebuilt capsule, not a caller owner pointer, determines the charge. Self-join scan multiplicity accounted for. Uses saturating arithmetic and unchanged admission caps. Constants are conservative policy estimates (not measured allocation equality, CPU bound, or proof of bounded writer pause); scratch BTreeSet keys and temporary Vec allocations are not separately metered allocator domains. Current admission accepts all-native cohorts at formation HEAD only; mixed native/noncohort transaction forms and unsupported native lanes fail closed, not a fallback path. Early rejection preserves existing lease on malformed group/stale request. 12 matrix cases (3 profiles, 2 lease phases, 4 vs 5 roots); 24 fresh commits with same-token retry and stale rejection; fixture is small N=4 per source. Charge values shown below are actual debited admission credits, not RSS or measured allocator bytes. No increased credit limits. N4096 older/current regression is not large rolling lease admission.

`reconstruct_native_cohort_group1161` is shared between live cold replay and independently reconstructed historical Physical source. Live source retains root-issued admission. `rebuild_historical_native_cohorts1161` groups exact committed source revisions, reconstructs original B1 through archived physical replay and verifies ordered receipt manifest, original stable handles/frontier, schema binding, factor-only Forest and all routes. `RuntimeRetainedEpochIndex::rebuild_from_boundary` requires exact native route key coverage, does not give native receipts to model-only reconstruction; ordinary receipts use existing path. Both CPH1 certification and retained epoch restoration use this path. Transient logical anchors for exact B1 verification are retained in scratch, not a new persistent serving owner; full history replay and anchor storage costs are not bounded. No guard weakening for stale live observation or arbitrary prefix. V1 missing-root case incorrectly revoked lease; early native rejection fixes that. V2 progressed through migration but cold CPH1 failed due model-only rebuild; V3 native archive replay fixes it. V4/V5 revalidate integrated H and I. V6 additionally refuses native capsules below the independently rebuilt exact lineage floor (no opaque history crossing); final targeted tests rerun, broader regressions and workspace all-target check were V5. No full arbitrary history, signed epoch, large lease, heterogeneous grammar, deep prefix or process-loss stale proof.

## H: H06f selective managed pin retirement

CONT1161 H06f managed dead-pin retirement: durable Query-owned reference class, independently replayed HEAD and original/current checkpoint seam; exact Physical/causal equality, conservative all-origin handle roster, no manual mutation of managed references, atomic release of dead references only. 3/3 lifecycle 5→4→0 pins, 21/21 SIGKILL retirement publication (3 profiles × 7 points), exact old/new reference identity, retry, then full release; older snapshots exact, cold/compaction. No live-pin replacement or physical archive/WAL erasure claim; no general older-origin acquisition, payload/tree or bounded pause.

`HistoricalCarrierPinH0018` now carries a durable `query_managed1161` flag, metadata pin appendix version 2; intentionally no old-format compatibility shim. Ordinary/manual issuance remains false. Query-roster acquisition sets true atomically. Ordinary native and full-head manual release/copy/transfer refuse managed references. `retire_dead_uniform_query_pins1161` is an explicit maintenance operation, not a per-commit automatic sweep. The store selects all managed consumers, independently replays the original retained material with exact published causal ledger and active seam, and compares independently reconstructed head schema, nonrelation state, Physical and causal image to live checkpoint. The replayed root itself computes the live roster via existing mixed-radix marginals. A pin remains if its consumer/role/relation/stable handle appears at *any* live source revision; conservative across revisions, no false early retirement from source alias. If no dead pins, no new generation. When dead pins exist, only their reference edits are atomically committed through the existing native checkpoint publisher. Old snapshots retain their immutable owners. No new persistent payload owner. Manual H06e reference paths retain their prior behavior. No automatic deletion of archive/WAL, no replacement of live historical coordinates, no weakening of destructive historical Γ or live-pin guard. UniformProduct only; unsupported consumers reject. Replay currently under store guard, so H10 pause/work bound remains open. Explicit native checkpoint maintenance required; future work can schedule/optimize without changing proof. The full H06f criterion stays partial.

## Validation and measurements

No full workspace test suite or SQLite comparison. The kernel-durability unit suite is separately recorded if completed. Workspace all-target check PASS. Targeted regressions and completed exits recorded below. N4096 regression timing is host-specific and not controlled comparative benchmark. No vendor/legacy edits. No dense native verification fallback.

## Completed exits
- build: exit 0
- build2: exit 0
- build3: exit 0
- build4: exit 0
- build5: exit 0
- build6: exit 0
- check: exit 0
- durability-lib: exit 143 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.69s
- hcheck: exit 0
- lease: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1518 filtered out; finished in 0.07s — assertion `left == right` failed
- lease2: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1518 filtered out; finished in 0.09s — called `Result::unwrap()` on an `Err` value: Protocol { offset: 0, reason: "historical CPH1 cannot rebuild the cold causal index" }
- lease3: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1518 filtered out; finished in 1.36s
- test4: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1518 filtered out; finished in 1.09s
- v5-cont1156_native_carrier_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 1.63s
- v5-cont1156_native_pin_acquire_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 16.52s
- v5-cont1156_native_pin_edit_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 35.96s
- v5-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1518 filtered out; finished in 0.93s
- v5-cont1158_native_pair: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1518 filtered out; finished in 0.98s
- v5-cont1159_multi_axis_fifo: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 7.50s
- v5-cont1159_native_mixed: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 4.19s
- v5-cont1159_uniform_marginal_interval_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 0.43s
- v5-cont1160: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 2.33s
- v5-cont1161_cohort_head_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 1.59s
- v5-cont1161_uniform_query_pin_retirement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 5.71s
- v5-cont1161_uniform_query_pin_retirement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 0.49s
- v5-cont703_pfc2: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 0.25s
- v5-cont707_native_mixed: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 0.64s
- v5-cont732: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1520 filtered out; finished in 7.49s
- v5-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1512 filtered out; finished in 13.58s
- v5-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1494 filtered out; finished in 12.52s
- v6-cont1160: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 3.57s
- v6-cont1161_cohort_head_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 1.97s
- v6-cont1161_uniform_query_pin_retirement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 7.82s
- v6-cont1161_uniform_query_pin_retirement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1521 filtered out; finished in 0.71s
- workspace-check: exit 0

## Case evidence
```text
v5-cont1159_native_mixed: CONT1159_PFC3 mode=0 n=4096 group=1 mass=17179869184 issuance_ms=136.851 commit_ms=232.167 scratch_requested=1440 scratch_live_before=0 scratch_live_after=0 PASS
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=1 domain=persistent requested=707520 live_delta=-39184 allocations=2529 grows=1095 peak_live_process=3542328
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=1 domain=native requested=440340 live_delta=-26168 allocations=1303 grows=60 peak_live_process=1731180
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=1 domain=physical requested=109769 live_delta=-2665 allocations=645 grows=208 peak_live_process=860413
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=1 domain=metadata requested=482808 live_delta=0 allocations=413 grows=14 peak_live_process=819200
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=1 domain=value requested=3660016 live_delta=-5008 allocations=25419 grows=4 peak_live_process=20384
v5-cont1159_native_mixed: CONT1159_PFC3 mode=0 n=4096 group=4 mass=17179869184 issuance_ms=128.015 commit_ms=159.330 scratch_requested=0 scratch_live_before=0 scratch_live_after=0 PASS
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=4 domain=persistent requested=10176 live_delta=4352 allocations=34 grows=24 peak_live_process=3542328
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=4 domain=native requested=1344 live_delta=0 allocations=12 grows=0 peak_live_process=1731180
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=4 domain=physical requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=1706581
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=4 domain=metadata requested=0 live_delta=0 allocations=0 grows=0 peak_live_process=819200
v5-cont1159_native_mixed: CONT1159_ALLOC mode=0 n=4096 group=4 domain=value requested=3540672 live_delta=0 allocations=24588 grows=0 peak_live_process=20592
v6-cont1160: CONT1160_COHORT mode=0 n=4096 roots=5 mass=17179869184 issuance_ms=250.790 commit_ms=252.262 scratch_requested=576 PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=0 staged=false duplicate=false charges=[(65591, 79094), (70663, 85318)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=0 staged=false duplicate=true charges=[(68102, 81614), (73302, 87966)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=0 staged=true duplicate=false charges=[(65591, 79094), (70663, 85318)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=0 staged=true duplicate=true charges=[(68102, 81614), (73302, 87966)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=1 staged=false duplicate=false charges=[(65591, 79094), (70663, 85318)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=1 staged=false duplicate=true charges=[(68102, 81614), (73302, 87966)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=1 staged=true duplicate=false charges=[(65591, 79094), (70663, 85318)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=1 staged=true duplicate=true charges=[(68102, 81614), (73302, 87966)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=2 staged=false duplicate=false charges=[(65591, 79094), (70663, 85318)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=2 staged=false duplicate=true charges=[(68102, 81614), (73302, 87966)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=2 staged=true duplicate=false charges=[(65591, 79094), (70663, 85318)] PASS
v6-cont1161_cohort_head_lease_matrix: CONT1161_HEAD_LEASE mode=2 staged=true duplicate=true charges=[(68102, 81614), (73302, 87966)] PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=0 crash=Some(0) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=0 crash=Some(1) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=0 crash=Some(2) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=0 crash=Some(3) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=0 crash=Some(4) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=0 crash=Some(5) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=0 crash=Some(6) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=1 crash=Some(0) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=1 crash=Some(1) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=1 crash=Some(2) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=1 crash=Some(3) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=1 crash=Some(4) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=1 crash=Some(5) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=1 crash=Some(6) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=2 crash=Some(0) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=2 crash=Some(1) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=2 crash=Some(2) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=2 crash=Some(3) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=2 crash=Some(4) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=2 crash=Some(5) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_crash_matrix: CONT1161_QUERY_PIN_RETIRE mode=2 crash=Some(6) mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_matrix: CONT1161_QUERY_PIN_RETIRE mode=0 crash=None mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_matrix: CONT1161_QUERY_PIN_RETIRE mode=1 crash=None mass=4/2/0 pins=5/4/0 PASS
v6-cont1161_uniform_query_pin_retirement_matrix: CONT1161_QUERY_PIN_RETIRE mode=2 crash=None mass=4/2/0 pins=5/4/0 PASS
```

## Changed source paths
- crates/kernel-durability/src/metadata/aggregate.rs
- crates/kernel-durability/src/store/carrier_history_h0018.rs
- crates/kernel-durability/src/store/replay_cut_h0001.rs
- crates/kernel-durability/src/store/retention_partition736.rs
- crates/kernel-plan/src/runtime_impl/bundle/history_index.rs
- crates/kernel-plan/src/runtime_impl/causal_key_product1127.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/durable/runtime_open.rs
- crates/kernel-plan/src/runtime_impl/plan_factor_source700.rs
- crates/kernel-plan/src/test_parts/cont1161_cohort_lease.rs
- crates/kernel-plan/src/tests.rs
- crates/kernel-query/src/maintained_plan.rs
