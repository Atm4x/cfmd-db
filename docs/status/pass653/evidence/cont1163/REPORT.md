# CONT1163 — Original recovered native stale cohort / atomic REPREPARE

Canonical V3, input CONT1162 V4 (source SHA256 manifest verified). Rust 1.100.0 offline locked, jobs 2, test debug=0/codegen units=256/incremental=0. Investigation began UTC 2026-11-29T23:45:54+00:00, edit start 2026-11-29T23:49:51+00:00, pre-packaging 2026-11-30T00:04:39.555210+00:00, wall since investigation 0:18:45.555210, since edit start 0:14:48.555210. PASS653 6/7, ZDM 13/17, I local 11/13, I strict 2/10, H 5/10, H06 5/6 scoped, H09 7/8, H10 11/14. No gate promotion.

## I-historical / I-crash / I-credit

CONT1163 original process-lost stale PREPARE for native Forest cohort (admitted PFC grammar, epoch1/no intent prefix, same-schema ordinary scalar relation-only Bag, retained active WAL/checkpoint). Exact canonical original mutations, receipts, formation guard and recovered PREPARE token, original Physical/B1 replay through exact committed prefix; internal recovered-owner certificate, no client-supplied capsule or HEAD substitution, exact historical frame and complete suffix checks, atomic REPREPARE. Three profiles: 9/9 original crash boundaries, 18/18 second-crash replacement scenarios, 3/3 deeper materialized prefix/suffix second-crash cases, 6/6 newly activated Building/Staged leases, N4096 five roots, exact full B1 order and cold replay; before-first-PREPARE remains fail closed. No old process lease resurrection or cross-schema, explicit-coordinate, mixed/cascade/object, signed/epoch/prefix or group acceptance.

`DurableRevisionStore::pin_recovered_native_formation1163`: require the exact recovered token, active rowless checkpoint, causal floor, stale formation and at most 256 committed-revision span from checkpoint to original PREPARE source. Reuse H0006 native read generation/range lease; verify published metadata, checkpoint, captured journal endpoint and unresolved PREPARE LSN/CRC/transaction/effect/target. No fresh authority from a client descriptor. Directory and SingleFile reads occur after releasing the writer lock. The cap is a committed-revision span, not a limit on all WAL physical frames or bytes. Current recovered PREPARE source must equal durable HEAD (existing `recovered_native_prepare1154`); no arbitrary rebase after a newer committed HEAD.

`retry_original_stale_cohort1163`: client inputs canonical original durable observation receipts and mutations, without live source snapshot; same exact original PREPARE intent checked before reading and again under the normal publication lock. `replay_recovered_native_formation1163` builds a temporary rowless runtime from verified source checkpoint and the exact committed prefix, verifies/imports causal checkpoint where present, then independently reconstructs the factor-only cohort from original B1 and its manifest. V2 uses private `RecoveredNativeCohort1163` tied to that exact immutable formation pointer and original receipt list, so the publisher reuses the reconstructed shared capsules rather than compiling the same factor graph a second time. Client live capsule path continues to independently rebuild and compare. `certify_recovered_relation_frame1154` and `certify_native_cohort_suffix1162` retain exact class/coordinate and intervening effect checks. Publisher revalidates the original token and lineage/head; existing exact descriptor equality and atomic native WAL REPREPARE commit path unchanged. Canonical retry identity also works after the tested migration/CPH1 recovery, not after physical destruction of all original history (not exercised). No new durable formats, no dense Join owner, no legacy/vendor edits or generic authority bypass.

The newly activated lease charges the shared observation owner and exact retained frame/suffix under existing policy. Wrong request and committed retry do not spend a ticket; valid retry spends one. Credit limits unchanged. The off-lock checkpoint/WAL decoding and prefix reconstruction are not fully charged by the existing candidate policy; full decoded-generation memory/IO, global allocation coverage, contention and writer-pause/work bounds remain unproved. Recovery uses existing transient full checkpoint decode and ephemeral native roots; not a second persistent serving authority. No full workspace suite or SQLite comparison. N4096 fixture has 4096 per input relation, 5 roots and total Join mass 17,179,869,184. Timing is single retry through commit, not cold open, and the V1/V2/V3 runs are not controlled performance comparisons. Allocator requested counts are cumulative deltas in the named domains only; no RSS or global peak claim.

## H06f / H08 / H10

H06f unchanged in production. Prior managed dead-pin retirement and original source-generation preservation remain; no live-pin replacement, older-origin acquisition, payload/tree or physical archive erasure. Recovered PREPARE retains existing no-destructive-cut guard; source replay uses a process-local generation read lease, not a new persistent owner.

No source release inferred from a live roster. `HistoricalCarrierPinH0018` currently binds generation/checkpoint/boundary/predecessor, semantic schema/environment, birth and original Carrier digest. A later equal-valued HEAD row is insufficient. A viable next architecture needs a source-issued replacement proof for each exact live coordinate, verified against original authority before publication and independently on cold open. For coordinates already absent from physical B1 but retained by Q FIFO, a later B1 boundary alone cannot certify replacement. Do not remove original pin/Γ guard. Prior pin lifecycle/crash regression exits below; no H06f acceptance promotion.

## Verification

V1 test compile failed with `PhysicalRowId` vs `StableRowHandle` fixture mismatch; corrected. V1 production/recovery target tests passed. V2 removes the redundant owner rebuild and adds materialized deep prefix/suffix test. V3 test-only refinement checks stable B1 handles of all three relations separately from physical row addresses. Exact completed exits below; the misspelled `cont1159_multiaxis_fifo` filter matched zero tests and is not counted (correct `cont1159_multi_axis_fifo_runtime_matrix` passed). Workspace all-target checks V1 and V2 PASS. V3 production same as V2.

