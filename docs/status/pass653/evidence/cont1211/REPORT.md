# CONT1211 — Shared conditional cofactor and projected unique access

Canonical input CONT1210 B; canonical output B (CONT1211). First observed UTC 2026-12-01T13:32:11+00:00, evidence cutoff 2026-12-01T13:50:37.841129+00:00, elapsed 0:18:26.841129. Excludes final packaging. Rust 1.100.0 (0ef1bc386 2026-11-09), offline locked, check jobs=2, test jobs=1; CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. 5194 input SHA256 entries checked before edits. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

A: eliminate duplicated CensusMessage1182 rows. CensusBoundary1182 and CensusCofactor1182 now share immutable exact CensusFactor1181 owners (Arc). Leading selector seek via sorted primary rows; varying nonleading columns have sorted primary ordinal postings; constants omit postings. No duplicate keys/weights in these postings. Equality and ordering use exact scope and rows, not pointer identity or digest; equal repeated factors still contribute multiplicatively. Restriction visits selected ordinals, projects only touched connected residual components (including selector edges for semijoin reachability) and retains unrelated factors by Arc. Retained-selector vector contraction replaces per-candidate scalar calls in signed census, shared histogram and axis/class selection. Unary-only contraction intersects exact selector support; residual contraction uses existing bounded sparse bucket elimination plus existing exact disjoint conditioning, no factor cap increase. Selector output size is bounded by the local alphabet, not joined tuples. Saturation semantics preserved. This is operation-local message ownership/reuse, not yet a persistent elimination DAG across arbitrary revisions.

B: add derived projected-key -> payload-group membership directory to TreeRole1131, sharing immutable keys (no extra weight/label/physical row owner). COW maintenance only on presence transitions. Unique coordinate selection now uses exact weighted projected support and directory, bypasses raw class traversal; a single group uses the existing direct group path. Constant-gap-aware monotone seek joins bound prefix across globally constant columns, which removes a wide correlated posting intersection when all intervening gaps are known. Not a general multicolumn correlation bound. The directory adds O(number of group-key memberships) persistent storage, not a second primary row store. No old reader, compatibility shim, SQL route, guard weakening, vendor or Legacy changes.

## New local oracles (canonical B)

```text
running 5 tests
test runtime_impl::cont1211_indexed_cofactor_n4096 ... CONT1211_INDEXED n=4096 candidates=1 unrelated_rows_shared=4096 native_requested=48 metadata_requested=16 PASS
ok
test runtime_impl::cont1211_projected_unique_n4096 ... CONT1211_PROJECTED_UNIQUE n=4096 intersection_candidates=1 reverse_shared=136/139 persistent_requested=4016 pinned_and_cold=PASS
ok
test runtime_impl::cont1211_role_vector_finite ... CONT1211_ROLE_VECTOR checks=2278 PASS
ok
test runtime_impl::cont1211_vector_finite ... CONT1211_VECTOR_FINITE checks=3780 saturated_and_repeated_message=PASS
ok
test runtime_impl::cont1211_vector_residual_n4096 ... CONT1211_VECTOR_RESIDUAL n=4096 output=4097 batch_ms=18.150 seven_point_ms=9.581 native_requested=65552 metadata_requested=459016 PASS
ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.33s
```
6058 new finite comparisons (3780 + 2278), plus three N4096 scoped checks. Indexed cofactor: 4096 -> 1 candidate; unrelated 4096 rows share the owner; requested Native 48 B, Metadata 16 B. Projected unique: correlated wide intersection -> 1 candidate; 136/139 persistent directory pages shared, 4016 B cumulative persistent allocation for deletion patch, ambiguity/move/pinned root/independent reconstruction checked. Vector residual output 4097, all weights checked; 7 sampled scalar points are not a full pointwise baseline. No extrapolation or global resource guarantee from these local counters.

## Build and registration scope

Input baseline and A/B scoped execution register original Rank integration test part and runtime unit tests; unrelated integration test attributes temporarily removed, helpers retained. Selected acceptance assertions unchanged. Temporary fixture-only phase timestamps separated effect issue+commit from subsequent verifier. All test_parts restored byte-for-byte (`diff -qr` exit 0); final full-harness cargo check covers restored harness and canonical B production. This is not a full workspace test execution. No new OOM (cgroup oom_kill=0 at evidence cutoff). Initial baseline launch attempted the wrong cargo output path (exit 127), corrected using cargo's actual executable path; fresh baseline completed. No optimized opt-level instruction sample; phase measurements are unoptimized test profile, and some runs overlap other checks/tests. Timings are not controlled ABBA.

