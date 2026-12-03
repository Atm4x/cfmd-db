# CONT1184 — zero-width and degenerate rank, ZDM #14

Canonical input CONT1183; verified 5133 files against SHA256. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked, check jobs 2, test jobs 1, test debug 0, codegen units 256, incremental off. First observed UTC 2026-11-30T19:53:17+00:00, evidence cutoff 2026-11-30T20:13:53.832485+00:00, elapsed 0:20:36.832485. Excludes final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.
## Active cutover

Five production Rust modules and one test module changed. `causal_graph_rank1132.rs`: direct `CensusCofactor1182::from_sparse1184` consumes sparse factors and projects hidden real variables once under the original local-support factor cap. Removes preparation of unused posting indexes in the rank histogram path. `causal_tree_rank1131.rs`: directed messages re-rooted at current histogram axis for acyclic equality graphs; unchanged shared rectangle contracts once and subtracts only shared physical positions; singleton suffix selector domains have no branching, calculate exact old mass, disjoint before-prefix terms, within vector, and multiplicity-weighted prefix postings. General support-aware conditional traversal remains, no Cartesian fallback. Shared rectangle cancellation requires exact equality of every local old/current key table, not just mass. Source-only classes remain in baseline. New independent tree/cyclic histogram oracle compares every cell in two- and three-axis physical prefixes for shared rectangle and singleton partial debt (1064 cells, including unequal key distributions and source-only groups). No universal scratch or arbitrary work bound.

`structural_product1134.rs`: zero-width Bag project and union admitted as native compound graphs, zero-width direct/composed Difference routed through the existing rank cut with one empty tuple class. Zero-width FirstWitness uses existing reduction/quotient owner, preserving real B1 physical aliases; absent input does not fabricate a witness. `causal_rank_difference1136.rs`: one empty tuple rank candidate including empty right support. `causal_checkpoint416.rs`: structural zero-width union shape admission, unchanged encoding and independent reconstruction. `PromoteToBag(Bag)` marks the existing structural producer as valid, including nested identity promotion; no new persistent owner or format. `cont1170_hidden_witness.rs`: expand 14 to 27 roots (A unchanged, B 24, C 27). New 13 roots cover four zero-width first witnesses (scan/tree/union/empty), tree project, union, direct and compound difference, empty opposite, nested witness over difference, plain Bag Scan/Union promotion and repeated promotion. Exact finite evaluator, independent coordinates, signed ranges, weighted delta, retained FIFO, concurrent migration/three attempts, cold open and compaction; crash matrix compares independent original/target coordinate oracles. No claim for physical tables with zero columns; the Scan guard remains. No old-format adapters, no factor-limit increase, no Legacy/vendor changes, no SQL fallback. Existing active producer distinction preserved.

## Verification scope

A: rank performance only, 10 targeted filters exit 0. B: zero-width plus expanded 24-root migration matrix 3/3 exit 0. C is canonical, adds identity Bag promotion and independent degenerate histogram oracle. All three builds/checks passed. Only C and ABBA C results certify final source; A/B evidence explicitly scoped. Final production sources unchanged after C build. Full workspace test suite and SQLite comparison not run. Extra final `cont1139_structural_one` repeat was interrupted by SIGTERM at evidence cutoff after 15.74s wall (no completed test result or captured process exit; A version passed); no final PASS credited. Extra `cont1170_hidden_witness_runtime_n4096` was not started.
Canonical completed nonempty target filters: 25/25 recorded exits; witness SIGKILL 15/15, shared-rank SIGKILL 15/15, only actually observed PASS markers. Any incomplete/nonzero runs below are not accepted.

