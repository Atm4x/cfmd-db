# CONT1183 — support-aware rank and vector debt, ZDM #14

Canonical input CONT1182; verified 5131 source files against SHA256. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked, check jobs 2, test jobs 1, test debug 0, codegen units 256, incremental off. First observed UTC 2026-11-30T19:31:18+00:00, evidence cutoff 2026-11-30T19:50:02.050463+00:00, elapsed 0:18:44.050463. Excludes final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

Changed exactly three Rust production/test modules: `causal_bilateral_difference1138.rs`, `causal_graph_rank1132.rs`, `causal_tree_rank1131.rs`. No Legacy/vendor, wire, checkpoint, disk/WAL, SQL route or fallback changes. The existing active bilateral producer uses signature classes with left/right representative tables that need not have identical concrete tuples (unpaired right lookup); preserving this contract is essential. Replace the Cartesian `Build::visit` with separately lifted source and opposite local factors sharing scratch selector labels. Compile each role's actual representative table, eliminate static real variables within local support row cap, restrict both products by the chosen label and descend from the smaller necessary selector support. Absent source/opposite support is a zero cancellation contribution. Preserve the original capped masses, ambiguity guard, exact `select1136` cutoff, raw position ranks, sparse exception trie and default survivor state. The local factor cap is 1 + sum compiled local rows; no existing factor budget increase. No dense permanent joined tuples. Dense positive signature exceptions may still require individual output trie classes; not a universal dense crossing work proof.

Generalize signed census paired residual grouping to multi-key left groups in non-tree graphs: retain a local-key selector in the source boundary, weight each key by one occurrence, recover the entire exact vector after suffix restriction, then multiply by physical key counts to recover within mass. Equal source/opposite residuals now imply equal weight vectors and debt, not merely equal totals. The original single-key scalar specialization remains. Unchanged shared rectangle and single shared suffix choice do not need selector preparation; defer compilation until a changed shared combination exists. Acyclic tree census still has a direct message/cohort traversal, not a second persistent owner. Candidate singleton proof still requires exact total mass and a unique represented class.

Replace `histogram1180`'s streamed Cartesian `visit_cohorts` with full source marginal minus FIFO debt. At fixed physical prefix, baseline current weights come from a retained local-key selector. For shared suffix cohorts, construct within-weight vector, opposite full-mass and lexicographic-before conditional factors. Each before term fixes earlier prefix axes, uses the prefix table at one axis, and leaves later prefix groups full. These terms are disjoint, giving the exact pre-prefix rank. Group only equal whole triples (including before vector) at suffix choices; current cohort identity retained. Apply exact debt max(0,old-before) by prefix event postings to current physical positions; checked subtraction from baseline. Source-only classes remain in baseline. Delete the old Cartesian suffix visitor. All cofactor state is transient; no durable format or owner change. Per-factor cap does not bound aggregate scratch of all live distinct cofactor states, residual elimination, dense trie size or work on arbitrary changed graphs. No universal incremental complexity claim.

## Verification scope

A: bilateral and lazy census preparation; 15/15 targeted filters. B: vector census and smaller bilateral candidate support; 8/8 targeted filters including migration. C (canonical): histogram and large exact rank/select checks; only C exits count for final source certification. No production change after C build. Earlier all-target check was A; final C all-target exit recorded below. Full workspace suite and SQLite comparison not run.

The new N4096 diagonal bilateral fixture visits 8192 transitions / 4096 leaves vs 16,777,216 potential signature tuples. Nonuniform duplicate variant verifies 8192 exact local positions and FIFO cutoff [0,1] across 2048 classes. Multi-key sparse cyclic fixture has 4,194,304 potential combinations, 4096 choices, 2048 represented classes, distinct exact vectors [2,0]/[0,2] and 4,194,304 surviving occurrences. All 2048 run boundaries, reverse mass zero, n32 full independent coordinates/weighted rows/ranks, N4096 three full histograms (12,288 positions) and nine rank/select coordinate pairs tested on surviving prefixes (zero remaining debt in the instrumented large samples); nonzero prefix debt/partial FIFO semantics verified by the n32 and inherited finite oracles. No large partial-prefix debt claim. These are scoped diagonal/typed fixtures, not arbitrary graph closure.

## Exact exits