## Exact build exits
- baseline scoped build: exit 0; Finished `test` profile [unoptimized] target(s) in 2m 00s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:00.72; Maximum resident set size (kbytes): 2853648; Exit status: 0
- A scoped check (pre-final refinement): exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 50.89s
- A scoped build: exit 0; Finished `test` profile [unoptimized] target(s) in 1m 10s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:10.81; Maximum resident set size (kbytes): 2856196; Exit status: 0
- B scoped build: exit 0; Finished `test` profile [unoptimized] target(s) in 1m 09s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:09.73; Maximum resident set size (kbytes): 2869520; Exit status: 0
- B full original harness check: exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 39.44s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:39.48; Maximum resident set size (kbytes): 2186068; Exit status: 0

## Exact completed execution ledger

### A (preliminary, not canonical): 34/34 completed commands exit 0

- `tests::cont1207_rank_rolling_n4096_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 50.20s | WALL=50.21 CPU=49.59 RSS=130968
- `cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 4.47s | WALL=4.47 CPU=4.45 RSS=37904
- `cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 2.79s | WALL=2.80 CPU=2.78 RSS=36968
- `cont1137_graph_fixed_variables_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.06s | WALL=0.06 CPU=0.05 RSS=29872
- `cont1141_prepared_subset_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.34s | WALL=0.34 CPU=0.34 RSS=31128
- `cont1182_cohort_boundary_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.04s | WALL=0.04 CPU=0.03 RSS=29648
- `cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.54s | WALL=0.54 CPU=0.52 RSS=53676
- `cont1183_multikey_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 4.02s | WALL=4.02 CPU=3.97 RSS=54660
- `cont1184_histogram_degenerate_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=34320
- `cont1186_bounded_contraction_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.69s | WALL=0.69 CPU=0.66 RSS=29976
- `cont1186_class_select_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.36s | WALL=0.37 CPU=0.36 RSS=33872
- `cont1187_fixed_subset_projection_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.08s | WALL=0.08 CPU=0.07 RSS=23136
- `cont1191_persistent_support_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.07s | WALL=0.07 CPU=0.06 RSS=36196
- `cont1191_support_mass_reuse_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=34700
- `cont1204_batch_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 1.59s | WALL=1.58 CPU=1.58 RSS=36176
- `cont1205_anti_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.90s | WALL=0.90 CPU=0.89 RSS=38128
- `cont1206_difference_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 1.08s | WALL=1.08 CPU=1.07 RSS=36592
- `cont1206_difference_saturated_debt` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.00s | WALL=0.01 CPU=0.00 RSS=33496
- `cont1207_rank_support_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.58s | WALL=0.58 CPU=0.57 RSS=36488
- `cont1207_rank_support_saturated` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.00s | WALL=0.01 CPU=0.00 RSS=33864
- `cont1207_rank_support_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.87s | WALL=0.87 CPU=0.84 RSS=46852
- `cont1208_rank_local_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.41s | WALL=0.40 CPU=0.39 RSS=35160
- `cont1208_rank_local_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 2.09s | WALL=2.10 CPU=2.02 RSS=54520
- `cont1209_rank_fiber_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.69s | WALL=0.68 CPU=0.68 RSS=36888
- `cont1209_rank_fiber_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 2.34s | WALL=2.34 CPU=2.29 RSS=66132
- `cont1210_conditional_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.36s | WALL=0.37 CPU=0.35 RSS=35540
- `cont1210_conditional_support_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=31248
- `cont1210_implicit_column_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.03s | WALL=0.03 CPU=0.02 RSS=31992
- `cont1136_rank_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 2.01s | WALL=2.01 CPU=1.94 RSS=59924
- `cont1136_rank_passthrough` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 11.75s | WALL=11.74 CPU=11.51 RSS=60496
- `cont1136_rank_transformed` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 15.44s | WALL=15.45 CPU=15.21 RSS=60260
- `cont1136_rank_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 19.12s | WALL=19.12 CPU=18.71 RSS=59668
- `tests::cont1207_rank_rolling_n4096_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 42.37s | WALL=42.37 CPU=41.95 RSS=125604
- `tests::cont1207_rank_rolling_n4096_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 45.43s | WALL=45.43 CPU=45.07 RSS=125688

### B (canonical): 34/34 completed commands exit 0

