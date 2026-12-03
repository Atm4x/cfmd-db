# CONT1160 — Native Forest cohort and Uniform query boundary pins

Canonical V4. Input CONT1159 V6; Rust 1.100.0 offline locked jobs 2. Investigation started UTC 2026-11-29T22:16:29+00:00, edits started 2026-11-29T22:19:03+00:00, pre-packaging 2026-11-29T22:35:17.239587+00:00, elapsed 0:18:48.239587. PASS653 6/7; ZDM 13/17; I local 11/13, strict 2/10; H 5/10, H06 5/6 scoped, H09 7/8, H10 11/14. No gate promotion.

## I — native Forest cohort (I nonlinear/composite, I historical, I crash)

`issue_source_native_cohort1160` builds an ordered Forest over the admitted exact PFC1/PFC2 count and PFC3 mixed aggregate grammar (epoch 1, empty prefix), allowing duplicate and differently grouped roots. The strict compiler requires all factor routes and independently computes outputs from source sorted key census and weighted exact arithmetic; shares the source census and projection oracle by graph/shape. No dense fallback on this path. Five roots (two groups COUNT/SUM, repeated COUNT) verified on all three storage profiles and N4096. Multiple factor owners are supported by the compiler but not separately exercised by this fixture. Native receipt uses the WAL tag bit 58 and durable digest of ordered root manifest and original B1 roster: exact current GSW1 support class/handle membership, allocation frontier, stable handle logical order, source revision and semantic binding. No raw page addresses; no second owner. Existing non-native cohort remains separate active contract; no compatibility shim. Publication verifies complete group, common Arc route, independently rebuilt full Forest, original roster and receipt; forged split owner, missing root, same-output altered support and self-consistent false roster seal rejected. Cold rowless replay rebuilds from actual original head, validates receipt and seal, never uses dense verifier. Model-only history rebuild rejects native receipt instead of stripping it and falling back. Historical formation, later epochs/prefixes, destructive history/checkpoint carrying native cohort, rolling lease charge/admission, stale recovery, general topology and I-group remain open. No caps raised. Same-head crash/retry tested (18 cases, two group-key orders, 3 profiles, before PREPARE/after PREPARE/after COMMIT); no arbitrary stale claim.

## H — H06f

H06f partial: exact Uniform query live roster on one retention boundary, pin acquisition in independently replayed partial cut, 3/3 profiles, old snapshot and cold compaction. No automatic release; manual pin lifecycle unchanged; older origins rejected, payload/tree unsupported.

`live_axis_marginals1160` is shared by coordinate erasure and pin selection, visits runs and per-axis intervals; merges intervals and emits deduplicated (consumer, role, relation, StableRowHandle) without product enumeration. Runtime selects explicit consumer IDs under durability lock and refuses unsupported roots, duplicate IDs, older source revisions. Existing partial cut independently replays and compares live head, exact physical and causal images before selecting the roster; original Carrier/B1 boundary lineage checked by H06e issuer, pins published atomically with cut. Fixture starts with no matching third input, births 8 occurrences at boundary, deletes half, finite output-coordinate oracle selects exactly 5 handles of original source; pinned archive persists cold and compaction. Selection is not a new managed pin ownership class: release remains explicit manual API; no automatic prune and no claim of safe managed retirement. This is scoped boundary acquisition, not general liveness across older origins, independent replacement, signed/retry/kill coverage, or bounded pause.

## Measurements and limitations

N4096 is 4096 rows per source (12,288 physical rows), logical join mass 17,179,869,184. HistoryScratch requested = 0 refers ONLY to tracked domain; BTreeMap/Vec allocations and other domains not included, not zero allocation. Timings include host concurrency from regressions, not controlled benchmarking. No SQLite comparison and no full workspace test suite; workspace all-target check and targeted regression exits below. No legacy/vendor edits.

## Completed exits
- build-v1: exit 101 — error[E0308]: mismatched types
- build-v2: exit 0
- build-v3: exit 0
- build-v4: exit 0
- h-check: exit 101 — error[E0425]: cannot find type `MaterializationId` in this scope
- plan-check: exit 0
- query-check: exit 0
- v2-cohort: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1513 filtered out; finished in 3.14s
- v3-cont1126_finite_global_surplus_coordinates: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 1.35s
- v3-cont1156_native_carrier_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 2.00s
- v3-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1514 filtered out; finished in 2.41s
- v3-cont1158_native_pair: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1514 filtered out; finished in 2.54s
- v3-cont1159_multi_axis_fifo: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 8.36s
- v3-cont1159_native_mixed: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1513 filtered out; finished in 7.32s
- v3-cont1159_uniform_marginal_interval_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 0.41s
- v3-cont1160: exit 101 — test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 1513 filtered out; finished in 4.52s — called `Result::unwrap()` on an `Err` value: Runtime(PhysicalTypeMismatch)
- v3-cont703_pfc2: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 0.30s
- v3-cont707_native_mixed: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out; finished in 0.72s
- v3-cont732: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1516 filtered out; finished in 8.88s
- v3-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1508 filtered out; finished in 30.03s
- v3-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1490 filtered out; finished in 38.28s
- v4-cont1160: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1513 filtered out; finished in 3.83s
- workspace-check: exit 0