- `build1183a` exit 0 —     Finished `test` profile [unoptimized] target(s) in 1m 37s
- `build1183b` exit 0 —     Finished `test` profile [unoptimized] target(s) in 1m 40s
- `build1183c` exit 0 —     Finished `test` profile [unoptimized] target(s) in 1m 38s
- `check1183` exit 0 —     Finished `dev` profile [unoptimized + debuginfo] target(s) in 32.60s
- `check1183final` exit 0 —     Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.81s
- `base1183-bilateral` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 1.27s
- `base1183-small` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 101.42s
- `a1183-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 3.04s
- `a1183-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 1.80s
- `a1183-cont1138_bilateral_large_runtime` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 4.95s
- `a1183-cont1138_bilateral_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 1.02s
- `a1183-cont1138_bilateral_signature_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 1.22s
- `a1183-cont1138_unaligned_large_runtime` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 5.04s
- `a1183-cont1138_unaligned_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 1.19s
- `a1183-cont1139_lookup_quotient_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 0.31s
- `a1183-cont1139_structural_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 23.38s
- `a1183-cont1141_nested_negative_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 0.57s
- `a1183-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 8.61s
- `a1183-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 0.12s
- `a1183-cont1182_cohort_boundary_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 0.04s
- `a1183-cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 0.37s
- `a1183-cont1183_bilateral_diagonal_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1604 filtered out; finished in 0.72s
- `b1183-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 3.48s
- `b1183-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 1.60s
- `b1183-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 100.57s
- `b1183-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 8.02s
- `b1183-cont1182_cohort_boundary_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.04s
- `b1183-cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.72s
- `b1183-cont1183_bilateral_diagonal_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.54s
- `b1183-cont1183_multikey_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 1.17s
- `c1183-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 3.74s
- `c1183-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 7.74s
- `c1183-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 2.62s
- `c1183-cont1138_bilateral_large_runtime` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 7.25s
- `c1183-cont1138_bilateral_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 1.35s
- `c1183-cont1138_bilateral_signature_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 1.95s
- `c1183-cont1138_unaligned_large_runtime` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 6.90s
- `c1183-cont1138_unaligned_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 1.83s
- `c1183-cont1139_lookup_quotient_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.44s
- `c1183-cont1139_structural_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 52.05s
- `c1183-cont1141_nested_negative_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.93s
- `c1183-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 8.37s
- `c1183-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 26.03s
- `c1183-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 3.86s
- `c1183-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 6.47s
- `c1183-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.01s
- `c1183-cont1179_shared_rank_crash_matrix_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 184.85s
- `c1183-cont1179_shared_rank_crash_matrix_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 185.13s
- `c1183-cont1179_shared_rank_crash_matrix_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 185.55s
- `c1183-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 124.33s
- `c1183-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 10.17s
- `c1183-cont1180_multifiber_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.07s
- `c1183-cont1181_debt_posting_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.19s
- `c1183-cont1182_cohort_boundary_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.03s
- `c1183-cont1182_sparse_cohort_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.50s
- `c1183-cont1183_bilateral_diagonal_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.65s
- `c1183-cont1183_multikey_sparse_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 6.56s
- `c1183-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1596 filtered out; finished in 27.89s
- `c1183-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 33.61s
- `abba1183-large-1-A` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 8.07s
- `abba1183-large-2-C` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 8.06s
- `abba1183-large-3-C` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 7.97s
- `abba1183-large-4-A` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 7.81s
- `abba1183-small-1-A` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 3.22s
- `abba1183-small-2-C` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 5.23s
- `abba1183-small-3-C` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 5.03s
- `abba1183-small-4-A` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1603 filtered out; finished in 3.18s
- `alloc1183-bilateral` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 0.51s
- `alloc1183-vector` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1605 filtered out; finished in 4.21s

## Selected canonical evidence

```text
test runtime_impl::cont1138_bilateral_signature_oracle ... CONT1138_SIGNATURE_ORACLE scenarios=4000 checked=12053 survived=10803 large_classes=16777216 exception_classes=4194304 signatures=1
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
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=1112.306 commit_ms=865.138 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test runtime_impl::cont1131_tree_oracle::cont1180_multifiber_rank_n4096 ... CONT1180_MULTIFIBER N4096 mass=8388608 classes=256 checks=10 ms=47.866 PASS
test runtime_impl::cont1131_tree_oracle::cont1181_debt_posting_oracle ... CONT1181_DEBT_POSTING cases=12359 PASS
test runtime_impl::cont1182_cohort_boundary_oracle ... CONT1182_BOUNDARY_ORACLE checked=3600 projected=300 residual=0 PASS
test runtime_impl::cont1131_tree_oracle::cont1182_sparse_cohort_n4096 ... CONT1182_SPARSE_COHORT n=32 potential=256 represented=16 states=33 choices=32 leaves=16 surviving=32 ms=130.766 PASS
CONT1182_SPARSE_COHORT n=4096 potential=4194304 represented=2048 states=4097 choices=4096 leaves=2048 surviving=4096 ms=247.738 PASS
test runtime_impl::cont1183_bilateral_diagonal_n4096 ... CONT1183_BILATERAL_DIAGONAL n=4096 repeats=1 potential=16777216 choices=8192 leaves=4096 checked=4096 ms=338.436 PASS
CONT1183_BILATERAL_DIAGONAL n=4096 repeats=2 potential=4194304 choices=4096 leaves=2048 checked=8192 ms=304.903 PASS
test runtime_impl::cont1131_tree_oracle::cont1183_multikey_sparse_n4096 ... CONT1183_MULTIKEY n=32 potential=256 represented=16 states=33 choices=32 leaves=16 surviving=256 ms=1412.505 PASS
CONT1183_MULTIKEY n=4096 potential=4194304 represented=2048 states=4097 choices=4096 leaves=2048 surviving=4194304 ms=4968.277 PASS
```


