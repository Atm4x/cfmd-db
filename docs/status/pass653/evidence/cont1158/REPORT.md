# CONT1158 — Shared native PFC2 and selective uniform FIFO erasure

Canonical V4, Rust 1.100.0 offline locked. Input CONT1157 V4. Edit start UTC 2026-11-29T21:34:40+00:00, pre-packaging UTC 2026-11-29T21:51:35.080592+00:00, elapsed since edit start 0:16:55.080592; initial investigation preceded edit start. PASS653 6/7; ZDM 13/17; I 11/13 local, 2/10 strict; H 5/10; H06 5/6 scoped; H09 7/8; H10 11/14. No gate promotion.

## I: native shared PFC2

`RuntimeRelationalCausalObservation::issue_source_native_count_pair1158` issues exactly two ordered roots: global and grouped COUNT in either order, same Join of exact I64 single-column Bag scans. One factor table and two projection cells, live B1 seal, shared run-length sorted-key oracle. Strict factor-only builder refuses unavailable factor topology; no dense fallback in new issuance. Publication verifies complete ordered pair, common live source seal, shared Arc topology and full independently rebuilt continuation, not merely two COUNT results. Cold reconstruction for narrow PFC2 epoch-1 no-prefix shape builds factor-only and caches reconstructed owners by source revision and epoch to preserve sharing. Both root commitments use unchanged PFC2 durable receipt; source seal is live only. Legacy Plan-origin API remains an active supported path, not replaced by this limited issuer. No wire-format change. No claim of general product proof, arbitrary histories, prefixes, large-lease admission, PFC3 or arbitrary cohort. Lease charges both roots conservatively (may duplicate input charge), no credit limit change.

N4096 V2: CONT1158_N4096 mass=8388608 roots=2 issuance_ms=50.636 commit_ms=51.278 scratch_requested=65600 scratch_live_before=0 scratch_live_after=0 PASS
N4096 V4: CONT1158_N4096 mass=8388608 roots=2 issuance_ms=43.418 commit_ms=46.921 scratch_requested=65600 scratch_live_before=0 scratch_live_after=0 PASS
Both roots of one Forest over 8,388,608 logical join occurrences, grouped counts 4,194,304 each. Negative tests: missing root, invalid order, identical projection, split independently issued owners, foreign Forest with extra unmatched input and equal COUNT. All original 4096 physical B1 rows and one new row checked after cold open. Scratch requested is issuance-domain bytes only. V4 lease matrix 12/12 (three storage profiles, two phases, two root orders), stale conflict, exact one ticket and retry/unchanged credit; V4 18/18 same-head crash/retry (three profiles, two orders, three publication points), shared owner after cold reconstruction. This is not arbitrary stale process-loss. V1 failed new pair issuance because factor owner routing assumed cell index 0; V2 corrects route equality to the actual owner, adds diagnostic distinction between factor-build and initial-chain failure. Prior singleton and PFC2 V1 regressions passed. V3/V4 repeat pair tests after H change.

## H06f: selective historical right-axis coordinates, scoped

`UniformProductChronology1128::erase_dead_historical_right_coordinates1158` is invoked on the active successor after signed surplus publication ranges are formed. For single-right-axis historical owners (strictly older than new revision), union every retained run interval for each Arc axis; compact the physical coordinate array to precisely that union; rebase internal run offsets while preserving event keys, masses, class and original StableRowHandles. Current revision axis and multi-right-axis / PayloadChronology untouched. Immutable pre-existing snapshots and separately issued signed delta remain unchanged, not forcibly erased. One replacement Arc per affected historical axis, allocator-aware persistent handles and metadata interval vectors, no output-product enumeration. BTreeMap scratch indexing follows existing standard map convention, not measured as a dedicated allocator domain. Algorithm visits retained runs and sorts interval lists, so it is not yet a bounded writer-pause guarantee. No new durable payload format; original historical axis proof image/pins and archived WAL remain subject to existing retention authority.

Independent finite FIFO oracle 19,600 transitions PASS. Dedicated N4096 finite test retains exactly 2048 of 4096 handles, all original coordinates and historical source revision, event frontier unchanged, zero-mass erasure. V4 runtime fixture deliberately physically removes the second half of input handles, while semantic FIFO removes the FIRST half of output occurrences; surviving historical coordinates are therefore not interchangeable with current B1 physical handles. Three storage profiles verified old snapshot unchanged, exact surviving tuples, cold reopen, checkpoint, compaction, second deletion to zero, second cold reopen and compaction. Encoded checkpoint payload including 104 bytes envelope: 65,728 -> 32,960 -> 120 bytes. 32,768 bytes selectively removed while mass remains 2048. This is actual Q-owner coordinate erasure, not a proof that archival B1 pinned images can be shortened or physically deleted. H06f remains partial pending original source-issued liveness contract, historical partial-cut integration, native pins/replacement authority, other axes and owner types, selective erasure crash matrix. No destructive historical Γ guards removed. No H06 promotion.

