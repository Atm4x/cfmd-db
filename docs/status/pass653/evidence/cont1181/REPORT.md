# CONT1181 — signed-section support census, ZDM #14

Canonical input CONT1180 SHA256 checked exit 0. First observed UTC 2026-11-30T18:34:15+00:00, evidence cutoff 2026-11-30T18:54:22.900102+00:00, elapsed 0:20:07.900102. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked, workspace check jobs 2, test builds jobs 1 (4 GiB cgroup memory, prior OOM), test debug 0, codegen units 256, incremental disabled. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Cutover

Reproduced exact original N4096 on unchanged CONT1180: 99.95s, exit 0. This is the same workload with 68.7B input logical occurrences, 4096 projected classes, 16 intersection in Difference, 65536 signed positive births. It is not a SQLite benchmark. A replaces `summarize_run` and its per-left signature cache with `census1181`: compute full per-key source mass once, subtract only common source/opposite supports, contract fully identical signature rectangle once, distribute per-fiber FIFO debt using prefix event ledgers over sorted local postings. Fully canceled prefixes require one start/end event per posting rather than a physical scan per fiber. The remainder is charged to exactly one physical occurrence. Singleton certificate is based on equality of exact candidate survivor mass with complete run mass; no assumption from matching digest. A new 12359-case debt posting oracle exercises holes, heterogeneous/zero weights, exact boundaries, excess debt, and cohort multiplicity. New N4096 rectangle has 65^3 logical classes and 68.7B logical tuples; one changed class, 16,777,216 surviving births, exact first/last coordinates and negative empty. B adds compiled per-cohort local sparse factors and per-variable indexes; fixed local variables use exact lookup; only residual factors require elimination. Sampled remote libunwind A stack still `TreeRank::visit_debt1181 -> EqualityGraph::count`; B stack still `count_census1181 -> eliminate -> SparseFactor::multiply`. Both A/B completed original N4096 but did not solve main cost (102.37/98.40s respectively, separate instrumented runs). C adds `CensusBoundary1181`: per left semantic group, partition single shared-cohort static factors from dynamic cohort factors, eliminate variables absent from all dynamic scopes once, retain any unresolved residual factor. Preparation limits each intermediate factor to 1+sum local compiled support rows; no global factor limit raise or dense class owner. Existing exact residual elimination still has its original complexity limitations; preparation is not a universal bound. C preserves exact conditional factor semantics; prepared-subset oracle now compares independent explicit enumeration with both compiled and static-boundary count. C has 22 prepared static variable eliminations on the original N4096 signed section. Both source and opposite prepared factors are scratch only; no extra persistent owner, wire-format change, SQL fallback, compatibility layer, unrelated Legacy/vendor edits. Two production/test-containing Rust modules changed: causal_tree_rank1131.rs and causal_graph_rank1132.rs. Histogram still uses its existing conditional cohort enumeration; general dense crossing and touched-key work bound remain open.

## Explicit unresolved verification

Directory SIGKILL filter exit 101: `killpoint timeout` after 60s in concurrent run, not a proven semantic recovery failure; actual cause not independently isolated. Do not mark the crash matrix complete. SingleFile profiles and remaining migration regressions only count printed PASS cases or completed exit 0. No timeout or production guard changed. Retest isolated next CONT.

## Measurements

All instrumented phase values below are actual completed log lines. A/B were diagnostic candidates; C is final source. C ran concurrently with cargo check, oracle and crash/migration tests. No controlled ABBA or SQLite comparison. Requested bytes are cumulative allocator requests, not RSS. Static plan reduces allocation work, but still enumerates 4096 shared class combinations in original N4096. The early A/B tests are not additional canonical evidence.