## Isolated ABBA large

| Run | Wall s | CPU user+sys s | peak RSS KiB | build ms | commit ms |
|---|---:|---:|---:|---:|---:|
| abba1183-large-1-A | 8.070 | 7.960 | 111512 | 700.987 | 596.475 |
| abba1183-large-2-C | 8.060 | 7.970 | 115592 | 1020.281 | 666.306 |
| abba1183-large-3-C | 7.970 | 7.900 | 115072 | 742.798 | 613.699 |
| abba1183-large-4-A | 7.810 | 7.750 | 111800 | 684.360 | 626.024 |

A median: 7.940, 7.855, 111656.000, 692.673, 611.250.

C median: 8.015, 7.935, 115332.000, 881.539, 640.003.

## Isolated ABBA small

| Run | Wall s | CPU user+sys s | peak RSS KiB | build ms | commit ms |
|---|---:|---:|---:|---:|---:|
| abba1183-small-1-A | 3.220 | 3.200 | 37680 | 0.000 | 0.000 |
| abba1183-small-2-C | 5.230 | 5.220 | 45044 | 0.000 | 0.000 |
| abba1183-small-3-C | 5.030 | 5.020 | 45100 | 0.000 | 0.000 |
| abba1183-small-4-A | 3.180 | 3.180 | 38048 | 0.000 | 0.000 |

A median: 3.200, 3.190, 37864.000, 0.000, 0.000.

C median: 5.130, 5.120, 45072.000, 0.000, 0.000.

## Allocator and residual performance

Single-run structural small migration CPU user time A baseline CONT1182 101.05 s, B 100.24 s, C 102.91 s; C/B overlap other tests/compilation, no controlled comparison. Small `cont1139_structural_one` candidate A 23.23 s vs candidate C 41.67 s CPU user time, noncontrolled; explicit regression risk. New histogram builds within/opposite and before plans, currently constructs indexed CensusFactor and then clones into cofactor state even when no selector branching is necessary. Next optimize exact singleton and unchanged rectangle directly, and avoid transient duplicate postings/index construction. Do not revive Cartesian suffix visitor or relax guards. The bounded projection remains per factor, not a universal bound on all states. Dense positive exception trie, acyclic multi-choice census, zero-width Bag/FirstWitness, identity PromoteToBag, typed ordering and output-sensitive update work remain open. No broad ZDM promotion.

### alloc1183-vector

