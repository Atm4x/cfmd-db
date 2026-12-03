# CONT1179 — shared support exact Bag rank, ZDM #14

Canonical input CONT1178; initial SHA256 manifest verified. Rust 1.100.0 (0ef1bc386 2026-11-09), offline locked, jobs 2, test debug 0, codegen units 256, incremental disabled. Start observed UTC 2026-11-30T17:45:56+00:00, evidence cutoff UTC 2026-11-30T18:06:39.563120+00:00, elapsed 0:20:43.563120. Excludes final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

`rank_difference` previously required semantic multi-axis bilateral cuts to pass `aligned_bilateral1145`: two direct left scan roles and compatible crossing partitions. `StructuralDifference1136.shared_support1179` now describes the live/consumed role mask for composed bilateral cuts. Compiler uses the existing direct aligned producer only where its static geometry certifies; general semantic or composed bilateral cuts instead form a `ReductionCut1171` over both operands, connect live gates and equal semantic output coordinates and project the shared support. It retains only output classes in the intersection, not the independent product of the output alphabets. The existing sparse exception trie accepts all non-intersecting left classes; each intersecting class is removed or sliced by exact left-fiber suffix. Existing rank slices preserve ordered raw B1 origins. `contract_reduction1179` unifies the bounded support-aware contraction; `exact_fiber_count1179` measures the restricted graph with ExactNatural (including hidden/neutral consumed roles), and `select_rank1179` selects the first surviving zero-based left rank equal to right mass via lexicographic prefix counts. No saturated comparison on the new general path. No new persistent owner, wire-format change, SQL/dense fallback, factor row-limit increase, legacy or vendor edits. Active compact aligned/direct-signature producers remain distinct, statically selected.

Changed Rust files: `kernel-query/src/structural_product1134.rs`; `kernel-plan/src/runtime_impl/causal_rank_difference1136.rs`, `causal_reduction1171.rs`, `causal_structural_product1134.rs`, `causal_bilateral_difference1138.rs` (test constructor); `kernel-plan/src/test_parts/cont1171_native_reduction.rs`, `rank_difference1136.rs`. A first build passed new 10-root migration but old tests kind 4/5/6 failed at assertions requiring obsolete route selection, not data. B adds exact counts, wide/budget tests, 30 hostile images, pinned coordinates and N4096 reproducer. C corrects those three structural assertions; all original values, coordinate, migration and hostile checks retained. D splits the identical crash body into separate profile tests and removes an unused mut; B/C/D production sources identical. Final D built, C workspace all-targets check passed. A/B/C/D are internal test builds, not multiple distributed source versions.

## Verified scope

New 10-root matrix (three profiles, 3 migration attempts with 2 legal concurrent commits each) PASS on B: folded three-axis Difference; repeated/different crossing projection; nested Difference, Union and TopK on either side; FirstWitness; full/empty cancellation. Independent finite value, raw qualified B1 coordinate and signed surplus/weighted delta oracle, FIFO history, old pinned snapshot, cold reopen and compaction. Five roots × two reissued hostile images × three profiles = 30 rejected altered scan-generation/frontier images. Exact wide rank oracle: left 2^72, right 2^71, cutoff 2048/0/0/0/0/0, dense projected support 4096 over original local factor bound rejected. C 16/16 targeted filters exit 0 including prior rank, witness, Set, TopK and Reduction matrices; A prior aligned/overlap/fusion regressions also passed. Prior N4096 compound rank regression: 8192 left mass, 4096 cancelled, 4096 survivors, 32 groups, build 1053.448 ms, commit 657.405 ms, native requested 15804432 bytes; concurrent single run, not ABBA or SQLite. Prior nested rank large runtime: 6291456 births in one range. Existing signature oracle: 4000 scenarios, 12053 checked, 10803 survived, 16777216 logical classes, 4194304 exception classes, 1 signature. This verifies compact signatures in that scoped case, not general signature budget.

## New N4096 unresolved (do not promote)

`cont1179_shared_rank_runtime_n4096` (4096 rows per A/B/C, left input mass 68,719,476,736; 4096 projected classes, intended intersection 16; expected survivors 68,585,259,008 -> 68,585,324,544). Actual test exit 124 after 360 s. WAL generation 3 contained nonempty commit bytes; exact blocking stage was not instrumented, so cannot assert full delta, cold or compaction PASS. No accepted build/commit timing for this fixture. Do not equate exact support/row bounds with bounded CPU, history rank, or incremental work. Retain reproducer, next instrument phases and profile actual hot functions, fix macro work rather than increasing timeout or budget. Prior compact large rank tests above are distinct regressions.

