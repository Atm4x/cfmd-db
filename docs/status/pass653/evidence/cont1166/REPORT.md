# CONT1166 — Source-qualified product retention and repeat replay cut

Canonical V4; input CONT1165 V4 SHA256 manifest verified. Rust 1.100.0 offline locked jobs 2, test debug=0/codegen units=256/incremental=0. Recorded edit start UTC 2026-11-30T01:11:32+00:00, pre-packaging 2026-11-30T01:28:37.215821+00:00, elapsed 0:17:05.215821. Investigation preceded recorded edit start. PASS653 6/7; ZDM 13/17; I 11/13 local, 2/10 strict; H 5/10; H06 5/6 scoped; H09 7/8; H10 11/14. No gate promotion.

## H06f

CONT1166: source-qualified product roster retains exact origin revision in addition to consumer, role, relation and StableRowHandle. Partial product re-cut selects new-boundary coordinates from independent replay (not live caller roster); independently compares complete native HEAD physical/causal state, old pin source groups and all consumers. Earlier live coordinates require previously certified exact pins; retain manual and live physical pins, retire dead managed pins atomically with cut. Ordinary retirement also compares origin-qualified identities. Verified multiple simultaneous source boundaries on the three storage profiles; existing general destructive-cut and mixed Γ guards retained. Replay-cut proof v3 commits the full exact pin roster at issuance and links to the parent proof. Live earlier canonical refs carry unchanged IDs and identity into the successor base; cold validation uses exact committed records and authenticated generation metadata, not original deleted Carrier bytes. This is certified transfer, not an independent cold reconstruction of deleted original source. No additional persistent owner. Additional tests cover overlapping B1 handles across different origins and replacement of the newer boundary after re-cut. V4 changes tests only relative to V3. H06f remains partial: older origins without pre-issued pins, full CPH1 selective payload erasure, general arbitrary multi-class tree, formerly participating FIFO-dead coordinates, broad mixed Γ, integrated work/pause bounds remain open. No broad gate promotion.

The full CPH1 is still required for independent replay of all state. A query pin roster is not a proof of sufficiency of a reduced physical checkpoint for the rest of the retained suffix. No physical B1 or causal checkpoint payload deletion based solely on query liveness. No general support for arbitrary older unpinned origins. Explicit maintenance, not automatic on writes. BTreeSet/BTreeMap scratch is not comprehensively allocator-metered; no writer pause proof. No full workspace suite or SQLite comparison. Ingress production semantics unchanged. V1 test build failed due to full-only causal-floor API use in rowless fixture; corrected in V2. V2 was fully tested; V3 is a separate durable format experiment and is only included if the targeted final matrices pass. For exact completed runs see below; intermediate results are not attributed to the final revision.

## Exact exits
- build1: exit 101 — error[E0599]: no method named `causal_coverage_root` found for struct `runtime_impl::DurableRuntime<RowlessRevisionCandidate>` in the current scope
- build2: exit 0
- build3: exit 0
- build4: exit 0
- check1: exit 0
- check3: exit 0
- v2-cont1160_uniform_query_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.18s
- v2-cont1161_uniform_query_pin_retirement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 5.27s
- v2-cont1164_boundary_replacement_late_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.72s
- v2-cont1164_boundary_replacement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 1.14s
- v2-cont1165_payload_fifo_roster_finite: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.53s
- v2-cont1165_payload_retention_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 9.53s
- v2-cont1165_payload_retention_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.47s
- v2-cont1165_tree_fifo_roster_finite: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.33s
- v2-cont1165_tree_retention_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.69s
- v2-cont1166_product_recut_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 11.07s
- v2-cont1166_product_recut_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 1.48s
- v2-cont1166_product_recut_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 8.73s
- v2-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1544 filtered out; finished in 24.88s
- v2-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 31.30s
- v3-cont1156_native_carrier_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 1.98s
- v3-cont1156_native_pin_acquire_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 15.73s
- v3-cont1156_native_pin_edit_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 31.31s
- v3-cont1160_native_cohort: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1550 filtered out; finished in 4.18s
- v3-cont1160_uniform_query_pin_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.17s
- v3-cont1161_uniform_query_pin_retirement_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 5.65s
- v3-cont1162_native_stale: exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1554 filtered out; finished in 0.00s
- v3-cont1163_recovered: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 5.59s
- v3-cont1164_boundary_replacement_late_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.77s
- v3-cont1164_boundary_replacement_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 1.17s
- v3-cont1165_payload_fifo_roster_finite: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.48s
- v3-cont1165_payload_retention_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 10.19s
- v3-cont1165_payload_retention_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.72s
- v3-cont1165_tree_fifo_roster_finite: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.34s
- v3-cont1165_tree_retention_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.45s
- v3-cont1166_product_recut_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 13.42s
- v3-cont1166_product_recut_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 1.37s
- v3-cont1166_product_recut_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 14.65s
- v3-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1544 filtered out; finished in 26.42s
- v3-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1526 filtered out; finished in 33.98s
- v4-cont1166_product_recut_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1554 filtered out; finished in 14.18s
- v4-cont1166_product_recut_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1554 filtered out; finished in 1.70s
- v4-cont1166_product_recut_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1554 filtered out; finished in 14.83s
- v4-cont1166_product_recut_overlapping_origins: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1554 filtered out; finished in 0.80s
- workspace4: exit 0