### base1181: exit 0
```text
test tests::cont1179_shared_rank_runtime_n4096 ... CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 0.866s
CONT1180_PHASE initial_group 0.876s
CONT1180_PHASE create 0.876s
CONT1180_PHASE checkpoint 1.107s
CONT1180_PHASE authority 1.713s
CONT1180_PHASE issue 1.778s
CONT1180_PHASE commit 25.912s
CONT1180_PHASE signed_mass 48.946s
CONT1180_PHASE range_address 48.946s
CONT1180_PHASE pinned_stats 49.160s
CONT1180_PHASE current_stats 49.167s
CONT1180_PHASE cold_open 49.182s
CONT1180_PHASE cold_verify 74.226s
CONT1180_PHASE cold_checkpoint 74.235s
CONT1180_PHASE compact 86.578s
CONT1180_PHASE reopen 86.585s
CONT1180_PHASE reopen_verify 99.820s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=865.874 commit_ms=23033.678 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 99.95s
	User time (seconds): 99.48
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:40.01
	Maximum resident set size (kbytes): 105836
```

### probe1181-cont1179_shared_rank_runtime_n4096: exit 0
```text
CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 1.027s
CONT1180_PHASE initial_group 1.033s
CONT1180_PHASE create 1.033s
CONT1180_PHASE checkpoint 1.296s
CONT1180_PHASE authority 1.913s
CONT1180_PHASE issue 1.987s
CONT1180_PHASE commit 28.866s
CONT1180_PHASE signed_mass 53.497s
CONT1180_PHASE range_address 53.497s
CONT1180_PHASE pinned_stats 53.712s
CONT1180_PHASE current_stats 53.719s
CONT1180_PHASE cold_open 53.734s
CONT1180_PHASE cold_verify 77.371s
CONT1180_PHASE cold_checkpoint 77.379s
CONT1180_PHASE compact 89.545s
CONT1180_PHASE reopen 89.551s
CONT1180_PHASE reopen_verify 102.324s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=1026.544 commit_ms=24630.166 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 102.37s
	User time (seconds): 101.93
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:42.39
	Maximum resident set size (kbytes): 111524
CONT1181_CENSUS groups=1 shared=4096 unchanged=0 source_counts=4096 opposite_counts=4096 boundary_keys=4097 events=4096 runs=1 singleton=1
CONT1181_CENSUS groups=1 shared=4096 unchanged=0 source_counts=4096 opposite_counts=4096 boundary_keys=4097 events=4096 runs=0 singleton=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=13528900519 alloc=4149 grow=6 shrink=0 free=4147 requested=83992 adopted=0 live_before=16138584 live_after=16138912 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=13528900519 alloc=11961856 grow=663552 shrink=0 free=11961856 requested=623964160 adopted=0 live_before=0 live_after=0 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=12864317937 alloc=4147 grow=6 shrink=0 free=4147 requested=83664 adopted=0 live_before=16151080 live_after=16151080 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=12864317937 alloc=11961856 grow=663552 shrink=0 free=11961856 requested=623964160 adopted=0 live_before=0 live_after=0 peak_absolute=262144 failures=0
```

### probeB1181-cont1179_shared_rank_runtime_n4096: exit 0
```text
CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 0.935s
CONT1180_PHASE initial_group 0.941s
CONT1180_PHASE create 0.941s
CONT1180_PHASE checkpoint 1.155s
CONT1180_PHASE authority 1.635s
CONT1180_PHASE issue 1.694s
CONT1180_PHASE commit 25.372s
CONT1180_PHASE signed_mass 49.835s
CONT1180_PHASE range_address 49.835s
CONT1180_PHASE pinned_stats 50.041s
CONT1180_PHASE current_stats 50.048s
CONT1180_PHASE cold_open 50.063s
CONT1180_PHASE cold_verify 73.740s
CONT1180_PHASE cold_checkpoint 73.748s
CONT1180_PHASE compact 85.317s
CONT1180_PHASE reopen 85.322s
CONT1180_PHASE reopen_verify 98.365s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=934.794 commit_ms=24463.673 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 98.40s
	User time (seconds): 97.84
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:38.41
	Maximum resident set size (kbytes): 115048
CONT1181_CENSUS groups=1 shared=4096 unchanged=0 source_counts=4096 opposite_counts=4096 boundary_keys=4097 events=4096 runs=1 singleton=1
CONT1181_CENSUS groups=1 shared=4096 unchanged=0 source_counts=4096 opposite_counts=4096 boundary_keys=4097 events=4096 runs=0 singleton=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=11611658248 alloc=4466 grow=6 shrink=0 free=4464 requested=272088 adopted=0 live_before=16138584 live_after=16138912 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=11611658248 alloc=11947736 grow=638976 shrink=0 free=11947736 requested=619871040 adopted=0 live_before=0 live_after=0 peak_absolute=262144 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=11719203349 alloc=4463 grow=6 shrink=0 free=4463 requested=271632 adopted=0 live_before=16151080 live_after=16151080 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=11719203349 alloc=11947736 grow=638976 shrink=0 free=11947736 requested=619871040 adopted=0 live_before=0 live_after=0 peak_absolute=262144 failures=0
```

