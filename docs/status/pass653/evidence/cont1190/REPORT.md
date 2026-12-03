# CONT1190 — stable weighted rank cursors and bulk construction

Canonical input CONT1189. Rust 1.100.0 offline locked; jobs 2 checks, jobs 1 test; test debug 0, codegen-units 256, incremental off. Input source manifest verified. First observed UTC 2026-11-30T22:57:54+00:00, pre-packaging UTC 2026-11-30T23:17:12.022369+00:00, elapsed 0:19:18.022369. Excludes final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

Baseline rerun CONT1189 typed ordering N4096 69.33s PASS; live stack `/tmp/stack1190.log` located repeated primary rank conversion in `PayloadPositionView1189::iter` called from `TreeRank1131::histogram1180` and `qualified_coordinate_at1133`. A replaces dense histogram with operation-local `TreeAxisRank1190`: weighted stable posting intervals, sparse FIFO debt events, weighted prefix count and select; dense expansion only in tests. No repeated conversion of the whole axis to numeric positions for each coordinate. B uses consumed `PayloadRoleBuilder1190` for active initial/cold/derived construction, shared projected posting roots or one sorted bulk stream, direct row cursors for encoding; no extra persistent owner. C uses `PersistentOrdMap::rank_cursor1190` (adjacent advance, one rank-computing seek for gaps and nonmonotone calls), direct stable label boundaries for signed census, and direct label comparisons for group lookup. Numeric rank still computed at public boundaries. No serialized local labels or format changes. Seven active Rust files changed (`kernel-persistent/src/ordered.rs`, `kernel-plan/src/runtime_impl/causal_{payload_product1130,tree_rank1131,structural_product1134,reduction1171,rank_difference1136,aligned_bilateral1145}.rs`). No legacy/vendor changes, backwards-compatibility shims, SQL fallback or factor-limit increases.

## Independent oracles

Weighted span oracle 16,243 checks, 4096 exact selections from a single span. Bulk oracle n4096 934 append pages versus 445 bulk pages, 7080 projected-role checks against independent rebuild including 90 local edits, exact cold encoding, same-label replacement, disappearance, pinned old snapshot. C persistent rank cursor oracle 5064 checks, 4096-entry tree with 200 edits, sequential, sparse, reverse, missing keys and pinned old root. These tests are scoped correctness evidence, not universal touched-work guarantees.

## Performance — N4096

Single runs (some concurrent with other test/build work); not controlled comparisons unless identified below. CONT1189 prior shared rank controlled median 14.020s. Baseline typed rerun 69.33s. A typed 7.91s, shared 13.89s. B typed 4.62s and shared 7.48s. C metrics below. Full scenario includes signed ranges, coordinate checks, checkpoint, compaction, cold reopen. Native requested cumulative, not RSS. 

- a1190-cont1179_shared_rank_runtime_n4096 exit 0: {'build_ms': 1555.383, 'commit_ms': 689.865, 'native_requested': 4601800.0, 'wall': 13.89, 'cpu': 13.74, 'rss': 127520}
- a1190-cont1185_order_predicate_runtime_n4096 exit 0: {'build_ms': 1082.793, 'commit_ms': 16.987, 'native_requested': 3830088.0, 'wall': 7.91, 'cpu': 7.72, 'rss': 104336}
- b1190-cont1179_shared_rank_runtime_n4096 exit 0: {'build_ms': 771.859, 'commit_ms': 411.201, 'native_requested': 22997832.0, 'wall': 7.48, 'cpu': 7.29, 'rss': 115196}
- b1190-cont1185_order_predicate_runtime_n4096 exit 0: {'build_ms': 580.674, 'commit_ms': 15.798, 'native_requested': 10712008.0, 'wall': 4.62, 'cpu': 4.34, 'rss': 99672}
- c1190-cont1179_shared_rank_runtime_n4096 exit 0: {'build_ms': 717.819, 'commit_ms': 427.857, 'native_requested': 22997832.0, 'wall': 7.68, 'cpu': 7.46, 'rss': 115260}
- c1190-cont1185_order_predicate_runtime_n4096 exit 0: {'build_ms': 573.343, 'commit_ms': 14.654, 'native_requested': 10712008.0, 'wall': 4.78, 'cpu': 4.66, 'rss': 100100}

### Isolated ABBA if completed