## Regression and limitations

V4 old native pin 6 lifecycle +126 SIGKILL, CONT1126 migrations 12/12, crash 15/15, FIFO oracle and large active Join, ingress I0019 (8 PASS/2 expected ignored), historical H 28 PASS. Workspace all-target check exit 0. No full workspace test suite, no new SQLite comparison. V4 production H changes are same as V3; V4 adds runtime erasure fixture. PFC2 production unchanged V2-V4. See exact exits below for other completed regressions; incomplete or empty filters not counted. No broad H06f closure. Next: finish PFC3/cohort native owner and actual historical pin liveness cutover, not unrelated Q expansion.

## Changed source paths
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/causal_key_product1127.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/plan_factor_source700.rs
- crates/kernel-plan/src/tests.rs
- crates/kernel-query/src/maintained_plan.rs
- crates/kernel-query/src/maintained_plan/source_native_count1157.rs
- crates/kernel-plan/src/test_parts/cont1158_native_pair.rs

## Exact completed exits
- check: exit 0
- v1-build: exit 0
- v1-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1500 filtered out; finished in 1.03s
- v1-cont1158_native_pair_crash_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.06s
- v1-cont1158_native_pair_n4096: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.41s
- v1-cont1158_native_pair_rolling_lease_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.03s
- v1-cont703_pfc2: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.20s
- v1-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1494 filtered out; finished in 11.27s
- v1-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 10.79s
- v2-build: exit 0
- v2-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1500 filtered out; finished in 0.81s
- v2-cont1158_native_pair_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 1.23s
- v2-cont1158_native_pair_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 1.36s
- v2-cont1158_native_pair_rolling_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.67s
- v2-cont703_pfc2: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.20s
- v2-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1494 filtered out; finished in 12.14s
- v2-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 11.65s
- v3-build: exit 0
- v3-cont1126_finite_global_surplus_coordinates: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 0.93s
- v3-cont1126_large_active_join: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 1.79s
- v3-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1501 filtered out; finished in 0.83s
- v3-cont1158_native_pair_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 0.84s
- v3-cont1158_native_pair_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 0.92s
- v3-cont1158_native_pair_rolling_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 0.61s
- v3-cont1158_selective_fifo_axis_erasure: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 0.01s
- v3-cont703_pfc2: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 0.22s
- v3-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1495 filtered out; finished in 11.92s
- v3-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 12.50s
- v4-build: exit 0
- v4-cont1126_finite_global_surplus_coordinates: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.87s
- v4-cont1126_join_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 1.19s
- v4-cont1126_join_passthrough_migration: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 1.83s
- v4-cont1126_join_transformed_migration: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 1.82s
- v4-cont1126_large_active_join: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 1.76s
- v4-cont1126_shared_right_axis_large_and_forged_geometry: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.13s
- v4-cont1127_product_archived_lineage: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.05s
- v4-cont1128_binary_archived_lineage: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.06s
- v4-cont1156_native_carrier_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 2.23s
- v4-cont1156_native_pin_acquire_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 20.78s
- v4-cont1156_native_pin_edit_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 31.05s
- v4-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1502 filtered out; finished in 0.78s
- v4-cont1158_fifo_erasure_runtime_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 6.77s
- v4-cont1158_native_pair_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.69s
- v4-cont1158_native_pair_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.87s
- v4-cont1158_native_pair_rolling_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.92s
- v4-cont1158_selective_fifo_axis_erasure: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.00s
- v4-cont700_plan_origin: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.17s
- v4-cont701: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1502 filtered out; finished in 1.23s
- v4-cont703_pfc2: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.21s
- v4-cont707_native_mixed: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 0.80s
- v4-cont732: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 7.61s
- v4-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1496 filtered out; finished in 12.87s
- v4-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 17.50s
- workspace-check: exit 0

