# CONT1182 — conditional cohort messages, ZDM #14

Canonical input CONT1181, source manifest verified 5129 files. Rust 1.100.0 (0ef1bc386 2026-11-09), offline locked, test jobs 1, codegen units 256, debug 0, incremental disabled. First observed UTC 2026-11-30T19:00:18+00:00, evidence cutoff 2026-11-30T19:19:50.332000+00:00, elapsed 0:19:32.332000. Excludes final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

Replaces `CensusBoundary1181` with `CensusBoundary1182` in `causal_graph_rank1132.rs` and uses paired `CensusCofactor1182` messages in `causal_tree_rank1131.rs`. Each multi-choice local cohort axis gets a scratch selector variable; lift local tables to that selector, then contract real equality variables jointly across selector choices. Each preparation intermediate is capped at 1 + sum compiled local support rows; failed buckets remain in the exact residual product and are reconsidered when the boundary shrinks. No increase to the existing factor-row limit or dense permanent class owner. Conditional restriction projects the remaining real variables subject to the same cap. The smallest source factor's selector support is a necessary condition; absent choices are not visited. Pair grouping compares exact source and opposite residual factors/scalars (not hashes or estimated masses), with changed flag retained. When the left semantic group has one local key, equal residual pairs have equal per-position source weight and FIFO debt, so their multiplicities can be summed before descending. Existing event postings subtract the exact aggregated debt. Singleton coordinate acceleration still requires exact equality with complete run mass and one represented class. Multi-key left groups retain exact per-cohort traversal with the new prepared boundary; actual acyclic tree producer retains its existing messages. All new data is operation-local scratch; no disk/WAL/protocol change, no compatibility layer or SQL route, no fallback to another owner, no Legacy/vendor edit.

Correctness argument: lifting adds only independent cohort labels; selecting a label recovers the original local factor. Nonnegative capped sum/product is associative/distributive, so bounded marginalization and selection commute for retained labels. A failed preparation contraction leaves the original product unchanged. Conditioned factors have exact support; skipping a choice absent from a source factor cannot remove a positive source mass. For a single left key, all its occurrences have identical conditional suffix weight. Equal paired cofactors produce identical prefix debt events; summing their multiplicity preserves exact cancellation, including partial FIFO prefix. Grouped multiplicity >1 never supplies a singleton certificate. The retained per-class solver is still used for genuinely multi-key left groups and residual factors, not a second persistent representation.

## Prior verification repaired

CONT1181 sequential-profile rerun completed Directory 5/5, both SingleFile profiles, and migration matrix all three profiles. The Directory rerun began without other tests; later baseline runs overlapped some candidate compilation. No timeout or killpoint change. Previous timeout did not recur; that does not prove its original cause.

## Final evidence

Final D binary corresponds to the two changed Rust source modules, including dynamic-boundary and sparse-cohort tests. Earlier A/B/C builds are exploratory only. A original N4096 passed in 15.98s but still visited 4096 combinations. B projected-only paired grouping passed finite oracles but did not handle the original residual boundary. C conditionally projects residuals and passed original N4096 in 9.32s, 48 leaf groups. D adds support-aware selection and single-choice handling; see exact evidence below. No candidate failure hidden.

Final crash unique points 15/15; final migration profiles 3/3; workspace all-targets cargo check 0.

### base1182-cont1179_shared_rank_migration_matrix

```text
test tests::cont1179_shared_rank_migration_matrix ... CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=2 roots=10 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 111.57s
	User time (seconds): 110.88
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:51.57
	Maximum resident set size (kbytes): 83880
```

### a1182-cont1179_shared_rank_runtime_n4096

```text
CONT1181_CENSUS groups=1 shared=4096 unchanged=0 source_counts=4096 opposite_counts=4096 boundary_keys=4097 events=4096 static_eliminated=30 runs=1 singleton=1
test tests::cont1179_shared_rank_runtime_n4096 ... CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 0.847s
CONT1180_PHASE initial_group 0.857s
CONT1180_PHASE create 0.857s
CONT1180_PHASE checkpoint 1.086s
CONT1180_PHASE authority 1.652s
CONT1180_PHASE issue 1.712s
CONT1180_PHASE commit 4.442s
CONT1180_PHASE signed_mass 7.260s
CONT1180_PHASE range_address 7.262s
CONT1180_PHASE pinned_stats 7.489s
CONT1180_PHASE current_stats 7.494s
CONT1180_PHASE cold_open 7.507s
CONT1180_PHASE cold_verify 11.238s
CONT1180_PHASE cold_checkpoint 11.247s
CONT1180_PHASE compact 13.245s
CONT1180_PHASE reopen 13.249s
CONT1180_PHASE reopen_verify 15.919s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=847.117 commit_ms=2818.454 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 15.98s
	User time (seconds): 15.65
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:15.99
	Maximum resident set size (kbytes): 114520
```

### c1182-cont1179_shared_rank_runtime_n4096