### probeC1181-cont1179_shared_rank_runtime_n4096: exit 0
```text
CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 1.478s
CONT1180_PHASE initial_group 1.483s
CONT1180_PHASE create 1.484s
CONT1180_PHASE checkpoint 1.737s
CONT1180_PHASE authority 2.400s
CONT1180_PHASE issue 2.630s
CONT1180_PHASE commit 23.724s
CONT1180_PHASE signed_mass 38.181s
CONT1180_PHASE range_address 38.181s
CONT1180_PHASE pinned_stats 38.531s
CONT1180_PHASE current_stats 38.540s
CONT1180_PHASE cold_open 38.584s
CONT1180_PHASE cold_verify 63.924s
CONT1180_PHASE cold_checkpoint 63.932s
CONT1180_PHASE compact 71.850s
CONT1180_PHASE reopen 71.877s
CONT1180_PHASE reopen_verify 81.903s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=1477.420 commit_ms=14456.186 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 82.00s
	User time (seconds): 50.44
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:22.01
	Maximum resident set size (kbytes): 114244
CONT1181_CENSUS groups=1 shared=4096 unchanged=0 source_counts=4096 opposite_counts=4096 boundary_keys=4097 events=4096 static_eliminated=22 runs=1 singleton=1
CONT1181_CENSUS groups=1 shared=4096 unchanged=0 source_counts=4096 opposite_counts=4096 boundary_keys=4097 events=4096 static_eliminated=22 runs=0 singleton=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=13211498883 alloc=4520 grow=6 shrink=0 free=4518 requested=743544 adopted=0 live_before=16138584 live_after=16138912 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=13211498883 alloc=5147192 grow=119590 shrink=0 free=5147192 requested=278751120 adopted=0 live_before=0 live_after=0 peak_absolute=299008 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=native elapsed_ns=7426983691 alloc=4517 grow=6 shrink=0 free=4517 requested=743088 adopted=0 live_before=16151080 live_after=16151080 peak_absolute=19473168 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1181_signed_census domain=metadata elapsed_ns=7426983691 alloc=5147192 grow=119590 shrink=0 free=5147192 requested=278751120 adopted=0 live_before=0 live_after=0 peak_absolute=299008 failures=0
```

## Exact observed exits (candidate-specific)