- abba1190-A1-cont1179_shared_rank_runtime_n4096 exit 0: {'build_ms': 1615.0, 'commit_ms': 690.546, 'native_requested': 4601800.0, 'wall': 13.61, 'cpu': 13.26, 'rss': 126352}
- abba1190-A2-cont1179_shared_rank_runtime_n4096 exit 0: {'build_ms': 1590.945, 'commit_ms': 720.085, 'native_requested': 4601800.0, 'wall': 13.64, 'cpu': 13.44, 'rss': 126800}
- abba1190-B1-cont1179_shared_rank_runtime_n4096 exit 0: {'build_ms': 741.675, 'commit_ms': 434.588, 'native_requested': 22997832.0, 'wall': 7.0, 'cpu': 6.88, 'rss': 114916}
- abba1190-B2-cont1179_shared_rank_runtime_n4096 exit 0: {'build_ms': 706.028, 'commit_ms': 423.463, 'native_requested': 22997832.0, 'wall': 6.77, 'cpu': 6.6, 'rss': 115304}
- A median: {'build_ms': 1602.9724999999999, 'commit_ms': 705.3155, 'native_requested': 4601800.0, 'wall': 13.625, 'cpu': 13.35, 'rss': 126576.0}
- B median: {'build_ms': 723.8515, 'commit_ms': 429.0255, 'native_requested': 22997832.0, 'wall': 6.885, 'cpu': 6.74, 'rss': 115110.0}

## Exact completed exits

### a1190: 5 nonempty successes, 0 nonzero exits, 1 empty filters

- `a1190-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 3.48s | WALL=3.49 CPU=3.45 RSS=47308
- `a1190-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 2.21s | WALL=2.21 CPU=2.20 RSS=46660
- `a1190-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 13.89s | WALL=13.89 CPU=13.74 RSS=127520
- `a1190-cont1181_debt_posting` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 0.32s | WALL=0.32 CPU=0.31 RSS=34364
- `a1190-cont1184_rank_histogram` exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1626 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=11704
- `a1190-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 7.90s | WALL=7.91 CPU=7.72 RSS=104336
### b1190: 31 nonempty successes, 0 nonzero exits, 1 empty filters