Only completed nonempty test filters are counted; v3-cont1162_native_stale matched zero tests and is not a regression pass.

## Final case evidence
```text
CONT1166_RECUT mode=0 n=4 canonical=false overlap=false crash=Some(0) old=3 new=3 recut_ms=64.819 PASS
CONT1166_RECUT mode=0 n=4 canonical=false overlap=false crash=Some(1) old=3 new=3 recut_ms=69.625 PASS
CONT1166_RECUT mode=0 n=4 canonical=false overlap=false crash=Some(2) old=3 new=3 recut_ms=69.843 PASS
CONT1166_RECUT mode=0 n=4 canonical=false overlap=false crash=Some(3) old=3 new=3 recut_ms=98.967 PASS
CONT1166_RECUT mode=0 n=4 canonical=false overlap=false crash=Some(4) old=3 new=3 recut_ms=85.979 PASS
CONT1166_RECUT mode=0 n=4 canonical=false overlap=false crash=Some(5) old=3 new=3 recut_ms=58.221 PASS
CONT1166_RECUT mode=0 n=4 canonical=false overlap=false crash=Some(6) old=3 new=3 recut_ms=51.889 PASS
CONT1166_RECUT mode=0 n=4 canonical=true overlap=false crash=Some(0) old=3 new=3 recut_ms=89.012 PASS
CONT1166_RECUT mode=0 n=4 canonical=true overlap=false crash=Some(1) old=3 new=3 recut_ms=97.071 PASS
CONT1166_RECUT mode=0 n=4 canonical=true overlap=false crash=Some(2) old=3 new=3 recut_ms=86.174 PASS
CONT1166_RECUT mode=0 n=4 canonical=true overlap=false crash=Some(3) old=3 new=3 recut_ms=83.466 PASS
CONT1166_RECUT mode=0 n=4 canonical=true overlap=false crash=Some(4) old=3 new=3 recut_ms=87.181 PASS
CONT1166_RECUT mode=0 n=4 canonical=true overlap=false crash=Some(5) old=3 new=3 recut_ms=59.317 PASS
CONT1166_RECUT mode=0 n=4 canonical=true overlap=false crash=Some(6) old=3 new=3 recut_ms=63.796 PASS
CONT1166_RECUT mode=1 n=4 canonical=false overlap=false crash=Some(0) old=3 new=3 recut_ms=57.782 PASS
CONT1166_RECUT mode=1 n=4 canonical=false overlap=false crash=Some(1) old=3 new=3 recut_ms=49.377 PASS
CONT1166_RECUT mode=1 n=4 canonical=false overlap=false crash=Some(2) old=3 new=3 recut_ms=51.285 PASS
CONT1166_RECUT mode=1 n=4 canonical=false overlap=false crash=Some(3) old=3 new=3 recut_ms=97.293 PASS
CONT1166_RECUT mode=1 n=4 canonical=false overlap=false crash=Some(4) old=3 new=3 recut_ms=71.621 PASS
CONT1166_RECUT mode=1 n=4 canonical=false overlap=false crash=Some(5) old=3 new=3 recut_ms=54.099 PASS
CONT1166_RECUT mode=1 n=4 canonical=false overlap=false crash=Some(6) old=3 new=3 recut_ms=53.312 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=false crash=Some(0) old=3 new=3 recut_ms=82.690 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=false crash=Some(1) old=3 new=3 recut_ms=81.012 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=false crash=Some(2) old=3 new=3 recut_ms=86.025 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=false crash=Some(3) old=3 new=3 recut_ms=137.442 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=false crash=Some(4) old=3 new=3 recut_ms=84.417 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=false crash=Some(5) old=3 new=3 recut_ms=59.348 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=false crash=Some(6) old=3 new=3 recut_ms=64.531 PASS
CONT1166_RECUT mode=2 n=4 canonical=false overlap=false crash=Some(0) old=3 new=3 recut_ms=66.451 PASS
CONT1166_RECUT mode=2 n=4 canonical=false overlap=false crash=Some(1) old=3 new=3 recut_ms=90.123 PASS
CONT1166_RECUT mode=2 n=4 canonical=false overlap=false crash=Some(2) old=3 new=3 recut_ms=78.575 PASS
CONT1166_RECUT mode=2 n=4 canonical=false overlap=false crash=Some(3) old=3 new=3 recut_ms=85.528 PASS
CONT1166_RECUT mode=2 n=4 canonical=false overlap=false crash=Some(4) old=3 new=3 recut_ms=75.748 PASS
CONT1166_RECUT mode=2 n=4 canonical=false overlap=false crash=Some(5) old=3 new=3 recut_ms=62.845 PASS
CONT1166_RECUT mode=2 n=4 canonical=false overlap=false crash=Some(6) old=3 new=3 recut_ms=57.849 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=false crash=Some(0) old=3 new=3 recut_ms=111.952 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=false crash=Some(1) old=3 new=3 recut_ms=114.619 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=false crash=Some(2) old=3 new=3 recut_ms=123.320 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=false crash=Some(3) old=3 new=3 recut_ms=125.096 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=false crash=Some(4) old=3 new=3 recut_ms=123.796 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=false crash=Some(5) old=3 new=3 recut_ms=83.910 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=false crash=Some(6) old=3 new=3 recut_ms=83.712 PASS
test tests::cont1166_product_recut_matrix ... CONT1166_RECUT mode=0 n=4 canonical=false overlap=false crash=None old=3 new=3 recut_ms=26.398 PASS
CONT1166_RECUT mode=0 n=4 canonical=true overlap=false crash=None old=3 new=3 recut_ms=33.582 PASS
CONT1166_RECUT mode=1 n=4 canonical=false overlap=false crash=None old=3 new=3 recut_ms=24.229 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=false crash=None old=3 new=3 recut_ms=19.405 PASS
CONT1166_RECUT mode=2 n=4 canonical=false overlap=false crash=None old=3 new=3 recut_ms=22.281 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=false crash=None old=3 new=3 recut_ms=33.982 PASS
test tests::cont1166_product_recut_n4096 ... CONT1166_RECUT mode=1 n=4096 canonical=true overlap=false crash=None old=2049 new=2049 recut_ms=1737.799 PASS
test tests::cont1166_product_recut_overlapping_origins ... CONT1166_RECUT mode=0 n=4 canonical=true overlap=true crash=None old=5 new=5 recut_ms=26.448 PASS
CONT1166_RECUT mode=1 n=4 canonical=true overlap=true crash=None old=5 new=5 recut_ms=20.199 PASS
CONT1166_RECUT mode=2 n=4 canonical=true overlap=true crash=None old=5 new=5 recut_ms=32.712 PASS
```

## Changed source paths
- crates/kernel-durability/src/lib.rs
- crates/kernel-durability/src/metadata/aggregate.rs
- crates/kernel-durability/src/store/carrier_history_h0018.rs
- crates/kernel-durability/src/store/checkpoint_publication.rs
- crates/kernel-durability/src/store/replay_cut_h0001.rs
- crates/kernel-durability/src/store.rs
- crates/kernel-plan/src/runtime_impl/causal_key_product1127.rs
- crates/kernel-plan/src/runtime_impl/causal_payload_product1130.rs
- crates/kernel-plan/src/runtime_impl/causal_tree_rank1131.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/cont1166_product_recut.rs
- crates/kernel-plan/src/tests.rs
