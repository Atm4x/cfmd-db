# CONT1164 — Canonical CPH1 live historical Carrier replacement

Canonical V4, input CONT1163 V3 (source SHA256 manifest verified). Rust 1.100.0 offline locked jobs 2; test debug=0/codegen units=256/incremental=0. Investigation began UTC 2026-11-30T00:06:28+00:00, edit start 2026-11-30T00:08:49+00:00, pre-packaging 2026-11-30T00:26:02.363173+00:00, wall since investigation 0:19:34.363173, since edit start 0:17:13.363173. PASS653 6/7, ZDM 13/17, I local 11/13 strict 2/10, H 5/10, H06 5/6 scoped, H09 7/8, H10 11/14. No gate promotion.

## H06f / H08 / H10

H06f scoped live-pin replacement and physical reclamation PASS: source-issued partial cut at exact original Uniform Query boundary; preserve immutable origin generation/checkpoint/head, pin ID, consumer/role, raw relation/handle, birth and Carrier digest. Independently verify old generation, exact original WAL physical commitment and boundary predecessor, then transfer only Query-managed references to the existing canonical CPH1 base owner. No extra retained physical generation for a replacement reference. Manual references still retain their original physical generation. Candidate archive preflight in active directory and SingleFile publication; cold verify from published CPH1. 6/6 direct mixed/manual lifecycle, 21/21 SIGKILL publication and N4096 (4098 managed pins, 2048 live coordinates absent from HEAD) verify old physical generation reclamation, no extra cut-generation archive, exact Q snapshots, cold recovery and final dead-pin retirement. Three further late-replacement lifecycle cases after ordinary rotation PASS; original boundary metadata also binds every replacement to the exact old reference, including ID, consumer and role. Broader older-origin acquisition, simultaneous distinct boundaries, PayloadChronology/tree, mixed historical Γ, re-cut with live references and backup/streaming/fork/freshness remain open. Full CPH1 closure and boundary payload remain; physical archive reclamation does not imply full historical erasure or total disk reduction.

`HistoricalCarrierPinH0018` durable appendix V3 distinguishes original generation retention and canonical boundary references. No compatibility shim. Original identity immutable. `retained_generation1164()` determines physical retention, not origin generation. `replace_query_boundary_pins1164` independently revalidates original pinned source and compares exact original target physical digest in the boundary WAL descriptor with independently published partial checkpoint B1. No live HEAD equality substitution. The cold validator checks the canonical archive base proof, exact predecessor and original raw Carrier identity. The supported native publisher verifies the actual selected archive before publication, and cold recovery verifies the persisted archive. Only managed references are replaced; manual references remain exact and reference-only edits cannot mutate managed references. Existing destructive historical guards remain. The operation is explicit maintenance, not automatically scheduled at every write. No new second persistent payload or serving owner.

V1 test fixture selected the same physical handles as FIFO victims and failed the absent-HEAD condition. V2 corrected it, verified six lifecycle and 21 SIGKILL cases and N4096. V2 used a separate physical boundary generation; discarded because it duplicated archive payload. V3 instead reuses existing CPH1; all three target tests PASS. V4 binds full original reference metadata and verifies delayed replacement after rotation.

N4096: 4096 C rows, one A row and two B occurrences at the boundary, 8192 boundary occurrences, 4096 live after physical deletion; 4098 managed refs, 2048 absent from HEAD. V2 before/after total container bytes 2,802,131/5,595,200; V3 2,707,923/3,379,264. These are individual fixture runs, not controlled ABBA performance comparisons; container metadata/layout and canonical CPH1 are included. Physical old generation absence checked explicitly; no total disk saving asserted. Final case evidence below. Exact live references retain full canonical boundary proof, even after subset retirement. Remaining historical payload cannot be pruned just from reference absence. Transient full checkpoint/CPH1 decode and repeated validation under writer lock are not a bounded-pause or allocator/RSS proof; H10k/m/n remain open. No full workspace test suite or SQLite comparison. No I feature change.

## I-historical / I-crash / I-credit

I unchanged in production; retain CONT1163 original process-lost relation-only stale native cohort recovery. General mixed/cascade/object/explicit-coordinate stale effects, prefixes/epochs, group COMMIT and full admission cost remain open.