- `b1190-cont1127_` exit 0 — CONT1127_PRODUCT_CRASH mode=1 point=after_commit binary=false nary=false multi=false cyclic=false PASS | CONT1127_PRODUCT_CRASH mode=2 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS | CONT1127_PRODUCT_CRASH mode=2 point=extent_staged binary=false nary=false multi=false cyclic=false PASS | CONT1127_PRODUCT_CRASH mode=2 point=before_prepare binary=false nary=false multi=false cyclic=false PASS | CONT1127_PRODUCT_CRASH mode=2 point=after_prepare binary=false nary=false multi=false cyclic=false PASS | CONT1127_PRODUCT_CRASH mode=2 point=after_commit binary=false nary=false multi=false cyclic=false PASS | test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 7.19s | WALL=7.19 CPU=6.26 RSS=83704
- `b1190-cont1128_binary_finite_history` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 1.67s | WALL=1.67 CPU=1.64 RSS=38656
- `b1190-cont1129_history_copy` exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1626 filtered out; finished in 0.65s | WALL=0.65 CPU=0.62 RSS=56264
- `b1190-cont1129_keyless_finite_history` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 3.23s | WALL=3.24 CPU=3.22 RSS=39820
- `b1190-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 3.86s | WALL=3.87 CPU=3.82 RSS=46832
- `b1190-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 2.27s | WALL=2.27 CPU=2.26 RSS=46460
- `b1190-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 8.37s | WALL=8.37 CPU=8.17 RSS=84932
- `b1190-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 22.40s | WALL=22.40 CPU=22.19 RSS=85972
- `b1190-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 2.81s | WALL=2.81 CPU=2.67 RSS=78856
- `b1190-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 4.74s | WALL=4.74 CPU=4.59 RSS=79744
- `b1190-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 63.98s | WALL=63.98 CPU=63.43 RSS=89384
- `b1190-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 7.48s | WALL=7.48 CPU=7.29 RSS=115196
- `b1190-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.19s | WALL=0.19 CPU=0.18 RSS=44832
- `b1190-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.31s | WALL=0.32 CPU=0.31 RSS=34696
- `b1190-cont1181_unchanged_rectangle_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.32s | WALL=0.32 CPU=0.30 RSS=41208
- `b1190-cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.66s | WALL=0.66 CPU=0.62 RSS=61360
- `b1190-cont1183_multikey_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 3.86s | WALL=3.86 CPU=3.74 RSS=68324
- `b1190-cont1184_histogram_degenerate_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=41180
- `b1190-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 90.97s | WALL=90.97 CPU=90.26 RSS=83828
- `b1190-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 4.61s | WALL=4.62 CPU=4.34 RSS=99672
- `b1190-cont1186_class_select_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.30s | WALL=0.30 CPU=0.29 RSS=41048
- `b1190-cont1187_order_crash_directory` exit 0 — CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_reserved PASS | CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_staged PASS | CONT1178_TOP_K_CRASH mode=0 extended_order=true point=before_prepare PASS | CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_prepare PASS | CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 141.41s | WALL=141.42 CPU=140.31 RSS=82400
- `b1190-cont1187_order_crash_encrypted` exit 0 — CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_reserved PASS | CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_staged PASS | CONT1178_TOP_K_CRASH mode=2 extended_order=true point=before_prepare PASS | CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_prepare PASS | CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 143.09s | WALL=143.10 CPU=142.05 RSS=82776
- `b1190-cont1187_order_crash_single_file` exit 0 — CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_reserved PASS | CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_staged PASS | CONT1178_TOP_K_CRASH mode=1 extended_order=true point=before_prepare PASS | CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_prepare PASS | CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 140.65s | WALL=140.67 CPU=139.95 RSS=82064
- `b1190-cont1187_zero_column_composed_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 2.74s | WALL=2.74 CPU=2.61 RSS=76812
- `b1190-cont1187_zero_column_crash_matrix` exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1628 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=11740
- `b1190-cont1188_sparse_scan_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 1.30s | WALL=1.30 CPU=1.23 RSS=82160
- `b1190-cont1189_persistent_role_oracle_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.53s | WALL=0.53 CPU=0.52 RSS=38692
- `b1190-cont1190_bulk_and_projected_patch_oracle` exit 0 — test runtime_impl::cont1190_bulk_and_projected_patch_oracle ... CONT1190_BULK n=4096 append_pages=934 bulk_pages=445 diff_checks=7080 cold=1 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.80s | WALL=0.80 CPU=0.74 RSS=40168
- `b1190-cont1190_weighted_posting_exact_oracle` exit 0 — test runtime_impl::cont1190_weighted_posting_exact_oracle ... CONT1190_WEIGHTED_SPANS checks=16243 large_n=4096 spans=1 selects=4096 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.21s | WALL=0.21 CPU=0.20 RSS=37544
- `b1190-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1618 filtered out; finished in 27.77s | WALL=27.77 CPU=24.36 RSS=79912
- `b1190-parallel_history_` exit 0 — H0017_PARTIAL_CRASH profile=2 archived=false point=1 published=false PASS | H0017_PARTIAL_CRASH profile=2 archived=false point=2 published=false PASS | H0017_PARTIAL_CRASH profile=2 archived=false point=3 published=false PASS | H0017_PARTIAL_CRASH profile=2 archived=false point=4 published=false PASS | H0017_PARTIAL_CRASH profile=2 archived=false point=5 published=true PASS | H0017_PARTIAL_CRASH profile=2 archived=false point=6 published=true PASS | test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1600 filtered out; finished in 35.56s | WALL=35.56 CPU=28.15 RSS=78556
### c1190: 18 nonempty successes, 0 nonzero exits, 0 empty filters

- `c1190-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 4.03s | WALL=4.03 CPU=3.98 RSS=46716
- `c1190-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 2.30s | WALL=2.32 CPU=2.26 RSS=41668
- `c1190-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 66.75s | WALL=66.75 CPU=66.16 RSS=89420
- `c1190-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 7.68s | WALL=7.68 CPU=7.46 RSS=115260
- `c1190-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.28s | WALL=0.31 CPU=0.28 RSS=34588
- `c1190-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 93.18s | WALL=93.19 CPU=91.75 RSS=80084
- `c1190-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 4.77s | WALL=4.78 CPU=4.66 RSS=100100
- `c1190-cont1187_order_crash_directory` exit 0 — CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_reserved PASS | CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_staged PASS | CONT1178_TOP_K_CRASH mode=0 extended_order=true point=before_prepare PASS | CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_prepare PASS | CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 145.38s | WALL=145.38 CPU=143.63 RSS=83080
- `c1190-cont1187_order_crash_encrypted` exit 0 — CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_reserved PASS | CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_staged PASS | CONT1178_TOP_K_CRASH mode=2 extended_order=true point=before_prepare PASS | CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_prepare PASS | CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 146.08s | WALL=146.08 CPU=144.60 RSS=82940
- `c1190-cont1187_order_crash_single_file` exit 0 — CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_reserved PASS | CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_staged PASS | CONT1178_TOP_K_CRASH mode=1 extended_order=true point=before_prepare PASS | CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_prepare PASS | CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 145.85s | WALL=145.85 CPU=144.23 RSS=82600
- `c1190-cont1187_zero_column_composed_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 2.42s | WALL=2.42 CPU=2.29 RSS=77440
- `c1190-cont1188_sparse_scan_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 1.39s | WALL=1.40 CPU=1.30 RSS=81332
- `c1190-cont1188_zero_column_crash_directory` exit 0 — CONT1188_ZERO_COLUMN_CRASH mode=0 point=extent_reserved PASS | CONT1188_ZERO_COLUMN_CRASH mode=0 point=extent_staged PASS | CONT1188_ZERO_COLUMN_CRASH mode=0 point=before_prepare PASS | CONT1188_ZERO_COLUMN_CRASH mode=0 point=after_prepare PASS | CONT1188_ZERO_COLUMN_CRASH mode=0 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 3.38s | WALL=3.39 CPU=2.97 RSS=75936
- `c1190-cont1188_zero_column_crash_encrypted` exit 0 — CONT1188_ZERO_COLUMN_CRASH mode=2 point=extent_reserved PASS | CONT1188_ZERO_COLUMN_CRASH mode=2 point=extent_staged PASS | CONT1188_ZERO_COLUMN_CRASH mode=2 point=before_prepare PASS | CONT1188_ZERO_COLUMN_CRASH mode=2 point=after_prepare PASS | CONT1188_ZERO_COLUMN_CRASH mode=2 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 3.40s | WALL=3.40 CPU=3.20 RSS=75648
- `c1190-cont1188_zero_column_crash_single_file` exit 0 — CONT1188_ZERO_COLUMN_CRASH mode=1 point=extent_reserved PASS | CONT1188_ZERO_COLUMN_CRASH mode=1 point=extent_staged PASS | CONT1188_ZERO_COLUMN_CRASH mode=1 point=before_prepare PASS | CONT1188_ZERO_COLUMN_CRASH mode=1 point=after_prepare PASS | CONT1188_ZERO_COLUMN_CRASH mode=1 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 3.10s | WALL=3.10 CPU=2.90 RSS=75596
- `c1190-cont1189_persistent_role_oracle_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.56s | WALL=0.56 CPU=0.54 RSS=38672
- `c1190-cont1190_bulk_and_projected_patch_oracle` exit 0 — test runtime_impl::cont1190_bulk_and_projected_patch_oracle ... CONT1190_BULK n=4096 append_pages=934 bulk_pages=445 diff_checks=7080 cold=1 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.47s | WALL=0.51 CPU=0.46 RSS=40660
- `c1190-cont1190_weighted_posting_exact_oracle` exit 0 — test runtime_impl::cont1190_weighted_posting_exact_oracle ... CONT1190_WEIGHTED_SPANS checks=16243 large_n=4096 spans=1 selects=4096 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.34s | WALL=0.34 CPU=0.33 RSS=38148
### abba1190: 4 nonempty successes, 0 nonzero exits, 0 empty filters

- `abba1190-A1-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 13.57s | WALL=13.61 CPU=13.26 RSS=126352
- `abba1190-A2-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 13.63s | WALL=13.64 CPU=13.44 RSS=126800
- `abba1190-B1-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 7.00s | WALL=7.00 CPU=6.88 RSS=114916
- `abba1190-B2-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 6.77s | WALL=6.77 CPU=6.60 RSS=115304

### Build/check exits

- `build1190a` exit 0 —     Finished `test` profile [unoptimized] target(s) in 1m 34s
- `build1190b` exit 0 —     Finished `test` profile [unoptimized] target(s) in 1m 34s
- `build1190c` exit 0 —     Finished `test` profile [unoptimized] target(s) in 2m 19s
- `check1190a` exit 0 —     Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.16s
- `check1190b-first` exit 101 — error[E0277]: the trait bound `Vec<(PayloadOrder1189, PayloadOccurrence1130), NativeAllocation>: Default` is not satisfied
- `check1190b` exit 0 —     Finished `dev` profile [unoptimized + debuginfo] target(s) in 28.67s
- `check1190c` exit 0 —     Finished `dev` profile [unoptimized + debuginfo] target(s) in 57.40s
- `persistent1190` exit 0 —     Finished `test` profile [unoptimized] target(s) in 3.84s | test ordered::cont1190_rank_cursor_exact ... CONT1190_RANK_CURSOR checks=5064 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 73 filtered out; finished in 0.00s

## Residuals and limitations

C is the canonical source. B and A results are separately attributed, not final-code evidence. Empty filters do not count as successes. B initial check failed because allocator Vec lacked derived Default; fixed manually. `TreeRole.all` remains a Vec and touched `TreeGroup.full` can be rebuilt; `validate_structural1134`, branch checks and full graph mass still scan. Nonstructural keyless quotient still holds positional indexes. Derived role boundaries (Reduction/Mux/Anti/rank/witness/TopK) still rebuild; need exact affected-support propagation and work accounting for rolling migration, not merely ordinary HEAD. Stable fractional label growth/rebalance open. Native allocation vectors and persistent pages are measured, but transient BTreeMap metadata uses Global; allocator-aware BTreeMap unavailable on stable Rust 1.100 (new_in experimental); aggregate scratch memory and universal output-sensitive budget not proven. No new full workspace tests or SQLite comparison. Ingress ignores remain. Preserve independent full durable import verification and all original guards.