- `a1181-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 3.95s
- `a1181-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 2.07s
- `a1181-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.03s
- `a1181-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.17s
- `a1181-cont1181_unchanged_rectangle_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.04s
- `b1181-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 3.17s
- `b1181-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 1.79s
- `b1181-cont1141_prepared_subset_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.17s
- `b1181-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.01s
- `b1181-cont1179_shared_rank_migration_matrix` exit not completed at cutoff — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 122.22s
- `b1181-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.04s
- `b1181-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.22s
- `b1181-cont1181_unchanged_rectangle_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.04s
- `build1181a` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 44s
- `build1181b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 37s
- `build1181c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 42s
- `c1181-cont1131_tree_large_uniform_weighted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.05s
- `c1181-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 9.20s
- `c1181-cont1132_graph_overflow_and_empty_cycle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.01s
- `c1181-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 4.88s
- `c1181-cont1141_prepared_subset_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 1.07s
- `c1181-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.05s
- `c1181-cont1179_shared_rank_crash_matrix_directory` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 60.06s
- `c1181-cont1179_shared_rank_crash_matrix_encrypted` exit not completed at cutoff — no completed summary
- `c1181-cont1179_shared_rank_crash_matrix_single_file` exit not completed at cutoff — no completed summary
- `c1181-cont1179_shared_rank_migration_matrix` exit not completed at cutoff — no completed summary
- `c1181-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.09s
- `c1181-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.38s
- `c1181-cont1181_unchanged_rectangle_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1601 filtered out; finished in 0.20s
- `check1181a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 37.24s
- `check1181b` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.96s
- `check1181c` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 16s

## Selected canonical case evidence
```text
[c1181-cont1131_tree_large_uniform_weighted] exit 0
test runtime_impl::cont1131_tree_oracle::cont1131_tree_large_uniform_weighted ... CONT1131_TREE_UNIFORM mass=34359738368 ranges=2048 weighted=1
[c1181-cont1131_tree_signed_fifo_oracle] exit 0
test runtime_impl::cont1131_tree_oracle::cont1131_tree_signed_fifo_oracle ... TREE_GRAPH_ORACLE cyclic=false transitions=3240 signed_sections=6480 PASS
[c1181-cont1132_graph_overflow_and_empty_cycle] exit 0
[c1181-cont1132_graph_signed_fifo_oracle] exit 0
test runtime_impl::cont1131_tree_oracle::cont1132_graph_signed_fifo_oracle ... TREE_GRAPH_ORACLE cyclic=true transitions=3240 signed_sections=6480 PASS
[c1181-cont1141_prepared_subset_oracle] exit 0
test runtime_impl::cont1141_prepared_subset_oracle ... CONT1141_PREPARED_ORACLE checked=9600 fixed=2722 feasible=5043
[c1181-cont1179_exact_wide_rank_and_support_budget] exit 0
test runtime_impl::cont1179_exact_wide_rank_and_support_budget ... CONT1179_RANK_WIDE left=2^72 right=2^71 cutoff=2048/0/0/0/0/0 dense_support=4096 rejected PASS
[c1181-cont1179_shared_rank_crash_matrix_directory] exit 101
[c1181-cont1179_shared_rank_crash_matrix_encrypted] exit not completed at cutoff
CONT1179_SHARED_RANK_CRASH mode=2 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=before_prepare PASS
[c1181-cont1179_shared_rank_crash_matrix_single_file] exit not completed at cutoff
CONT1179_SHARED_RANK_CRASH mode=1 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=before_prepare PASS
[c1181-cont1179_shared_rank_migration_matrix] exit not completed at cutoff
test tests::cont1179_shared_rank_migration_matrix ... CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS
[c1181-cont1180_multifiber_rank_n4096] exit 0
test runtime_impl::cont1131_tree_oracle::cont1180_multifiber_rank_n4096 ... CONT1180_MULTIFIBER N4096 mass=8388608 classes=256 checks=10 ms=54.309 PASS
[c1181-cont1181_debt_posting_oracle] exit 0
test runtime_impl::cont1131_tree_oracle::cont1181_debt_posting_oracle ... CONT1181_DEBT_POSTING cases=12359 PASS
[c1181-cont1181_unchanged_rectangle_n4096] exit 0
test runtime_impl::cont1131_tree_oracle::cont1181_unchanged_rectangle_n4096 ... CONT1181_RECTANGLE N4096 input=68719476736 classes=65^3 surviving=16777216 census_ms=0.644 PASS
```

Only explicit exit 0 filters and actually printed case PASS count. Any unfinished regression/crash is not certified. Full workspace test suite not run. Continue #14 before other gates.
