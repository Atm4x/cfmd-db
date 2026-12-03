# CONT1157 — Source-native two-scan COUNT proof

Canonical V4. Rust 1.100.0 offline locked. Edit start UTC 2026-11-29T21:17:06+00:00, pre-packaging 2026-11-29T21:31:53.566727+00:00, elapsed 0:14:47.566727; initial investigation preceded edit start. Input CONT1156 V5. PASS653 6/7; ZDM 13/17; I 11/13 local, 2/10 strict; H 5/10; H06 5/6 scoped; H09 7/8; H10 11/14. No gate promotion.

## I product proof owner — scoped cutover

The source-native API `RuntimeRelationalCausalObservation::issue_source_native_count1157` issues a singleton epoch-1 no-prefix Forest directly from the admitted physical reader. Narrow shape: one-column I64 Bags, exact primitive I64 equivalence, two Scan operands joined at column 0, grouped column 0 or global COUNT, same result equivalence. `build_source_native_count1157` requires exactly one physical factor owner and one projection cell; no generic dense Plan fallback if factor admission fails. Independent oracle reads and sorts input keys with HistoryScratchAllocation and sums checked products of run lengths. Empty global group is handled by zero count. It compares exact output to factor state and publication independently reconstructs and compares complete retained factor topology. Live proof seal binds revision, current Gamma support roster/frontier, schema binding and physical page root; durable receipt retains existing PFC1 historical mass/query commitment. The new live seal is not a serialized proof of arbitrary historical B1 order. Existing Plan-origin proof API is still present; PFC2/3, cohort, prefixes and arbitrary product shapes remain blocked.

The lease path now admits this singleton native source proof and charges source extents, history, conservative comparison and factor work/bytes; exact existing budget unchanged. It is not a proof of a universal complexity bound. Cold direct reconstruct uses factor-only for this narrow PFC1 query shape; historical archive/cohort reconstruction remains the existing independent machinery. No wire format change. No H code changed. All old guards for destructive mixed checkpoint remain.

## Evidence

V2 N4096: CONT1157_N4096 mass=8388608 groups=2 issuance_ms=27.832 commit_ms=47.342 scratch_requested=65536 scratch_live_before=0 scratch_live_after=0 PASS
V4 N4096: CONT1157_N4096 mass=8388608 groups=2 issuance_ms=29.189 commit_ms=51.354 scratch_requested=65536 scratch_live_before=0 scratch_live_after=0 PASS
The stress test checks two groups of 4,194,304 each, rejects a substituted equal-output Forest with extra unmatched input support, accepts original proof, checks all 4096 original B1 coordinates and appended row after cold reopen, and independent cold observations. Not a large lease, not SQLite latency. Timing varies with concurrent build/tests. Scratch counts are requested bytes during issuance, not RSS or all-domain memory.

V4 12/12 rolling lease cases, both global and grouped COUNT, all three storage profiles and Building/Staged. Exact HEAD and stale guards, one-credit consumption, AlreadyCommitted without charge, conflict on changed count, transformed target and cold B1 order. V4 18/18 same-head guarded crash/retry cases (3 profiles x 2 count shapes x 3 PREPARE/COMMIT boundaries), exact retry and repeated cold reopen. Crash suite not stale or under restored lease. CONT700/701 old PFC1 tests 5/5; includes pre-existing 7-cut matrix. V3 I0019 8 PASS/2 expected ignored; H 28 PASS. Production V2-V4 identical; V3 corrected test topology and added crash tests, V4 activated test-only relation-only fault flag. Workspace check passed on V2 production before additional test-only edits; final V4 plan test build compiled them.

Initial query-check failed due accidental broad replacement of unrelated callsites, corrected. V1 plan tests failed due incorrect one-cell topology assertion, corrected V2. V2 lease test failed due remaining one-cell assertion in fixture, corrected V3. V3 crash fixture omitted the relation-only flag; explicit environment rerun passed 18/18, V4 fixture passes without external flag. First all-target check timed out, subsequent workspace check exit 0. No full workspace suite. No new comparative SQLite N4096. No H06f advancement. Continue replacing dense proof owner at PFC2/PFC3/cohort and ensure source-native proof durability beyond narrow mass receipt; finish I/H outstanding obligations, not unrelated Q.

## Changed paths
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/plan_factor_source700.rs
- crates/kernel-plan/src/tests.rs
- crates/kernel-query/src/maintained_plan.rs
- crates/kernel-query/src/maintained_plan/source_native_count1157.rs
- crates/kernel-plan/src/test_parts/cont1157_native_count.rs

