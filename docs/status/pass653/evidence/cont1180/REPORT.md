# CONT1180 — fiber rank descent, ZDM #14

Canonical input CONT1179; SHA256 manifest checked exit 0. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked jobs 2, test debug 0, codegen units 256, incremental disabled. First observed UTC 2026-11-30T18:13:06+00:00, evidence cutoff before packaging 2026-11-30T18:33:25.283289+00:00, elapsed 0:20:19.283289. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad promotion.

## Reproduced blocker and cutover

Baseline A is CONT1179 production with test-only phase timestamps. Original N4096 unchanged. Timeout 360s exit 124; phase range_address at 47.470s, no next phase. Separate live process sampled via ptrace (400 RIP samples) and remote libunwind: `qualified_coordinate_at1133 -> PayloadSection::positions_at -> TreeRank1131::select -> rank_prepared1140 -> count_signatures -> contribution -> EqualityGraph1132::count/eliminate -> SparseFactor`. The main observed delay was signed-range coordinate address, not WAL commit. B replaces the prefix signature owner and repeated binary-search prefix census with `TreeFiberAxis1180` grouped by complete source/opposite signatures, `fiber_interval` (exact old class mass minus lexicographic prefix mass, clamped to zero), `histogram1180` (conditional axis histogram; streaming suffix cohorts), and `TreeSingleFiber1180` (census-certified single live semantic class, direct `select_class` and `class_prefix1180`). `summarize_run` collects mass and singleton information in the same visit. No materialized logical product or second persistent owner; derived rank only; no wire change, no factor row-limit raise. C adds trailing-zero rank-bound short circuit and independent 256-class N4096 oracle. C is canonical. Candidate D suffix-event aggregation was not retained: test build exit 101, rustc SIGKILL, cgroup memory.events oom_kill increment, limit 4 GiB; no D test binary. Source reverted to exact C snapshot. Old `TreePrefixAxis1147`, `rank_prepared1140`, `count_signatures` removed, not shimmed. Production file: `crates/kernel-plan/src/runtime_impl/causal_tree_rank1131.rs`; test phase markers in `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`. Existing specialized producers unchanged. No Legacy/vendor edits.

## Results and limitations

B exact original N4096: input 68,719,476,736; projected 4096, intersection 16; survivors 68,585,259,008 -> 68,585,324,544 (+65,536). Signed mass, first/last B1, old pinned snapshot, Group, cold open, checkpoint, compaction and second reopen passed. Baseline address stage >312s vs B 0.233s; baseline full timeout 360s vs B 121.45s PASS. B peak RSS 103664 KiB vs baseline 102500 KiB. Timings are phase markers of separate non-isolated runs; no ABBA or SQLite comparison. B native requested 20130712 cumulative bytes (not RSS). C multifiber: 8,388,608 surviving occurrences, 256 semantic classes, ten exact rank/coordinate checks and no singleton certificate. The mass census still enumerates complete signature-cohort combinations and repeatedly contracts at each left run, with issue/commit/replay tens of seconds. Non-single histograms still rescan local postings per cohort. Neither universal rank/crossing coverage nor bounded writer pause/touched-key work proven. Three-profile full crash recertification and full workspace test suite not completed in this CONT; only completed tests below count. No unrelated H or I expansion.

## Exact completed exits

- `1180-phase-baseline` exit 124 — no completed test summary
- `b1180-cont1131_tree_large_uniform_weighted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 0.11s
- `b1180-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 3.77s
- `b1180-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 1.73s
- `b1180-cont1137_graph_fixed_variables_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 0.13s
- `b1180-cont1141_prepared_subset_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 0.15s
- `b1180-cont1144` exit 0 — test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1592 filtered out; finished in 20.85s
- `b1180-cont1145` exit 0 — test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1590 filtered out; finished in 66.82s
- `b1180-cont1148` exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1594 filtered out; finished in 79.41s
- `b1180-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 6.94s
- `b1180-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 25.96s
- `b1180-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 8.54s
- `b1180-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 2.81s
- `b1180-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 16.92s
- `b1180-cont1179_shared_rank_crash_matrix_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 193.88s
- `b1180-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 130.89s
- `b1180-cont1180_fiber_cohort_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 0.19s
- `b1180-n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 121.45s
- `build1180a` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 21s
- `build1180b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 18s
- `build1180c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 34s
- `build1180d` exit 101 — rustc SIGKILL / OOM
- `c1180-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 4.08s
- `c1180-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 4.22s
- `c1180-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 122.18s
- `c1180-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 116.06s
- `c1180-cont1180_fiber_cohort_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 0.25s
- `c1180-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 0.06s
- `c1180-multifiber` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1599 filtered out; finished in 0.03s
- `check1180b` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 42.03s
- `check1180c` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 40.72s

## Selected executed phase/oracle evidence