## Completed exits
- build1: exit 0
- build2: exit 0
- build3: exit 0
- build4: exit 0
- check1: exit 0
- v1-cont1164_boundary_replacement_crash_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 0.04s — thread 'tests::cont1164_boundary_replacement_crash_matrix' (51144) panicked at crates/kernel-plan/src/test_parts/cont1164_boundary_replacement.rs:24:97:
- v1-cont1164_boundary_replacement_matrix: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 0.05s — thread 'tests::cont1164_boundary_replacement_matrix' (51140) panicked at crates/kernel-plan/src/test_parts/cont1164_boundary_replacement.rs:24:97:
- v1-cont1164_boundary_replacement_n4096: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 0.32s — thread 'tests::cont1164_boundary_replacement_n4096' (51142) panicked at crates/kernel-plan/src/test_parts/cont1164_boundary_replacement.rs:24:97:
- v2-cont1164_boundary_replacement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 6.31s
- v2-cont1164_boundary_replacement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 1.27s
- v2-cont1164_boundary_replacement_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 11.72s
- v3-cont1164_boundary_replacement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 6.07s
- v3-cont1164_boundary_replacement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 1.14s
- v3-cont1164_boundary_replacement_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1536 filtered out; finished in 10.01s
- v4-cont1156_native_carrier_pin: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 1.85s
- v4-cont1160_native_cohort: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1534 filtered out; finished in 2.54s
- v4-cont1161_query_pin: exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1538 filtered out; finished in 0.00s
- v4-cont1162_native_stale_cohort: exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1538 filtered out; finished in 0.00s
- v4-cont1163_recovered_boundaries: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 0.74s
- v4-cont1164_boundary_replacement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 6.31s
- v4-cont1164_boundary_replacement_late_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 0.80s
- v4-cont1164_boundary_replacement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 1.63s
- v4-cont1164_boundary_replacement_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 9.50s
- v4-extra-cont1159_multi_axis_fifo_runtime_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 11.85s
- v4-extra-cont1159_native_mixed_storage_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 0.47s
- v4-extra-cont1161_cohort_head_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 2.75s
- v4-extra-cont1162_stale_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 1.55s
- v4-extra-cont1163_recovered_lease_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 0.89s
- v4-extra-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1528 filtered out; finished in 14.88s
- v4-extra-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1510 filtered out; finished in 23.23s
- v4-ing-cont1158_native_pair: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1534 filtered out; finished in 1.69s
- v4-ing-cont1159_native_pfc3: exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1538 filtered out; finished in 0.00s
- v4-ing-cont1161_cohort_lease: exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1538 filtered out; finished in 0.00s
- v4-ing-cont1162_stale_cohort_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 0.19s
- v4-ing-cont1163_atomic_reprepare_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 2.44s
- v4-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1528 filtered out; finished in 20.45s
- v4-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1510 filtered out; finished in 24.72s
- v4-reg-cont1156_native_pin_acquire_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 16.54s
- v4-reg-cont1156_native_pin_edit_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 55.56s
- v4-reg-cont1161_uniform_query_pin_retirement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 6.12s
- v4-reg-cont1161_uniform_query_pin_retirement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1537 filtered out; finished in 0.57s
- workspace-check-v4: exit 0

Zero-test filters are not counted; only completed exits above are certified.