## Completed exits
- base-check: exit 0
- build1: exit 101 — error[E0308]: mismatched types
- build2: exit 0
- build3: exit 0
- build4: exit 0
- check1: exit 0
- v1-cont1153_atomic_reprepare_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1531 filtered out; finished in 4.53s
- v1-cont1154_original_stale_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1531 filtered out; finished in 0.91s
- v1-cont1154_stale_retry_after_reopen_under_migration_lease: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1531 filtered out; finished in 0.29s
- v1-cont1161_uniform_query_pin_retirement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1531 filtered out; finished in 0.54s
- v1-cont1162_stale_: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1527 filtered out; finished in 2.45s
- v1-cont1163_atomic_reprepare_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1531 filtered out; finished in 2.45s
- v1-cont1163_recovered_boundaries: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1531 filtered out; finished in 0.62s
- v1-cont1163_recovered_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1531 filtered out; finished in 0.80s
- v1-cont1163_recovered_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1531 filtered out; finished in 4.21s
- v1-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1522 filtered out; finished in 11.25s
- v1-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1504 filtered out; finished in 11.38s
- v2-cont1153_atomic_reprepare_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 5.01s
- v2-cont1154_original_stale_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 1.04s
- v2-cont1154_stale_retry_after_reopen_under_migration_lease: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 0.35s
- v2-cont1156_native_carrier_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 1.85s
- v2-cont1156_native_pin_acquire_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 15.58s
- v2-cont1156_native_pin_edit_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 30.13s
- v2-cont1157_native_count: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1529 filtered out; finished in 0.92s
- v2-cont1158_native_pair: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1529 filtered out; finished in 1.08s
- v2-cont1159_multi_axis_fifo_runtime_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 7.91s
- v2-cont1159_multiaxis_fifo: exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1533 filtered out; finished in 0.00s
- v2-cont1159_native_mixed: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1528 filtered out; finished in 4.37s
- v2-cont1160_native_cohort: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1529 filtered out; finished in 2.53s
- v2-cont1161_cohort_head_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 1.28s
- v2-cont1161_uniform_query_pin_retirement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 5.05s
- v2-cont1161_uniform_query_pin_retirement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 0.57s
- v2-cont1162_stale_: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1528 filtered out; finished in 2.73s
- v2-cont1163_atomic_reprepare_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 1.80s
- v2-cont1163_recovered_boundaries: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 0.83s
- v2-cont1163_recovered_deeper_materialized: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 0.55s
- v2-cont1163_recovered_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 0.67s
- v2-cont1163_recovered_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 3.92s
- v2-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1523 filtered out; finished in 12.32s
- v2-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 12.78s
- v3-cont1163_atomic_reprepare_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 1.91s
- v3-cont1163_recovered_boundaries: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 0.92s
- v3-cont1163_recovered_deeper_materialized: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 0.59s
- v3-cont1163_recovered_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 1.00s
- v3-cont1163_recovered_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1532 filtered out; finished in 4.38s
- workspace-check-v2: exit 0
- workspace-check: exit 0

## Final case evidence
```text
CONT1163_NO_PREPARE mode=0 offset=0 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=10.640 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.076 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_NO_PREPARE mode=1 offset=0 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=12.870 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.074 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_NO_PREPARE mode=2 offset=0 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=9.633 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.153 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=9.015 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=120 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=9.208 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=8.200 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=120 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=9.644 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=9.598 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.074 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=9.198 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=9.554 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=8.201 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=9.583 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=9.461 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.077 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=10.457 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=14.464 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=10.353 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=10.344 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=11.247 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.075 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4096 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=533.990 scratch_requested=320 native_requested=1299880 physical_requested=904709 persistent_requested=16282664 history_requested=68 codec_requested=240 native_live_before=1277488 native_live_after=1277480 PASS
CONT1163_RECOVERED_LEASE mode=0 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=0 staged=true charge=Some((149919, 180750)) PASS
CONT1163_RECOVERED_LEASE mode=1 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=1 staged=true charge=Some((149919, 180750)) PASS
CONT1163_RECOVERED_LEASE mode=2 staged=false charge=Some((139535, 168062)) PASS
CONT1163_RECOVERED_LEASE mode=2 staged=true charge=Some((149919, 180750)) PASS
CONT1163_REPREPARE mode=0 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=15.849 scratch_requested=672 native_requested=51132 physical_requested=7214 persistent_requested=73176 history_requested=170 codec_requested=600 native_live_before=24192 native_live_after=27600 PASS
CONT1163_REPREPARE mode=1 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=16.273 scratch_requested=672 native_requested=51132 physical_requested=7214 persistent_requested=73176 history_requested=170 codec_requested=3968 native_live_before=24192 native_live_after=27600 PASS
CONT1163_REPREPARE mode=2 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=22.241 scratch_requested=672 native_requested=51132 physical_requested=7214 persistent_requested=73176 history_requested=170 codec_requested=4070 native_live_before=24192 native_live_after=27600 PASS
```

## Changed source paths
- crates/kernel-durability/src/store/recovery.rs
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/types.rs
- crates/kernel-plan/src/test_parts/cont1159_native_mixed.rs
- crates/kernel-plan/src/test_parts/cont1163_recovered_cohort.rs
- crates/kernel-plan/src/tests.rs