```text
CONT1181_CENSUS groups=1 shared=48 unchanged=0 source_counts=0 opposite_counts=0 boundary_keys=1 events=48 static_eliminated=32 cofactor_states=118 cofactor_choices=805 runs=1 singleton=1
test tests::cont1179_shared_rank_runtime_n4096 ... CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 0.971s
CONT1180_PHASE initial_group 0.984s
CONT1180_PHASE create 0.984s
CONT1180_PHASE checkpoint 1.265s
CONT1180_PHASE authority 1.922s
CONT1180_PHASE issue 1.984s
CONT1180_PHASE commit 3.047s
CONT1180_PHASE signed_mass 3.785s
CONT1180_PHASE range_address 3.785s
CONT1180_PHASE pinned_stats 4.112s
CONT1180_PHASE current_stats 4.122s
CONT1180_PHASE cold_open 4.142s
CONT1180_PHASE cold_verify 6.153s
CONT1180_PHASE cold_checkpoint 6.161s
CONT1180_PHASE compact 7.399s
CONT1180_PHASE reopen 7.405s
CONT1180_PHASE reopen_verify 9.263s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=971.029 commit_ms=737.684 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1602 filtered out; finished in 9.32s
	User time (seconds): 9.09
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:09.35
	Maximum resident set size (kbytes): 115100
```

### d1182-cont1179_shared_rank_runtime_n4096

```text
CONT1181_CENSUS groups=1 shared=48 unchanged=0 source_counts=0 opposite_counts=0 boundary_keys=1 events=48 static_eliminated=32 cofactor_states=118 cofactor_choices=784 cofactor_classes=4096 runs=1 singleton=1
test tests::cont1179_shared_rank_runtime_n4096 ... CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 0.710s
CONT1180_PHASE initial_group 0.717s
CONT1180_PHASE create 0.717s
CONT1180_PHASE checkpoint 1.118s
CONT1180_PHASE authority 1.907s
CONT1180_PHASE issue 2.001s
CONT1180_PHASE commit 2.802s
CONT1180_PHASE signed_mass 3.644s
CONT1180_PHASE range_address 3.647s
CONT1180_PHASE pinned_stats 4.056s
CONT1180_PHASE current_stats 4.081s
CONT1180_PHASE cold_open 4.105s
CONT1180_PHASE cold_verify 5.765s
CONT1180_PHASE cold_checkpoint 5.774s
CONT1180_PHASE compact 6.979s
CONT1180_PHASE reopen 6.985s
CONT1180_PHASE reopen_verify 8.958s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=710.357 commit_ms=842.026 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 9.01s
	User time (seconds): 8.76
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:09.02
	Maximum resident set size (kbytes): 115316
```

### d1182-cont1182_sparse_cohort_n4096

```text
CONT1181_CENSUS groups=1 shared=16 unchanged=0 source_counts=0 opposite_counts=0 boundary_keys=1 events=16 static_eliminated=2 cofactor_states=33 cofactor_choices=32 cofactor_classes=16 runs=1 singleton=0
CONT1182_SPARSE_COHORT n=32 potential=256 represented=16 states=33 choices=32 leaves=16 surviving=32 ms=52.217 PASS
CONT1182_SPARSE_COHORT n=4096 potential=4194304 represented=2048 states=4097 choices=4096 leaves=2048 surviving=4096 ms=195.687 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.35s
	User time (seconds): 0.33
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.35
	Maximum resident set size (kbytes): 61796
```

### d1182-cont1182_cohort_boundary_oracle

```text
test runtime_impl::cont1182_cohort_boundary_oracle ... CONT1182_BOUNDARY_ORACLE checked=3600 projected=300 residual=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.04s
	User time (seconds): 0.03
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.05
	Maximum resident set size (kbytes): 35272
```

### d1182-cont1131_tree_signed_fifo_oracle

```text
test runtime_impl::cont1131_tree_oracle::cont1131_tree_signed_fifo_oracle ... TREE_GRAPH_ORACLE cyclic=false transitions=3240 signed_sections=6480 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 4.10s
	User time (seconds): 4.05
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:04.10
	Maximum resident set size (kbytes): 43540
```

### d1182-cont1132_graph_signed_fifo_oracle

```text
test runtime_impl::cont1131_tree_oracle::cont1132_graph_signed_fifo_oracle ... TREE_GRAPH_ORACLE cyclic=true transitions=3240 signed_sections=6480 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 1.82s
	User time (seconds): 1.81
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:01.83
	Maximum resident set size (kbytes): 43588
```

### final1182-cont1179_shared_rank_migration_matrix

```text
test tests::cont1179_shared_rank_migration_matrix ... CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=2 roots=10 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 133.64s
	User time (seconds): 132.76
	Elapsed (wall clock) time (h:mm:ss or m:ss): 2:13.65
	Maximum resident set size (kbytes): 89588
```

### Final crash / migration cases
```text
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
CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=2 roots=10 attempts=3 PASS
```