## Final case evidence
```text
CONT1164_REPLACE mode=0 n=4 manual=false late=false crash=None absent_head=2 managed=6 before_bytes=10745 after_bytes=10599 replace_ms=20.309 PASS
CONT1164_REPLACE mode=0 n=4 manual=true late=false crash=None absent_head=2 managed=6 before_bytes=10939 after_bytes=10793 replace_ms=35.408 PASS
CONT1164_REPLACE mode=1 n=4 manual=false late=false crash=None absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=21.161 PASS
CONT1164_REPLACE mode=1 n=4 manual=true late=false crash=None absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=22.641 PASS
CONT1164_REPLACE mode=2 n=4 manual=false late=false crash=None absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=52.395 PASS
CONT1164_REPLACE mode=2 n=4 manual=true late=false crash=None absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=78.712 PASS
CONT1164_REPLACE mode=0 n=4 manual=false late=false crash=Some(0) absent_head=2 managed=6 before_bytes=10745 after_bytes=10599 replace_ms=42.287 PASS
CONT1164_REPLACE mode=0 n=4 manual=false late=false crash=Some(1) absent_head=2 managed=6 before_bytes=10745 after_bytes=10599 replace_ms=20.744 PASS
CONT1164_REPLACE mode=0 n=4 manual=false late=false crash=Some(2) absent_head=2 managed=6 before_bytes=10745 after_bytes=10599 replace_ms=21.900 PASS
CONT1164_REPLACE mode=0 n=4 manual=false late=false crash=Some(3) absent_head=2 managed=6 before_bytes=10745 after_bytes=10599 replace_ms=30.583 PASS
CONT1164_REPLACE mode=0 n=4 manual=false late=false crash=Some(4) absent_head=2 managed=6 before_bytes=10745 after_bytes=10599 replace_ms=23.029 PASS
CONT1164_REPLACE mode=0 n=4 manual=false late=false crash=Some(5) absent_head=2 managed=6 before_bytes=10745 after_bytes=10599 replace_ms=0.427 PASS
CONT1164_REPLACE mode=0 n=4 manual=false late=false crash=Some(6) absent_head=2 managed=6 before_bytes=10745 after_bytes=10599 replace_ms=0.426 PASS
CONT1164_REPLACE mode=1 n=4 manual=false late=false crash=Some(0) absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=20.476 PASS
CONT1164_REPLACE mode=1 n=4 manual=false late=false crash=Some(1) absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=19.743 PASS
CONT1164_REPLACE mode=1 n=4 manual=false late=false crash=Some(2) absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=18.865 PASS
CONT1164_REPLACE mode=1 n=4 manual=false late=false crash=Some(3) absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=18.807 PASS
CONT1164_REPLACE mode=1 n=4 manual=false late=false crash=Some(4) absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=19.864 PASS
CONT1164_REPLACE mode=1 n=4 manual=false late=false crash=Some(5) absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=0.318 PASS
CONT1164_REPLACE mode=1 n=4 manual=false late=false crash=Some(6) absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=0.470 PASS
CONT1164_REPLACE mode=2 n=4 manual=false late=false crash=Some(0) absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=47.057 PASS
CONT1164_REPLACE mode=2 n=4 manual=false late=false crash=Some(1) absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=27.744 PASS
CONT1164_REPLACE mode=2 n=4 manual=false late=false crash=Some(2) absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=37.794 PASS
CONT1164_REPLACE mode=2 n=4 manual=false late=false crash=Some(3) absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=29.326 PASS
CONT1164_REPLACE mode=2 n=4 manual=false late=false crash=Some(4) absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=40.194 PASS
CONT1164_REPLACE mode=2 n=4 manual=false late=false crash=Some(5) absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=0.334 PASS
CONT1164_REPLACE mode=2 n=4 manual=false late=false crash=Some(6) absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=0.688 PASS
CONT1164_REPLACE mode=1 n=4096 manual=false late=false crash=None absent_head=2048 managed=4098 before_bytes=2707923 after_bytes=3379264 replace_ms=1362.441 PASS
CONT1164_REPLACE mode=0 n=4 manual=true late=true crash=None absent_head=2 managed=6 before_bytes=10939 after_bytes=10793 replace_ms=20.855 PASS
CONT1164_REPLACE mode=1 n=4 manual=true late=true crash=None absent_head=2 managed=6 before_bytes=53987 after_bytes=41024 replace_ms=29.310 PASS
CONT1164_REPLACE mode=2 n=4 manual=true late=true crash=None absent_head=2 managed=6 before_bytes=54021 after_bytes=41024 replace_ms=38.308 PASS
```

## Changed source paths
- crates/kernel-durability/src/metadata/aggregate.rs
- crates/kernel-durability/src/store/carrier_history_h0018.rs
- crates/kernel-durability/src/store/checkpoint_publication.rs
- crates/kernel-durability/src/store/migration_history.rs
- crates/kernel-durability/src/store/replay_cut_h0001.rs
- crates/kernel-durability/src/store/single_file_backend.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/cont1164_boundary_replacement.rs
- crates/kernel-plan/src/tests.rs