## V4 case evidence
```text
CONT1158_N4096 mass=8388608 roots=2 issuance_ms=43.418 commit_ms=46.921 scratch_requested=65600 scratch_live_before=0 scratch_live_after=0 PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=0 staged=false grouped=false PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=0 staged=false grouped=true PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=0 staged=true grouped=false PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=0 staged=true grouped=true PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=1 staged=false grouped=false PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=1 staged=false grouped=true PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=1 staged=true grouped=false PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=1 staged=true grouped=true PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=2 staged=false grouped=false PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=2 staged=false grouped=true PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=2 staged=true grouped=false PASS
CONT1158_CHARGE head bytes=44425 work=205886
CONT1158_CHARGE stale bytes=94379 work=718157
CONT1158_NATIVE_PAIR mode=2 staged=true grouped=true PASS
CONT1158_CRASH mode=0 grouped=false point=before_prepare PASS
CONT1158_CRASH mode=0 grouped=false point=after_prepare PASS
CONT1158_CRASH mode=0 grouped=false point=after_commit PASS
CONT1158_CRASH mode=0 grouped=true point=before_prepare PASS
CONT1158_CRASH mode=0 grouped=true point=after_prepare PASS
CONT1158_CRASH mode=0 grouped=true point=after_commit PASS
CONT1158_CRASH mode=1 grouped=false point=before_prepare PASS
CONT1158_CRASH mode=1 grouped=false point=after_prepare PASS
CONT1158_CRASH mode=1 grouped=false point=after_commit PASS
CONT1158_CRASH mode=1 grouped=true point=before_prepare PASS
CONT1158_CRASH mode=1 grouped=true point=after_prepare PASS
CONT1158_CRASH mode=1 grouped=true point=after_commit PASS
CONT1158_CRASH mode=2 grouped=false point=before_prepare PASS
CONT1158_CRASH mode=2 grouped=false point=after_prepare PASS
CONT1158_CRASH mode=2 grouped=false point=after_commit PASS
CONT1158_CRASH mode=2 grouped=true point=before_prepare PASS
CONT1158_CRASH mode=2 grouped=true point=after_prepare PASS
CONT1158_CRASH mode=2 grouped=true point=after_commit PASS
CONT1158_ERASURE old_bytes=65624 retained_bytes=32856 surviving=2048 retired=2048 PASS
CONT1158_ERASURE_RUNTIME mode=0 initial=65728 retained=32960 empty=120 old_snapshot_exact=1 surviving=2048 PASS
CONT1158_ERASURE_RUNTIME mode=1 initial=65728 retained=32960 empty=120 old_snapshot_exact=1 surviving=2048 PASS
CONT1158_ERASURE_RUNTIME mode=2 initial=65728 retained=32960 empty=120 old_snapshot_exact=1 surviving=2048 PASS
CONT1126_GLOBAL_SURPLUS_ORACLE transitions=19600
CONT1126_ACTIVE_DELTA remove=false mass=2048 support=1
CONT1126_ACTIVE_DELTA remove=true mass=2048 support=1
CONT1126_ACTIVE_JOIN before=(4096, 8388608, 262312, 8388608) after=(4097, 8390656, 295168, 8390656) final=(4096, 8388608, 295104, 8390656)
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_DIRECT_JOIN mode=0 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_DIRECT_JOIN mode=0 staged=true passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_DIRECT_JOIN mode=1 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_DIRECT_JOIN mode=1 staged=true passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_DIRECT_JOIN mode=2 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_DIRECT_JOIN mode=2 staged=true passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=0 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=0 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=0 point=extent_reserved PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=0 point=extent_staged PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=0 point=before_prepare PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=0 point=after_prepare PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=0 point=after_commit PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=1 point=extent_reserved PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=1 point=extent_staged PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=1 point=before_prepare PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=1 point=after_prepare PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=1 point=after_commit PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=2 point=extent_reserved PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=2 point=extent_staged PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=2 point=before_prepare PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=2 point=after_prepare PASS
CONT1126_JOIN_LEASE alias_census=280 reserved_work=364
CONT1126_JOIN_LEASE alias_census=328 reserved_work=412
CONT1126_JOIN_CRASH mode=2 point=after_commit PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=None exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((0, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=false crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=0 archived=true crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=false crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=1 archived=true crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=false crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((1, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 0)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 1)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 2)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 3)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 4)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 5)) exact_handles=2 transfer=1 copy=1 release=3 PASS
CONT1156_NATIVE_PIN profile=2 archived=true crash=Some((2, 6)) exact_handles=2 transfer=1 copy=1 release=3 PASS
```
