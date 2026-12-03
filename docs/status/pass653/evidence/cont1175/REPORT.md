# CONT1175 — composed native FirstWitness, ZDM #14

Canonical input CONT1174. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked, jobs 2, test debug 0, codegen units 256, incremental disabled. First observed UTC 2026-11-30T15:21:17+00:00, pre-packaging UTC 2026-11-30T15:40:45.467694+00:00, elapsed 0:19:28.467694. Excludes final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

`first_witness1146` now compiles composed operands via the existing `ReductionCut1171` Quotient. Consumed graph roles are excluded from synchronized witness slices; every live role has a rank, raw output origins remapped exactly. Physical source provenance is optional (`WitnessSlice1170.leaf: Option<usize>`); selected inactive Union arm keeps physical branch=1 while selected slice activation is 1, so it emits no fictitious B1 coordinate. Synthetic control axes have no leaf. Source physical roles are ordered by branch and witness rank; gate and rank equality preserve original logical order. Existing active direct Factor and tree geometry remain distinct producers, not compatibility paths or fallbacks. `issue_key_product1127` accepts the new composed grammar, with unchanged encoding and independent runtime reconstruction. No budget increase, dense fallback, obsolete reader or second persistent owner added. Changed production files: `crates/kernel-query/src/structural_product1134.rs`, `crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs`, `crates/kernel-durability/src/descriptor/causal_checkpoint416.rs`. Expanded `crates/kernel-plan/src/test_parts/cont1170_hidden_witness.rs` from 8 to 14 roots (Union, Difference, AntiJoin, Join with Union, nested witness, further Join); compares finite values and exact original B1 coordinates, signed deltas, concurrent commits during migration, cold reopen and compaction. All 3 profiles and 15 SIGKILL cases pass. Both previous 20-root reduction/Set and new 14-root witness matrices passed on the same canonical immutable binary. Existing 24 hostile Set substitutions remain in previous fixture.

## Failed experiments / residuals

First new matrix passed initial native bundle/oracle but failed checkpoint admission with `Runtime(UnsupportedPhysicalPlan)`: syntactic durable gate still required Join. Fixed that gate, repeated matrix and crash. Exploratory generic Set compiler added Set Project/Union quotient at operator boundaries plus derived Set selector and attempted 27-root migration fixture. It compiled, but the fixture failed at `Difference(Union(S1,S2),S2)` route selection (`missing reduction Difference`), before end-to-end testing new Set roots. The experiment is discarded in full; source restored to the verified composed FirstWitness candidate. No runtime fallback. Exact reproducer and next design in NEXT_AGENT. Set Difference needs full semantic key support anti-membership, not Bag rank cancellation; verify exact internal rejection branch (not instrumented in experiment). New generic Set composition is not claimed. Physical Set scan, generic Set algebra, arbitrary crossing/rank and universal incremental work/output bound remain open. No new composed large N4096 test; the N4096 tests below are regressions of prior shapes. Times are single runs, some overlapping compilation/regressions, not controlled ABBA. Native requested bytes cumulative, not RSS. Full workspace test suite and SQLite comparison not run. No legacy/vendor edits or backwards compatibility.

## Exact completed exits

- `cont1175-2-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 4.88s
- `cont1175-2-cont1121_large_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 26.58s
- `cont1175-2-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 10.39s
- `cont1175-2-cont1163` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 7.23s
- `cont1175-2-cont1168` exit 0 — test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1574 filtered out; finished in 3.14s
- `cont1175-2-cont1170_hidden_witness_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 38.53s
- `cont1175-2-cont1170_hidden_witness_dense_class_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.07s
- `cont1175-2-cont1170_hidden_witness_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 5.13s
- `cont1175-2-cont1170_hidden_witness_tree_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.63s
- `cont1175-2-cont1171_reduction_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 83.48s
- `cont1175-2-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 5.44s
- `cont1175-2-cont1171_reduction_exact_wide_and_nonfinite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.00s
- `cont1175-2-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 17.69s
- `cont1175-2-cont1171_reduction_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 7.67s
- `cont1175-2-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 10.46s
- `cont1175-2-cont1172_fused_bucket_selective_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.02s
- `cont1175-2-cont1173_boundary_support_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.02s
- `cont1175-2-cont1174_hidden_witness_selects_reduction_geometry` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.00s
- `cont1175-2-cont1174_quotient_budget_and_empty` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.00s
- `cont1175-2-cont1174_quotient_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 8.18s
- `cont1175-2-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1571 filtered out; finished in 19.49s
- `cont1175-2-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 22.24s
- `cont1175-3-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 11.07s
- `cont1175-3-cont1171_reduction_migration_matrix` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.03s
- `cont1175-build` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 48s
- `cont1175-build2` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 11s
- `cont1175-build3` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 52s
- `cont1175-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 37.62s
- `cont1175-final-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 48s
- `cont1175-matrix` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.16s
- `cont1175-matrix2` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 11.01s
- `cont1175-set-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 35.89s

Canonical candidate is the second test build (`build2`, `matrix2`, `2-*`, `final-check`). Third test build (`build3`, `3-*`) was the rejected Set experiment; its PASS witness matrix is not additional canonical evidence. All 22 canonical targeted filters exit 0; `final-check` workspace all-target exit 0.

## Selected canonical case evidence

```text
CONT1174_WITNESS_HIDDEN_KEY native reduction PASS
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
CONT1170_WITNESS_DENSE n=4096 input_join_mass=68719476736 classes=4096 ms=14.618 native_requested=1048576 PASS
CONT1170_WITNESS_RUNTIME input_join_mass=68719476736 build_ms=580.405 commit_ms=216.490 before=(12419, 32, 886342, 32) after=(24843, 33, 886532, 33) PASS
CONT1170_WITNESS_ORACLE cases=111132 PASS
CONT1171_REDUCTION_CRASH mode=0 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=0 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=0 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=0 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=0 point=after_commit PASS
CONT1171_REDUCTION_CRASH mode=1 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=1 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=1 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=1 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=1 point=after_commit PASS
CONT1171_REDUCTION_CRASH mode=2 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=2 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=2 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=2 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=2 point=after_commit PASS
CONT1171_REDUCTION_ORACLE cases=65536 PASS
CONT1171_REDUCTION_WIDE mass=2^72 exact_sum=2^71 count_overflow=1 nonfinite_guard=1 PASS
CONT1171_REDUCTION mode=0 roots=20 attempts=3 PASS
CONT1171_REDUCTION mode=1 roots=20 attempts=3 PASS
CONT1171_REDUCTION mode=2 roots=20 attempts=3 PASS
CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=592.683 commit_ms=236.842 native_requested=8434048 PASS
CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=802.976 commit_ms=597.284 native_requested=15804432 PASS
CONT1172_FUSED_ORACLE cases=36 pair_prefix=4096 constrained_rows=64 limit=193 over_limit_rejected=1 PASS
CONT1173_BOUNDARY_ORACLE cases=18 + propagation PASS
CONT1174_QUOTIENT_BUDGET output=4096 limit=129 rejected=1 accepted=64 empty=1 PASS
CONT1174_QUOTIENT_N4096 mass=68719476736 direct_set=64->66 historical_witness=64->66 build_ms=950.413 commit_ms=494.033 native_requested=14389792 PASS
CONT1170_WITNESS mode=0 attempts=3 PASS
CONT1170_WITNESS mode=1 attempts=3 PASS
CONT1170_WITNESS mode=2 attempts=3 PASS
```