- `cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 4.61s | WALL=4.61 CPU=4.59 RSS=37748
- `cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 3.32s | WALL=3.32 CPU=3.29 RSS=37100
- `cont1137_graph_fixed_variables_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.06s | WALL=0.06 CPU=0.05 RSS=29756
- `cont1141_prepared_subset_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.35s | WALL=0.35 CPU=0.33 RSS=30780
- `cont1182_cohort_boundary_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.03s | WALL=0.03 CPU=0.03 RSS=29808
- `cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.59s | WALL=0.59 CPU=0.53 RSS=53500
- `cont1183_multikey_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 4.58s | WALL=4.58 CPU=4.51 RSS=55484
- `cont1184_histogram_degenerate_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=34080
- `cont1186_bounded_contraction_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.71s | WALL=0.71 CPU=0.70 RSS=29912
- `cont1186_class_select_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.36s | WALL=0.36 CPU=0.34 RSS=30212
- `cont1187_fixed_subset_projection_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.15s | WALL=0.15 CPU=0.12 RSS=27140
- `cont1191_persistent_support_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.09s | WALL=0.09 CPU=0.08 RSS=37140
- `cont1191_support_mass_reuse_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=35076
- `cont1204_batch_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 1.60s | WALL=1.60 CPU=1.58 RSS=36184
- `cont1205_anti_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.98s | WALL=0.98 CPU=0.97 RSS=37576
- `cont1206_difference_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 1.09s | WALL=1.09 CPU=1.08 RSS=36420
- `cont1206_difference_saturated_debt` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=33632
- `cont1207_rank_support_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.60s | WALL=0.60 CPU=0.60 RSS=35864
- `cont1207_rank_support_saturated` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=33476
- `cont1207_rank_support_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.92s | WALL=0.91 CPU=0.89 RSS=46688
- `cont1208_rank_local_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.47s | WALL=0.47 CPU=0.45 RSS=35060
- `cont1208_rank_local_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 2.19s | WALL=2.19 CPU=2.15 RSS=54276
- `cont1209_rank_fiber_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.63s | WALL=0.64 CPU=0.63 RSS=36832
- `cont1209_rank_fiber_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 2.61s | WALL=2.60 CPU=2.52 RSS=65900
- `cont1210_conditional_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.36s | WALL=0.36 CPU=0.35 RSS=35672
- `cont1210_conditional_support_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=31256
- `cont1210_implicit_column_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 0.03s | WALL=0.03 CPU=0.03 RSS=27656
- `cont1136_rank_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 2.27s | WALL=2.27 CPU=2.17 RSS=60820
- `cont1136_rank_passthrough` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 13.86s | WALL=13.86 CPU=13.56 RSS=60884
- `tests::cont1207_rank_rolling_n4096_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 55.46s | WALL=55.46 CPU=54.91 RSS=129988
- `cont1136_rank_transformed` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 17.78s | WALL=17.79 CPU=17.45 RSS=61092
- `cont1136_rank_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 28.15s | WALL=28.15 CPU=22.78 RSS=60376
- `tests::cont1207_rank_rolling_n4096_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 63.32s | WALL=63.32 CPU=48.39 RSS=124404
- `tests::cont1207_rank_rolling_n4096_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 64.92s | WALL=64.95 CPU=54.52 RSS=126348

### B fully-key-bound rolling: 3/3 completed commands exit 0