### Exact completed test exits
- `base1182-cont1179_shared_rank_crash_matrix_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 161.79s
- `base1182-cont1179_shared_rank_crash_matrix_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 173.48s
- `base1182-cont1179_shared_rank_crash_matrix_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 175.72s
- `base1182-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 111.57s
- `d1182-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 4.10s
- `d1182-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 1.82s
- `d1182-cont1141_prepared_subset_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.37s
- `d1182-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 9.01s
- `d1182-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.04s
- `d1182-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.11s
- `d1182-cont1181_unchanged_rectangle_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.04s
- `d1182-cont1182_cohort_boundary_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.04s
- `d1182-cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.35s
- `final1182-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 4.21s
- `final1182-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 8.39s
- `final1182-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 30.06s
- `final1182-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 3.69s
- `final1182-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 5.74s
- `final1182-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.01s
- `final1182-cont1179_shared_rank_crash_matrix_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 202.96s
- `final1182-cont1179_shared_rank_crash_matrix_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 202.61s
- `final1182-cont1179_shared_rank_crash_matrix_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 202.49s
- `final1182-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 133.64s
- `extra1182-cont1168_group_lease_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 0.74s
- `extra1182-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 8.58s
- `extra1182-cont1176_set_algebra_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 4.57s
- `extra1182-cont1178_top_k_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 5.31s
- `extra1182-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1594 filtered out; finished in 33.31s
- `extra1182-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1576 filtered out; finished in 41.49s

### Build and check exits
- `build1182a` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 49s
- `build1182b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 43s
- `build1182c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 45s
- `build1182d` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 48s
- `check1182` exit 0

## Timing comparison

ABBA uses separate processes, identical workload, no concurrent tests if documented in timing driver. Times from completed logs only. Metadata requested is cumulative domain allocation, not resident memory. Native requested in workload line is initial bundle construction, not entire scenario.

- `abba1182-1-A`: wall 43.46s, user CPU 43.12s, commit 9295.305ms, RSS 110452 KiB; exit 0
- `abba1182-2-B`: wall 7.91s, user CPU 7.70s, commit 674.783ms, RSS 115188 KiB; exit 0
- `abba1182-3-B`: wall 7.40s, user CPU 7.26s, commit 608.243ms, RSS 114824 KiB; exit 0
- `abba1182-4-A`: wall 41.41s, user CPU 41.16s, commit 9292.588ms, RSS 107988 KiB; exit 0
- A medians (n=2): wall 42.435s, CPU 42.140s, commit 9293.947ms, RSS 109220.0 KiB
- B medians (n=2): wall 7.655s, CPU 7.480s, commit 641.513ms, RSS 115006.0 KiB

### alloc1182-A: exit 0
```text
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=4155631350 alloc=4520 grow=6 shrink=0 free=4518 requested=743544 adopted=0 live_before=16138584 live_after=16138912 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=4155631350 alloc=5147192 grow=119590 shrink=0 free=5147192 requested=278751120 adopted=0 live_before=0 live_after=0 peak_absolute=299008 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=4458812862 alloc=4517 grow=6 shrink=0 free=4517 requested=743088 adopted=0 live_before=16151080 live_after=16151080 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=4458812862 alloc=5147192 grow=119590 shrink=0 free=5147192 requested=278751120 adopted=0 live_before=0 live_after=0 peak_absolute=299008 failures=0
```

### alloc1182-B: exit 0
```text
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=165845322 alloc=2131 grow=1126 shrink=0 free=2129 requested=1920504 adopted=0 live_before=16138584 live_after=16138912 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=165845322 alloc=205218 grow=5996 shrink=0 free=205218 requested=10491776 adopted=0 live_before=0 live_after=0 peak_absolute=346136 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=163153373 alloc=2128 grow=1126 shrink=0 free=2128 requested=1920048 adopted=0 live_before=16151080 live_after=16151080 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=163153373 alloc=205218 grow=5996 shrink=0 free=205218 requested=10491776 adopted=0 live_before=0 live_after=0 peak_absolute=346136 failures=0
```

## Open work / limitations

Small 10-root migration matrix single-run CPU time regressed 110.88s (CONT1181) to 132.76s (CONT1182), +19.7%; wall 111.57s to 133.64s. Different concurrent environment; not ABBA and cause not isolated. Audit unnecessary preparation and per-small-group allocations before further optimization. The prior final CONT1181 instrumented first metadata census requested 278751120 bytes (same workload, separate run); compare only domain-requested bytes, not RSS.

No universal work bound. Conditional cofactor grouping is exact syntactic equivalence of residual products, not arbitrary functional-equivalence solving; dense crossing can still have distinct states and enumerate them. Per-factor preparation cap is not a global scratch-memory or CPU bound. General multi-key left group debt needs a retained left-key selector / vector boundary; histogram1180 still traverses suffix signatures for multi-class coordinate addressing. Older `causal_bilateral_difference1138::Build::visit` still enumerates the product of local and lookup representatives and constructs rank-cut class rows; next target the active producer's actual support/trie contraction (not another specialized whitelist). Remaining zero-width Bag/FirstWitness, identity PromoteToBag, typed ordering, actual incremental touched-key bound, then ZDM #15–17. Full workspace test suite and SQLite comparison not run. No claim of release readiness.