```text
[1180-phase-baseline] exit=124
test tests::cont1179_shared_rank_runtime_n4096 ... CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 0.912s
CONT1180_PHASE initial_group 0.928s
CONT1180_PHASE create 0.928s
CONT1180_PHASE checkpoint 1.188s
CONT1180_PHASE authority 1.678s
CONT1180_PHASE issue 1.734s
CONT1180_PHASE commit 24.992s
CONT1180_PHASE signed_mass 47.469s
CONT1180_PHASE range_address 47.470s
	Elapsed (wall clock) time (h:mm:ss or m:ss): 6:00.00
	Maximum resident set size (kbytes): 102500
[b1180-n4096] exit=0
test tests::cont1179_shared_rank_runtime_n4096 ... CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 0.860s
CONT1180_PHASE initial_group 0.871s
CONT1180_PHASE create 0.871s
CONT1180_PHASE checkpoint 1.123s
CONT1180_PHASE authority 1.843s
CONT1180_PHASE issue 1.902s
CONT1180_PHASE commit 27.833s
CONT1180_PHASE signed_mass 56.589s
CONT1180_PHASE range_address 56.590s
CONT1180_PHASE pinned_stats 56.823s
CONT1180_PHASE current_stats 56.831s
CONT1180_PHASE cold_open 56.845s
CONT1180_PHASE cold_verify 85.686s
CONT1180_PHASE cold_checkpoint 85.695s
CONT1180_PHASE compact 102.697s
CONT1180_PHASE reopen 102.707s
CONT1180_PHASE reopen_verify 121.373s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=860.331 commit_ms=28755.662 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 2:01.45
	Maximum resident set size (kbytes): 103664
[c1180-cont1179_shared_rank_runtime_n4096] exit=0
test tests::cont1179_shared_rank_runtime_n4096 ... CONT1180_PHASE build 0.000s
CONT1180_PHASE initial_stats 0.893s
CONT1180_PHASE initial_group 0.903s
CONT1180_PHASE create 0.903s
CONT1180_PHASE checkpoint 1.201s
CONT1180_PHASE authority 1.858s
CONT1180_PHASE issue 1.969s
CONT1180_PHASE commit 32.284s
CONT1180_PHASE signed_mass 57.182s
CONT1180_PHASE range_address 57.182s
CONT1180_PHASE pinned_stats 57.440s
CONT1180_PHASE current_stats 57.454s
CONT1180_PHASE cold_open 57.493s
CONT1180_PHASE cold_verify 84.727s
CONT1180_PHASE cold_checkpoint 84.740s
CONT1180_PHASE compact 99.172s
CONT1180_PHASE reopen 99.178s
CONT1180_PHASE reopen_verify 115.993s
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=892.578 commit_ms=24897.208 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:56.10
	Maximum resident set size (kbytes): 110164
[c1180-multifiber] exit=0
test runtime_impl::cont1131_tree_oracle::cont1180_multifiber_rank_n4096 ... CONT1180_MULTIFIBER N4096 mass=8388608 classes=256 checks=10 ms=12.768 PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.03
	Maximum resident set size (kbytes): 39172
[c1180-cont1180_multifiber_rank_n4096] exit=0
test runtime_impl::cont1131_tree_oracle::cont1180_multifiber_rank_n4096 ... CONT1180_MULTIFIBER N4096 mass=8388608 classes=256 checks=10 ms=23.929 PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.08
	Maximum resident set size (kbytes): 34332
[b1180-cont1131_tree_signed_fifo_oracle] exit=0
[b1180-cont1132_graph_signed_fifo_oracle] exit=0
[c1180-cont1131_tree_signed_fifo_oracle] exit=0
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:04.13
	Maximum resident set size (kbytes): 37912
[c1180-cont1132_graph_signed_fifo_oracle] exit=0
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:04.24
	Maximum resident set size (kbytes): 37672
[b1180-cont1180_fiber_cohort_oracle] exit=0
test runtime_impl::cont1131_tree_oracle::cont1180_fiber_cohort_oracle ... CONT1180_FIBER_COHORT classes=6222 PASS
[c1180-cont1180_fiber_cohort_oracle] exit=0
test runtime_impl::cont1131_tree_oracle::cont1180_fiber_cohort_oracle ... CONT1180_FIBER_COHORT classes=6222 PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.30
	Maximum resident set size (kbytes): 32184
[b1180-cont1179_shared_rank_crash_matrix_directory] exit=0
CONT1179_SHARED_RANK_CRASH mode=0 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=before_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=after_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=after_commit PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 3:13.90
	Maximum resident set size (kbytes): 83828
[b1180-cont1179_shared_rank_migration_matrix] exit=0
test tests::cont1179_shared_rank_migration_matrix ... CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=2 roots=10 attempts=3 PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 2:10.91
	Maximum resident set size (kbytes): 88224
[c1180-cont1179_shared_rank_migration_matrix] exit=0
test tests::cont1179_shared_rank_migration_matrix ... CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS
CONT1179_SHARED_RANK mode=2 roots=10 attempts=3 PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 2:02.23
	Maximum resident set size (kbytes): 84468
```

All targeted exits are binary-specific; preliminary B is not an extra canonical source version. Any absent/incomplete filter is not a pass. See NEXT_AGENT for remaining work and inherited tracker.