```text
CONT1181_CENSUS groups=1 shared=16 unchanged=0 source_counts=2 opposite_counts=0 boundary_keys=2 events=16 static_eliminated=6 cofactor_states=33 cofactor_choices=32 cofactor_classes=16 runs=16 singleton=0
CONT1181_CENSUS groups=1 shared=16 unchanged=0 source_counts=2 opposite_counts=0 boundary_keys=2 events=16 static_eliminated=6 cofactor_states=33 cofactor_choices=32 cofactor_classes=16 runs=0 singleton=0
CONT1181_CENSUS groups=1 shared=2048 unchanged=0 source_counts=2 opposite_counts=0 boundary_keys=2 events=2048 static_eliminated=6 cofactor_states=4097 cofactor_choices=4096 cofactor_classes=2048 runs=2048 singleton=0
CONT1181_CENSUS groups=1 shared=2048 unchanged=0 source_counts=2 opposite_counts=0 boundary_keys=2 events=2048 static_eliminated=6 cofactor_states=4097 cofactor_choices=4096 cofactor_classes=2048 runs=0 singleton=0
CONT1183_HISTOGRAM axis=1 choices=2048 leaves=1024 events=0
CONT1183_HISTOGRAM axis=2 choices=1 leaves=1 events=0
CONT1183_HISTOGRAM axis=1 choices=2048 leaves=1024 events=0
CONT1183_HISTOGRAM axis=1 choices=2048 leaves=1024 events=0
CONT1183_HISTOGRAM axis=1 choices=2048 leaves=1024 events=0
CONT1183_HISTOGRAM axis=2 choices=1 leaves=1 events=0
CONT1183_HISTOGRAM axis=1 choices=2048 leaves=1024 events=0
CONT1183_HISTOGRAM axis=1 choices=2048 leaves=1024 events=0
CONT1183_HISTOGRAM axis=2 choices=1 leaves=1 events=0
CONT1183_HISTOGRAM axis=1 choices=2048 leaves=1024 events=0
CONT1183_HISTOGRAM axis=1 choices=2048 leaves=1024 events=0
CONT1183_HISTOGRAM axis=2 choices=1 leaves=1 events=0
CONT1183_MULTIKEY n=4096 potential=4194304 represented=2048 states=4097 choices=4096 leaves=2048 surviving=4194304 ms=3141.041 PASS
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=native elapsed_ns=116404158 alloc=12310 grow=0 shrink=0 free=12309 requested=2465984 adopted=0 live_before=5161424 live_after=5194192 peak_absolute=7733872 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=metadata elapsed_ns=116404158 alloc=132152 grow=14400 shrink=0 free=132152 requested=4595560 adopted=0 live_before=213224 live_after=213224 peak_absolute=884832 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=native elapsed_ns=118514143 alloc=12310 grow=0 shrink=0 free=12309 requested=2465984 adopted=0 live_before=5161424 live_after=5194192 peak_absolute=7733872 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=metadata elapsed_ns=118514143 alloc=132152 grow=14400 shrink=0 free=132152 requested=4595560 adopted=0 live_before=212992 live_after=212992 peak_absolute=884832 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=native elapsed_ns=40984935 alloc=2074 grow=0 shrink=0 free=2073 requested=181776 adopted=0 live_before=5161424 live_after=5177808 peak_absolute=7733872 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=metadata elapsed_ns=40984935 alloc=53336 grow=8192 shrink=0 free=53336 requested=2246728 adopted=0 live_before=212992 live_after=212992 peak_absolute=884832 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=native elapsed_ns=119284528 alloc=12310 grow=0 shrink=0 free=12309 requested=2465984 adopted=0 live_before=5161424 live_after=5194192 peak_absolute=7733872 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=metadata elapsed_ns=119284528 alloc=132152 grow=14400 shrink=0 free=132152 requested=4595560 adopted=0 live_before=213224 live_after=213224 peak_absolute=884832 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=native elapsed_ns=117532950 alloc=12310 grow=0 shrink=0 free=12309 requested=2465984 adopted=0 live_before=5161424 live_after=5194192 peak_absolute=7733872 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=metadata elapsed_ns=117532950 alloc=132152 grow=14400 shrink=0 free=132152 requested=4595560 adopted=0 live_before=212992 live_after=212992 peak_absolute=884832 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=native elapsed_ns=49360059 alloc=2079 grow=0 shrink=0 free=2078 requested=182144 adopted=0 live_before=5161424 live_after=5177808 peak_absolute=7733872 failures=0
CONT1055_ALLOC_DOMAIN phase=tree1183_axis_rank domain=metadata elapsed_ns=49360059 alloc=61547 grow=8192 shrink=0 free=61547 requested=2640320 adopted=0 live_before=212992 live_after=212992 peak_absolute=884832 failures=0
```

### alloc1183-bilateral

```text
CONT1055_ALLOC_DOMAIN phase=rank_difference1183_boundary domain=native elapsed_ns=207763693 alloc=73750 grow=74 shrink=0 free=61450 requested=9469488 adopted=0 live_before=4194720 live_after=6554064 peak_absolute=6554096 failures=0
CONT1055_ALLOC_DOMAIN phase=rank_difference1183_boundary domain=metadata elapsed_ns=207763693 alloc=155654 grow=16394 shrink=0 free=155654 requested=4718544 adopted=0 live_before=0 live_after=0 peak_absolute=884776 failures=0
CONT1183_BILATERAL_DIAGONAL n=4096 repeats=1 potential=16777216 choices=8192 leaves=4096 checked=4096 ms=270.396 PASS
CONT1055_ALLOC_DOMAIN phase=rank_difference1183_boundary domain=native elapsed_ns=202585115 alloc=84005 grow=86 shrink=0 free=75799 requested=7258416 adopted=0 live_before=2490784 live_after=3817936 peak_absolute=6554096 failures=0
CONT1055_ALLOC_DOMAIN phase=rank_difference1183_boundary domain=metadata elapsed_ns=202585115 alloc=217146 grow=8201 shrink=0 free=217146 requested=10439576 adopted=0 live_before=0 live_after=0 peak_absolute=884776 failures=0
CONT1183_BILATERAL_DIAGONAL n=4096 repeats=2 potential=4194304 choices=4096 leaves=2048 checked=8192 ms=235.413 PASS
```