## Exact exits
- `check1184` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.60s
- `check1184b` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 57.29s
- `check1184c` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 02s
- `build1184` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 36s
- `build1184b` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 28s
- `build1184c` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 23s
- `a1184-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 3.18s
- `a1184-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 1.98s
- `a1184-cont1139_structural_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 32.51s
- `a1184-cont1141_nested_negative_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.65s
- `a1184-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 7.60s
- `a1184-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.03s
- `a1184-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.12s
- `a1184-cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.44s
- `a1184-cont1183_bilateral_diagonal_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.72s
- `a1184-cont1183_multikey_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 4.23s
- `b1184-witness` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 12.00s
- `c1184-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 4.43s
- `c1184-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 3.16s
- `c1184-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 2.26s
- `c1184-cont1138_bilateral_signature_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 1.20s
- `c1184-cont1139_lookup_quotient_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 0.40s
- `c1184-cont1170_hidden_witness_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 46.79s
- `c1184-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 13.27s
- `c1184-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 29.09s
- `c1184-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 3.10s
- `c1184-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 5.81s
- `c1184-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 0.01s
- `c1184-cont1179_shared_rank_crash_matrix_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 186.98s
- `c1184-cont1179_shared_rank_crash_matrix_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 186.29s
- `c1184-cont1179_shared_rank_crash_matrix_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 187.27s
- `c1184-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 99.67s
- `c1184-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 7.74s
- `c1184-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 0.02s
- `c1184-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 0.12s
- `c1184-cont1182_cohort_boundary_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 0.06s
- `c1184-cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 0.45s
- `c1184-cont1183_bilateral_diagonal_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 0.62s
- `c1184-cont1183_multikey_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 5.42s
- `c1184-cont1184_histogram_degenerate_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 0.01s
- `c1184-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1597 filtered out; finished in 33.70s
- `c1184-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 39.68s
- `abba1184-large-1-A` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 8.06s
- `abba1184-large-2-C` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 7.47s
- `abba1184-large-3-C` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 8.01s
- `abba1184-large-4-A` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 7.35s
- `abba1184-small-1-A` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 6.20s
- `abba1184-small-2-C` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 3.08s
- `abba1184-small-3-C` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1606 filtered out; finished in 3.48s
- `abba1184-small-4-A` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 5.62s

## Selected canonical evidence

```text
test tests::cont1121_factor_set_migration_lease ... CONT1120_FORGED_COUNT mode=0 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=0 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=1 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=1 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=32 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=false factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=3 staged=false paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=32 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1120_FORGED_COUNT mode=2 staged=true factor_and_anti_rejected PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=2 n=3 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1
CONT1170_WITNESS_CRASH mode=0 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=0 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=0 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=0 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=0 point=after_commit PASS
CONT1170_WITNESS_CRASH mode=1 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=1 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=1 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=1 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=1 point=after_commit PASS
CONT1170_WITNESS_CRASH mode=2 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=2 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=2 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=2 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=2 point=after_commit PASS
test tests::cont1170_hidden_witness_migration_matrix ... CONT1170_WITNESS mode=0 attempts=3 PASS
CONT1170_WITNESS mode=1 attempts=3 PASS
CONT1170_WITNESS mode=2 attempts=3 PASS
test tests::cont1171_reduction_migration_matrix ... CONT1171_REDUCTION mode=0 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS
test tests::cont1177_physical_set_migration_matrix ... CONT1177_PHYSICAL_SET mode=0 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=1 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=2 roots=22 attempts=3 PASS
test tests::cont1178_top_k_migration_matrix ... CONT1178_TOP_K mode=0 roots=23 attempts=3 PASS
CONT1178_TOP_K mode=1 roots=23 attempts=3 PASS
CONT1178_TOP_K mode=2 roots=23 attempts=3 PASS
test runtime_impl::cont1179_exact_wide_rank_and_support_budget ... CONT1179_RANK_WIDE left=2^72 right=2^71 cutoff=2048/0/0/0/0/0 dense_support=4096 rejected PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=before_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=after_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=after_commit PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=before_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=after_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=after_commit PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=before_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=after_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=after_commit PASS
test tests::cont1179_shared_rank_migration_matrix ... CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=2 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=772.542 commit_ms=622.935 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test runtime_impl::cont1131_tree_oracle::cont1180_multifiber_rank_n4096 ... CONT1180_MULTIFIBER N4096 mass=8388608 classes=256 checks=10 ms=12.470 PASS
test runtime_impl::cont1131_tree_oracle::cont1181_debt_posting_oracle ... CONT1181_DEBT_POSTING cases=12359 PASS
test runtime_impl::cont1182_cohort_boundary_oracle ... CONT1182_BOUNDARY_ORACLE checked=3600 projected=300 residual=0 PASS
test runtime_impl::cont1131_tree_oracle::cont1182_sparse_cohort_n4096 ... CONT1182_SPARSE_COHORT n=32 potential=256 represented=16 states=33 choices=32 leaves=16 surviving=32 ms=130.977 PASS
CONT1182_SPARSE_COHORT n=4096 potential=4194304 represented=2048 states=4097 choices=4096 leaves=2048 surviving=4096 ms=226.161 PASS
test runtime_impl::cont1183_bilateral_diagonal_n4096 ... CONT1183_BILATERAL_DIAGONAL n=4096 repeats=1 potential=16777216 choices=8192 leaves=4096 checked=4096 ms=292.426 PASS
CONT1183_BILATERAL_DIAGONAL n=4096 repeats=2 potential=4194304 choices=4096 leaves=2048 checked=8192 ms=320.190 PASS
test runtime_impl::cont1131_tree_oracle::cont1183_multikey_sparse_n4096 ... CONT1183_MULTIKEY n=32 potential=256 represented=16 states=33 choices=32 leaves=16 surviving=256 ms=1082.101 PASS
CONT1183_MULTIKEY n=4096 potential=4194304 represented=2048 states=4097 choices=4096 leaves=2048 surviving=4194304 ms=4201.631 PASS
test runtime_impl::cont1131_tree_oracle::cont1184_histogram_degenerate_oracle ... CONT1184_HISTOGRAM_DEGENERATE cells=1064 PASS
```

## Isolated ABBA small

| Run | Wall s | CPU user+sys s | peak RSS KiB | build ms | commit ms |
|---|---:|---:|---:|---:|---:|
| abba1184-small-1-A | 6.230 | 6.160 | 38292.000 | 0.000 | 0.000 |
| abba1184-small-2-C | 3.090 | 3.080 | 45020.000 | 0.000 | 0.000 |
| abba1184-small-3-C | 3.490 | 3.470 | 44708.000 | 0.000 | 0.000 |
| abba1184-small-4-A | 5.650 | 5.630 | 38508.000 | 0.000 | 0.000 |

A median: 5.940, 5.895, 38400.000, 0.000, 0.000.

C median: 3.290, 3.275, 44864.000, 0.000, 0.000.

## Isolated ABBA large

| Run | Wall s | CPU user+sys s | peak RSS KiB | build ms | commit ms |
|---|---:|---:|---:|---:|---:|
| abba1184-large-1-A | 8.070 | 8.000 | 111124.000 | 960.700 | 750.438 |
| abba1184-large-2-C | 7.470 | 7.410 | 114792.000 | 702.151 | 625.585 |
| abba1184-large-3-C | 8.010 | 7.930 | 115376.000 | 858.587 | 762.398 |
| abba1184-large-4-A | 7.360 | 7.290 | 111188.000 | 840.918 | 565.862 |

A median: 7.715, 7.645, 111156.000, 900.809, 658.150.

C median: 7.740, 7.670, 115084.000, 780.369, 693.992.

A is immutable CONT1183 final binary, C is immutable CONT1184 final binary. No other compilation or tests during ABBA. Small finite oracle median wall 5.94 -> 3.29 s (1.81x), CPU 5.895 -> 3.275 s; current peak RSS 38400 -> 44864 KiB (+16.8%). Large N4096 full scenario 7.715 -> 7.740 s (essentially unchanged), build 900.809 -> 780.369 ms, commit 658.150 -> 693.992 ms (+5.4%), peak RSS 111156 -> 115084 KiB (+3.5%). Small baseline differs from previous cycle's 5.13s; contemporaneous ABBA used. Four samples per workload, not statistical proof. No SQLite comparison, no universal allocator work bound.

## Remaining acceptance

Original diagnostic #14 open: physical zero-column scan, remaining direct zero-width typed Set forms, general ordering predicate (FilterOrderConst compiler is restricted to exact equivalence/canonical scalar order, unlike TopK's compiled pinned ordering), remaining valid schema/type/revision combinations and dense crossing, acyclic multi-key cohort path, actual touched-key work/output and aggregate scratch bounds. Do not equate wider grammar or reduced scratch preparation with universal incremental complexity. #15 mixed/object/inverse/cascade groups and cumulative credit/FIFO parking; #16 integrated crash recovery; #17 bounded writer pause/progress. All original criteria retained.