## Exact completed exits
- base-cont700: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1495 filtered out; finished in 0.26s
- query-check: exit 101
- v1-build: exit 0
- v1-cont1157_native_count_n4096: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1497 filtered out; finished in 0.41s
- v1-cont1157_native_count_rolling_lease_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1497 filtered out; finished in 0.03s
- v1-cont700_plan_origin: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1497 filtered out; finished in 0.04s
- v1-cont701: exit 101 — test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 1494 filtered out; finished in 0.04s
- v2-build: exit 0
- v2-cont1157_native_count_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1497 filtered out; finished in 0.80s
- v2-cont1157_native_count_rolling_lease_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1497 filtered out; finished in 0.03s
- v2-cont700_plan_origin: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1497 filtered out; finished in 0.16s
- v2-cont701: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1494 filtered out; finished in 1.46s
- v3-build: exit 0
- v3-cont1157_native_count_crash_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 0.06s
- v3-cont1157_native_count_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 0.97s
- v3-cont1157_native_count_rolling_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 0.58s
- v3-cont700_plan_origin: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 0.14s
- v3-cont701: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1496 filtered out; finished in 1.48s
- v3-crash-env: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 1.47s
- v3-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1490 filtered out; finished in 12.05s
- v3-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1472 filtered out; finished in 12.08s
- v4-build: exit 0
- v4-cont1157_native_count_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 0.64s
- v4-cont1157_native_count_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 1.09s
- v4-cont1157_native_count_rolling_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 0.56s
- v4-cont700_plan_origin: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1499 filtered out; finished in 0.14s
- v4-cont701: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1496 filtered out; finished in 1.71s
- workspace-check: exit 0

## V4 case evidence
```text
CONT1157_N4096 mass=8388608 groups=2 issuance_ms=29.189 commit_ms=51.354 scratch_requested=65536 scratch_live_before=0 scratch_live_after=0 PASS
CONT1157_CHARGE head bytes=20072 work=61736
CONT1157_CHARGE stale bytes=41184 work=265303
CONT1157_NATIVE_COUNT mode=0 staged=false grouped=false PASS
CONT1157_CHARGE head bytes=18176 work=75954
CONT1157_CHARGE stale bytes=37488 work=269994
CONT1157_NATIVE_COUNT mode=0 staged=false grouped=true PASS
CONT1157_CHARGE head bytes=20072 work=61736
CONT1157_CHARGE stale bytes=41184 work=265303
CONT1157_NATIVE_COUNT mode=0 staged=true grouped=false PASS
CONT1157_CHARGE head bytes=18176 work=75954
CONT1157_CHARGE stale bytes=37488 work=269994
CONT1157_NATIVE_COUNT mode=0 staged=true grouped=true PASS
CONT1157_CHARGE head bytes=20072 work=61736
CONT1157_CHARGE stale bytes=41184 work=265303
CONT1157_NATIVE_COUNT mode=1 staged=false grouped=false PASS
CONT1157_CHARGE head bytes=18176 work=75954
CONT1157_CHARGE stale bytes=37488 work=269994
CONT1157_NATIVE_COUNT mode=1 staged=false grouped=true PASS
CONT1157_CHARGE head bytes=20072 work=61736
CONT1157_CHARGE stale bytes=41184 work=265303
CONT1157_NATIVE_COUNT mode=1 staged=true grouped=false PASS
CONT1157_CHARGE head bytes=18176 work=75954
CONT1157_CHARGE stale bytes=37488 work=269994
CONT1157_NATIVE_COUNT mode=1 staged=true grouped=true PASS
CONT1157_CHARGE head bytes=20072 work=61736
CONT1157_CHARGE stale bytes=41184 work=265303
CONT1157_NATIVE_COUNT mode=2 staged=false grouped=false PASS
CONT1157_CHARGE head bytes=18176 work=75954
CONT1157_CHARGE stale bytes=37488 work=269994
CONT1157_NATIVE_COUNT mode=2 staged=false grouped=true PASS
CONT1157_CHARGE head bytes=20072 work=61736
CONT1157_CHARGE stale bytes=41184 work=265303
CONT1157_NATIVE_COUNT mode=2 staged=true grouped=false PASS
CONT1157_CHARGE head bytes=18176 work=75954
CONT1157_CHARGE stale bytes=37488 work=269994
CONT1157_NATIVE_COUNT mode=2 staged=true grouped=true PASS
CONT1157_CRASH mode=0 grouped=false point=before_prepare PASS
CONT1157_CRASH mode=0 grouped=false point=after_prepare PASS
CONT1157_CRASH mode=0 grouped=false point=after_commit PASS
CONT1157_CRASH mode=0 grouped=true point=before_prepare PASS
CONT1157_CRASH mode=0 grouped=true point=after_prepare PASS
CONT1157_CRASH mode=0 grouped=true point=after_commit PASS
CONT1157_CRASH mode=1 grouped=false point=before_prepare PASS
CONT1157_CRASH mode=1 grouped=false point=after_prepare PASS
CONT1157_CRASH mode=1 grouped=false point=after_commit PASS
CONT1157_CRASH mode=1 grouped=true point=before_prepare PASS
CONT1157_CRASH mode=1 grouped=true point=after_prepare PASS
CONT1157_CRASH mode=1 grouped=true point=after_commit PASS
CONT1157_CRASH mode=2 grouped=false point=before_prepare PASS
CONT1157_CRASH mode=2 grouped=false point=after_prepare PASS
CONT1157_CRASH mode=2 grouped=false point=after_commit PASS
CONT1157_CRASH mode=2 grouped=true point=before_prepare PASS
CONT1157_CRASH mode=2 grouped=true point=after_prepare PASS
CONT1157_CRASH mode=2 grouped=true point=after_commit PASS
```