```text
Elapsed (wall clock) time (h:mm:ss or m:ss): 6:00.01
Maximum resident set size (kbytes): 102408
Exit status: 124
```

## Crash evidence

15/15 unique new SIGKILL points printed PASS at cutoff; modes 0 Directory, 1 SingleFile, 2 encrypted SingleFile. Each worker uses the same ten roots and compares cold source/target state and exact revision based on COMMIT. Serial B harness overlaps D split mode runs; only distinct points counted. Completed exits recorded below; no success claim for unfinished tests.

- mode=0 point=after_commit: PASS
- mode=0 point=after_prepare: PASS
- mode=0 point=before_prepare: PASS
- mode=0 point=extent_reserved: PASS
- mode=0 point=extent_staged: PASS
- mode=1 point=after_commit: PASS
- mode=1 point=after_prepare: PASS
- mode=1 point=before_prepare: PASS
- mode=1 point=extent_reserved: PASS
- mode=1 point=extent_staged: PASS
- mode=2 point=after_commit: PASS
- mode=2 point=after_prepare: PASS
- mode=2 point=before_prepare: PASS
- mode=2 point=extent_reserved: PASS
- mode=2 point=extent_staged: PASS

## Residuals and decisions

The new shared-support path is not a universal compact representation of dense crossing support; it fails closed at existing factor bounds. The specialized nonsemantic direct signature builder still recursively enumerates the local-signature product; no bound on that enumeration or emitted trie transition count was established. The prior single-output / direct specialized capped producers retain their existing saturation behavior (ambiguous capped comparison rejects). Generic exact rank currently may repeat contraction per class and binary-search prefix; no touched-key or output-sensitive CPU/IO proof. Remaining identity PromoteToBag, arbitrary zero-width Bag/FirstWitness, unsupported typed/ordering forms, dense support and general incremental work. Full workspace test suite and SQLite comparison not run; no broad ZDM promotion. All original acceptance retained.

## Exact completed exits

- `b1179-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.01s
- `b1179-cont1179_shared_rank_crash_matrix` exit 143
- `b1179-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 144.17s
- `b1179-cont1179_shared_rank_runtime_n4096` exit 124
- `build1179a` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 59s
- `build1179b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 32s
- `build1179c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 24s
- `build1179d` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 18s
- `c1179-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 5.36s
- `c1179-cont1138_bilateral_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 1.73s
- `c1179-cont1138_bilateral_signature_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 1.51s
- `c1179-cont1138_unaligned_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 1.82s
- `c1179-cont1139_structural_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 54.02s
- `c1179-cont1141_nested_negative_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.86s
- `c1179-cont1141_nested_rank_large_runtime` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 6.36s
- `c1179-cont1141_nested_rank_one` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 27.56s
- `c1179-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 11.72s
- `c1179-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 3.85s
- `c1179-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 41.24s
- `c1179-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 11.81s
- `c1179-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 7.19s
- `c1179-cont1178_top_k_exact_wide_mass` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.03s
- `c1179-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 25.65s
- `c1179-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.01s
- `check1179a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 24.12s
- `check1179b` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.90s
- `check1179c` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 45s
- `d1179-crash-encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 233.80s
- `d1179-crash-single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1598 filtered out; finished in 233.69s
- `extra1179a-cont1139_structural_one` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1594 filtered out; finished in 0.10s
- `extra1179a-cont1141_nested_negative_one` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1594 filtered out; finished in 0.10s
- `extra1179a-cont1141_nested_rank_large_runtime` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1594 filtered out; finished in 5.15s
- `extra1179a-cont1141_nested_rank_one` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1594 filtered out; finished in 0.10s
- `matrix1179a` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1594 filtered out; finished in 102.75s
- `reg1179a-cont1145` exit 0 — test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1586 filtered out; finished in 45.13s
- `reg1179a-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1589 filtered out; finished in 7.68s
- `reg1179a-cont1147_overlap` exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1590 filtered out; finished in 39.52s
- `reg1179a-cont1148` exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1590 filtered out; finished in 70.23s
- `reg1179a-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1594 filtered out; finished in 8.05s
- `reg1179a-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1594 filtered out; finished in 17.73s