V1 test-only compile errors (borrow/private type), H initial check missing qualified MaterializationId, V3 H fixture failed before publication at ordinary insertion into empty source (`PhysicalTypeMismatch`); revised fixture used nonempty B1. Production PFC cohort and regressions passed V3; V4 H fixture result recorded above.

## Case evidence
```text
v2-cohort: test tests::cont1160_native_cohort_n4096 ... CONT1160_COHORT mode=0 n=4096 roots=5 mass=17179869184 issuance_ms=215.471 commit_ms=194.955 scratch_requested=0 PASS
v2-cohort: test tests::cont1160_native_cohort_storage_matrix ... CONT1160_COHORT mode=0 n=4 roots=5 mass=16 issuance_ms=2.310 commit_ms=4.707 scratch_requested=0 PASS
v2-cohort: CONT1160_COHORT mode=1 n=4 roots=5 mass=16 issuance_ms=2.004 commit_ms=4.440 scratch_requested=0 PASS
v2-cohort: CONT1160_COHORT mode=2 n=4 roots=5 mass=16 issuance_ms=1.853 commit_ms=5.037 scratch_requested=0 PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=0 group=1 point=before_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=0 group=1 point=after_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=0 group=1 point=after_commit PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=0 group=4 point=before_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=0 group=4 point=after_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=0 group=4 point=after_commit PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=1 group=1 point=before_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=1 group=1 point=after_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=1 group=1 point=after_commit PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=1 group=4 point=before_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=1 group=4 point=after_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=1 group=4 point=after_commit PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=2 group=1 point=before_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=2 group=1 point=after_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=2 group=1 point=after_commit PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=2 group=4 point=before_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=2 group=4 point=after_prepare PASS
v3-cont1160: CONT1160_COHORT_CRASH mode=2 group=4 point=after_commit PASS
v3-cont1160: test tests::cont1160_native_cohort_n4096 ... CONT1160_COHORT mode=0 n=4096 roots=5 mass=17179869184 issuance_ms=199.805 commit_ms=188.847 scratch_requested=0 PASS
v3-cont1160: test tests::cont1160_native_cohort_storage_matrix ... CONT1160_COHORT mode=0 n=4 roots=5 mass=16 issuance_ms=3.154 commit_ms=7.438 scratch_requested=0 PASS
v3-cont1160: CONT1160_COHORT mode=1 n=4 roots=5 mass=16 issuance_ms=3.242 commit_ms=6.729 scratch_requested=0 PASS
v3-cont1160: CONT1160_COHORT mode=2 n=4 roots=5 mass=16 issuance_ms=2.143 commit_ms=5.224 scratch_requested=0 PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=0 group=1 point=before_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=0 group=1 point=after_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=0 group=1 point=after_commit PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=0 group=4 point=before_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=0 group=4 point=after_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=0 group=4 point=after_commit PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=1 group=1 point=before_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=1 group=1 point=after_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=1 group=1 point=after_commit PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=1 group=4 point=before_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=1 group=4 point=after_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=1 group=4 point=after_commit PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=2 group=1 point=before_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=2 group=1 point=after_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=2 group=1 point=after_commit PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=2 group=4 point=before_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=2 group=4 point=after_prepare PASS
v4-cont1160: CONT1160_COHORT_CRASH mode=2 group=4 point=after_commit PASS
v4-cont1160: test tests::cont1160_native_cohort_n4096 ... CONT1160_COHORT mode=0 n=4096 roots=5 mass=17179869184 issuance_ms=182.977 commit_ms=190.050 scratch_requested=0 PASS
v4-cont1160: test tests::cont1160_native_cohort_storage_matrix ... CONT1160_COHORT mode=0 n=4 roots=5 mass=16 issuance_ms=2.940 commit_ms=4.694 scratch_requested=0 PASS
v4-cont1160: CONT1160_COHORT mode=1 n=4 roots=5 mass=16 issuance_ms=1.742 commit_ms=5.224 scratch_requested=0 PASS
v4-cont1160: CONT1160_COHORT mode=2 n=4 roots=5 mass=16 issuance_ms=1.871 commit_ms=4.854 scratch_requested=0 PASS
v4-cont1160: test tests::cont1160_uniform_query_pin_matrix ... CONT1160_QUERY_PIN mode=0 mass=8/4 pins=5 PASS
v4-cont1160: CONT1160_QUERY_PIN mode=1 mass=8/4 pins=5 PASS
v4-cont1160: CONT1160_QUERY_PIN mode=2 mass=8/4 pins=5 PASS
```

## Changed source paths
- crates/kernel-durability/src/domain/transaction.rs
- crates/kernel-durability/src/lib.rs
- crates/kernel-durability/src/metadata/intent_codec.rs
- crates/kernel-durability/src/metadata/tests.rs
- crates/kernel-durability/src/store/replay_cut_h0001.rs
- crates/kernel-plan/src/runtime_impl/bundle/history_index.rs
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/causal_key_product1127.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/plan_factor_source700.rs
- crates/kernel-plan/src/runtime_impl/types.rs
- crates/kernel-plan/src/test_parts/cont1160_native_cohort.rs
- crates/kernel-plan/src/tests.rs
- crates/kernel-query/src/maintained_plan/source_native_cohort1160.rs
- crates/kernel-query/src/maintained_plan/source_native_count1157.rs
- crates/kernel-query/src/maintained_plan/source_native_mixed1159.rs
- crates/kernel-query/src/maintained_plan.rs