- `single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 49.81s | WALL=49.82 CPU=41.32 RSS=116960
- `directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 61.10s | WALL=61.11 CPU=50.56 RSS=123344
- `encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 62.25s | WALL=62.26 CPU=47.08 RSS=119344

A local CONT1211 four-test filter exit 0 (4 passed); B local CONT1211 five-test filter exit 0 (5 passed). Baseline Directory exit 0; 1 passed; wall 59.87s; RSS 125980 KiB.

## Phase separation: original N4096 partial-bound Directory fixture

| Transaction | Baseline commit / verify ms | A commit / verify ms | B commit / verify ms |
|---|---:|---:|---:|
| 2607020 | 851.631 / 1606.898 | 902.144 / 1590.712 | 978.789 / 1865.086 |
| 2607031 | 1026.818 / 8634.595 | 907.804 / 4183.171 | 989.240 / 4633.015 |
| 2607032 | 853.420 / 2171.018 | 851.086 / 2203.051 | 1109.175 / 2204.571 |
| 2607033 | 989.026 / 7537.828 | 896.709 / 3311.096 | 1182.819 / 3578.431 |

The commit interval includes source-effect issue and public commit, not fixture coordinates or receipt traversal. The verifier interval includes the independent finite coordinate oracle, surplus, signed range materialization and view assertions. The timer excludes some setup/cold work; do not infer a production commit speedup from verifier gains. Directory whole test baseline 59.87s, A 50.21s, B 55.46s. A and B have different index layouts. Initial and retry work counters follow.

### tmp / c1211-baseline-run2.log

- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=0 ms=595.575 scan_rows=10249 work=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2051, local_slice_rows1208: 4097, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2051, fiber_groups1209: 0, fiber_slice_rows1209: 4105, fiber_bin_rows1209: 10, fiber_guard_rows1209: 4105 } persistent_requested=29651384 metadata_requested=5655610 native_requested=13128096`
- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=1 ms=92.893 scan_rows=1 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 3, rendered_classes: 1, local_slice_rows1208: 1, local_interval_labels1208: 1, local_postings1208: 1, local_map_changes1208: 1, fiber_groups1209: 3, fiber_slice_rows1209: 2, fiber_bin_rows1209: 0, fiber_guard_rows1209: 3 } persistent_requested=49816 metadata_requested=1431578 native_requested=5160`
- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=2 ms=101.903 scan_rows=1 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 2, rendered_classes: 0, local_slice_rows1208: 1, local_interval_labels1208: 1, local_postings1208: 1, local_map_changes1208: 0, fiber_groups1209: 3, fiber_slice_rows1209: 2, fiber_bin_rows1209: 0, fiber_guard_rows1209: 5 } persistent_requested=59688 metadata_requested=1430786 native_requested=5520`
- `CONT1207_RANK_ROLLING_N4096 local=false mode=0 n=4096 attempts=3 initial=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2052, local_slice_rows1208: 4097, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2052, fiber_groups1209: 0, fiber_slice_rows1209: 4105, fiber_bin_rows1209: 10, fiber_guard_rows1209: 4108 } PASS`

### c1211-runs / tests::cont1207_rank_rolling_n4096_directory.log

- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=0 ms=585.797 scan_rows=10249 work=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2051, local_slice_rows1208: 4097, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2051, fiber_groups1209: 0, fiber_slice_rows1209: 4105, fiber_bin_rows1209: 10, fiber_guard_rows1209: 4105 } persistent_requested=29651384 metadata_requested=5655610 native_requested=13128096`
- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=1 ms=80.567 scan_rows=1 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 3, rendered_classes: 1, local_slice_rows1208: 1, local_interval_labels1208: 1, local_postings1208: 1, local_map_changes1208: 1, fiber_groups1209: 3, fiber_slice_rows1209: 2, fiber_bin_rows1209: 0, fiber_guard_rows1209: 3 } persistent_requested=49816 metadata_requested=1431578 native_requested=5160`
- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=2 ms=77.922 scan_rows=1 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 2, rendered_classes: 0, local_slice_rows1208: 1, local_interval_labels1208: 1, local_postings1208: 1, local_map_changes1208: 0, fiber_groups1209: 3, fiber_slice_rows1209: 2, fiber_bin_rows1209: 0, fiber_guard_rows1209: 5 } persistent_requested=59688 metadata_requested=1430786 native_requested=5520`
- `CONT1207_RANK_ROLLING_N4096 local=false mode=0 n=4096 attempts=3 initial=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2052, local_slice_rows1208: 4097, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2052, fiber_groups1209: 0, fiber_slice_rows1209: 4105, fiber_bin_rows1209: 10, fiber_guard_rows1209: 4108 } PASS`

### c1211-B-runs / tests::cont1207_rank_rolling_n4096_directory.log

- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=0 ms=663.857 scan_rows=10249 work=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2051, local_slice_rows1208: 4097, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2051, fiber_groups1209: 0, fiber_slice_rows1209: 4105, fiber_bin_rows1209: 10, fiber_guard_rows1209: 4105 } persistent_requested=29685880 metadata_requested=5786618 native_requested=13128096`
- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=1 ms=90.243 scan_rows=1 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 3, rendered_classes: 1, local_slice_rows1208: 1, local_interval_labels1208: 1, local_postings1208: 1, local_map_changes1208: 1, fiber_groups1209: 3, fiber_slice_rows1209: 2, fiber_bin_rows1209: 0, fiber_guard_rows1209: 3 } persistent_requested=50472 metadata_requested=1431578 native_requested=5160`
- `CONT1207_RANK_CAPTURE local=false mode=0 attempt=2 ms=93.417 scan_rows=1 work=RankSupportWork1207 { builds: 0, patches: 1, source_events: 1, demand_visits: 1, recounts: 1, conditioned_classes: 2, rendered_classes: 0, local_slice_rows1208: 1, local_interval_labels1208: 1, local_postings1208: 1, local_map_changes1208: 0, fiber_groups1209: 3, fiber_slice_rows1209: 2, fiber_bin_rows1209: 0, fiber_guard_rows1209: 5 } persistent_requested=59688 metadata_requested=1430786 native_requested=5520`
- `CONT1207_RANK_ROLLING_N4096 local=false mode=0 n=4096 attempts=3 initial=RankSupportWork1207 { builds: 1, patches: 0, source_events: 0, demand_visits: 0, recounts: 4096, conditioned_classes: 10241, rendered_classes: 2052, local_slice_rows1208: 4097, local_interval_labels1208: 0, local_postings1208: 0, local_map_changes1208: 2052, fiber_groups1209: 0, fiber_slice_rows1209: 4105, fiber_bin_rows1209: 10, fiber_guard_rows1209: 4108 } PASS`

## Instrumented B Directory phase probe

CFMD_ALLOC_PHASES=1 using the same scoped B executable; existing allocator phase instrumentation, inclusive wall times (nested phases must not be added as exclusive costs), concurrent tests possible, logging overhead. No independent function-level instruction profile or Global accounting. Exit 0.

| Phase | Calls | Inclusive ms | Max ms |
|---|---:|---:|---:|
| tree1181_signed_census | 22 | 6351.520 | 402.354 |
| tree1183_axis_rank | 8 | 6360.729 | 1503.426 |
| tree1180_fiber_cohorts | 176 | 133.234 | 30.383 |
| payload1131_tree_quotient | 22 | 6490.118 | 407.255 |
| prepare1060_materialize | 11 | 7846.635 | 894.285 |
| prepare1060_finite_effect | 11 | 1.303 | 0.167 |
| prepare1060_finite_semantic | 11 | 1.744 | 0.293 |
| prepare1060_finite_physical | 11 | 48.141 | 21.221 |
| prepare1060_index_history | 11 | 0.483 | 0.067 |
| prepare1060_vmf | 11 | 0.103 | 0.012 |
| migration1090_publication_ticket | 3 | 3.287 | 2.702 |

- `CONT1211_PHASE local=false mode=0 tx=2607020 commit_ms=1601.621 verify_ms=2330.088`
- `CONT1211_PHASE local=false mode=0 tx=2607031 commit_ms=1281.161 verify_ms=6488.773`
- `CONT1211_PHASE local=false mode=0 tx=2607032 commit_ms=1310.804 verify_ms=3358.481`
- `CONT1211_PHASE local=false mode=0 tx=2607033 commit_ms=1207.894 verify_ms=4417.427`
- `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 70.78s`
- `WALL=70.78 CPU=59.98 RSS=128412`

## Admission and unresolved closure

- Exact bounded bucket schedule stays unchanged; retained-selector contraction may require disjoint conditioning, and the final vector is alphabet-sized. This does not prove a cumulative allocation bound, uniform restricted-schedule admission, or output-sensitive arbitrary graph work. Operation-local message indexing is proportional to varying-column widths and support sizes. Cross-revision selective elimination-message updates are not implemented. Reverse membership adds initial storage and can amplify construction, so compare on actual skew and many output columns.
- Constant-gap seek does not solve general wide correlated intersections. Stable interval covers for large unbound fibers, bilateral/shared exact and non-equivalent gate Rank remain open. Witness/TopK, Anti/Difference/Reduction high fanout and restricted-schedule admission, dictionary/history pruning, raw_last_varying, nonstructural keyless quotient, aggregate scratch including Global remain open.
- No promotion of ZDM #14; then #15 mixed/object/inverse/cascade groups and cumulative credit/FIFO parking; #16 integrated crash recertification; #17 bounded writer pause/progress. All original acceptance retained. No unrelated H expansion.

## Source scope

- Changed `crates/kernel-plan/src/runtime_impl/causal_graph_rank1132.rs`
- Changed `crates/kernel-plan/src/runtime_impl/causal_tree_rank1131.rs`
- Packaging adds this REPORT and one outgoing NEXT_AGENT, prepends PASS653_START_HERE, and regenerates source SHA256 manifest.
