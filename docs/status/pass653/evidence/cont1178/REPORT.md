# CONT1178 — native ordered TopK rank cut, ZDM #14

Canonical input CONT1177. Rust 1.100.0 (0ef1bc386 2026-11-09); offline locked, jobs 2, test debug 0, codegen units 256, incremental disabled. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion. First observed UTC 2026-11-30T17:19:31+00:00; pre-packaging UTC 2026-11-30T17:39:16.683934+00:00; elapsed 0:19:45.683934. Excludes final packaging.

## Active cutover

`TopKCut1178` compiles the full operand graph into an existing `ReductionCut1171` that retains the raw ordering origin and measures exact natural mass by class. `reduce_weights1178` exposes the exact annotated weights rather than forcing i64 COUNT output. `TopKSelection1178` merges raw words by the pinned `CanonicalOrderKey`, chooses complete classes in ascending/descending order until exact cumulative mass reaches k, and assigns ordered rank symbols. k=0 is empty. The rank axis precedes the live operand slices; each slice preserves original role order and B1 provenance, and only the ordering-origin slice carries class rank. Inactive original branches remain inactive, synthetic controls do not fabricate B1 handles. Earlier operand roles become neutral in the enclosing graph; derived roles reconstruct from the serialized source scan factors, with COW pointer reuse for unchanged inputs. Existing structural factor row budget is unchanged. Set output uses the extensional owner; Bag uses existing causal FIFO birth/surplus history rather than retroactively sorting historical survivors. Native grammar admission in durability includes TopK; no new wire format. Active direct Factor TopK ordered aggregate producer retains precedence when certified; unrelated preexisting routing is preserved by a dedicated contains_top_k predicate. No SQL fallback, no obsolete/vendor modifications.

Changed files (7 production, 2 test): `kernel-query/src/structural_product1134.rs`, `carrier_observation.rs`, `lib.rs`; `kernel-plan/src/runtime_impl/causal_structural_product1134.rs`, `causal_reduction1171.rs`, `causal_rank_difference1136.rs`; `kernel-durability/src/descriptor/causal_checkpoint416.rs`; `kernel-plan/src/test_parts/cont1171_native_reduction.rs`, `typed_product1144.rs` (paths under crates/). The independent finite coordinate oracle now applies stable canonical ordering and ties.

## Test scope and residuals

23-root fixture: ascending/descending folded text, zero/above-mass k, F64 total order, right-side Join key, Union, nested TopK, downstream Join/Filter/Group/Distinct/FirstWitness, physical Set/Bag and promoted Set, Difference empty and nonempty. All three profiles, concurrent commits during rolling migration, signed semantic delta, fresh endpoint and historical Bag values, physical B1 coordinates, pinned old snapshot, 18 forged extensional commitments, cold reopen and compaction; crash matrix compares complete logical state before/after durable migration. N4096 workload has 4096^3 = 68,719,476,736 input occurrences, direct Bag TopK tie mass 34,359,738,368 to 16,777,216 after one rank-changing source edit; direct compact Bag chronology, signed masses, Group COUNT, FirstWitness exact B1 and cold compaction checked without expanding the huge output. Candidate B measurement (same initial production as A, additional N4096 test) build 811.924 ms, commit 222.461 ms, native requested bytes 18,209,680, peak RSS 101,308 KiB; final candidate measurement below. Single runs, not ABBA, no SQLite comparison, cumulative native requested not total allocations; global allocator scratch and factor contraction CPU not fully measured. Full workspace test suite not run. General crossing, arbitrary rank, nonzero primitive module revisions, unsupported type/order forms and actual touched-key output/work bound remain. The local ordering compiler reconstructs built-in revision-0 primitive registry and structural ordering definitions; cannot infer arbitrary installed implementation revisions from context-only digest. Changed input can rebuild cut and slices; no universal incremental complexity claim.

## Intermediate correction

Initial A production passed 23-root matrix and 15 SIGKILL; old `cont1121_factor_set_migration_lease` failed (equal aggregate tie order [9,8] rather than specialized canonical [8,9]). Candidate B adds N4096 test only and passes. Candidate C explicitly preserves certified direct Factor TopK as an active distinct producer, not runtime fallback, and restores previous non-TopK anti/difference route decisions. Adds recursive Mu/Var ordering and exact wide-mass tests. Final verification uses immutable C binary, with exact exits below. No broad gate promotion even for passing scoped matrix.

## Completed exact exits — final C

- `build1178c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 51s
- `check1178c` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 40s
- `final1178-cont1178_top_k_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 132.23s
- `final1178-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 27.03s
- `final1178-cont1178_top_k_recursive_ordering` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.38s
- `final1178-cont1178_top_k_exact_wide_mass` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.01s
- `final1178-cont1121_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 10.70s
- `final1178-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 7.68s
- `final1178-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 48.54s
- `final1178-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 9.73s
- `final1178-cont1178_top_k_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 10.21s
- `final1178-cont1176_set_algebra_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 8.44s
- `final1178-cont1171_reduction_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 9.86s
- `final1178-cont1174_quotient_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 9.99s
- `final1178-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 17.48s
- `final1178-cont1177_physical_set_atom_churn` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 1.53s
- `final1178-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1586 filtered out; finished in 12.44s
- `final1178-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 4.92s
- `final1178-cont1171_reduction_exact_wide_and_nonfinite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.01s
- `final1178-native_top_k_with_ties_matches_logical_reference` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.00s
- `final1178-structural_top_k_with_ties_uses_semantic_order_class_not_physical_tie_break` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.00s
- `final1178-typed_f64_top_k` exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1590 filtered out; finished in 0.00s
- `final1178-typed_group_top_k` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.00s
- `final1178-typed_i64_top_k` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.00s
- `final1178-typed_stateful_top_k` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.00s
- `final1178-typed_top_k_can_feed_group` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 0.01s
- `final1178-cont1121_large_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1591 filtered out; finished in 32.34s
- `final1178-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1582 filtered out; finished in 34.04s
- `final1178-cont1163` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1586 filtered out; finished in 10.38s
- `final1178-cont1168` exit 0 — test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1585 filtered out; finished in 2.93s
- `final1178-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1564 filtered out; finished in 24.10s

Final completed exits: 31 successful, 0 unsuccessful, 0 not completed (includes build and check). Targeted filter count: 29/29 successful. Tests with ignored annotations remain ignored; no full-workspace execution claimed.

Recursive case: two roots over recursive Mu/Product/Option/Var folded-text order, three storage profiles, source edit, exact coordinates, pinned snapshot, cold checkpoint/compaction; not a separate recursive migration/crash matrix. Wide unit case: six 4096-row factors, two classes each of mass 2^71, max usize k and both directions, k=0.

## Intermediate exact exits (A/B, not final evidence)

- `check1178a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 58.92s
- `build1178a` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 53s
- `matrix1178a` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 15.68s
- `build1178b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 23s
- `large1178b` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1589 filtered out; finished in 5.49s
- `reg1178a-cont1121_factor_set_migration_lease` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 0.98s
- `reg1178a-cont1121_large_factor_set_migration_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 19.58s
- `reg1178a-cont1146_first_witness` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1583 filtered out; finished in 6.87s
- `reg1178a-cont1163` exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1583 filtered out; finished in 4.74s
- `reg1178a-cont1168` exit 0 — test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1582 filtered out; finished in 2.04s
- `reg1178a-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 7.27s
- `reg1178a-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 2.96s
- `reg1178a-cont1171_reduction_exact_wide_and_nonfinite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 0.00s
- `reg1178a-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 25.20s
- `reg1178a-cont1171_reduction_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 4.76s
- `reg1178a-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 9.26s
- `reg1178a-cont1174_quotient_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 5.39s
- `reg1178a-cont1176_set_algebra_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 4.81s
- `reg1178a-cont1177_physical_set_atom_churn` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 0.73s
- `reg1178a-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 3.00s
- `reg1178a-cont1178_top_k_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1588 filtered out; finished in 74.86s
- `reg1178a-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1579 filtered out; finished in 14.16s
- `reg1178a-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out; finished in 14.04s
- `reg1178a-top_k` exit 0 — test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 80.01s

## Selected completed final case evidence

```text
CONT1178_TOP_K_CRASH mode=0 point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=0 point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=0 point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=0 point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=0 point=after_commit PASS
CONT1178_TOP_K_CRASH mode=1 point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=1 point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=1 point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=1 point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=1 point=after_commit PASS
CONT1178_TOP_K_CRASH mode=2 point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=2 point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=2 point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=2 point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=2 point=after_commit PASS
CONT1178_TOP_K mode=0 roots=23 attempts=3 PASS
CONT1178_TOP_K mode=1 roots=23 attempts=3 PASS
CONT1178_TOP_K mode=2 roots=23 attempts=3 PASS
CONT1178_TOP_K_RECURSIVE mode=0 roots=2 PASS
CONT1178_TOP_K_RECURSIVE mode=1 roots=2 PASS
CONT1178_TOP_K_RECURSIVE mode=2 roots=2 PASS
CONT1178_TOP_K_WIDE input_mass=2^72 class_mass=2^71 max_k=18446744073709551615 PASS
CONT1120_FORGED_COUNT mode=0 staged=false factor_and_anti_rejected PASS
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
CONT1177_PHYSICAL_SET mode=0 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=1 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=2 roots=22 attempts=3 PASS
CONT1171_REDUCTION mode=0 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS
CONT1170_WITNESS mode=0 attempts=3 PASS
CONT1170_WITNESS mode=1 attempts=3 PASS
CONT1170_WITNESS mode=2 attempts=3 PASS
CONT1178_TOP_K_N4096 input_mass=68719476736 selected=34359738368->16777216 build_ms=1013.698 commit_ms=518.634 native_requested=18209680 before=(22532, 34359738368, 688541, 34359738368) after=(43017, 16777216, 688694, 34376515584) PASS
Maximum resident set size (kbytes): 104280
CONT1176_SET_ALGEBRA_N4096 input_join_mass=68719476736 union=64->66 project=32->33 difference=32->33 group=32->33 build_ms=2440.722 commit_ms=481.110 native_requested=28694744 native_live_delta=15141856 shared_scans=18/27 shared_derived=19 PASS
CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=702.868 commit_ms=369.078 native_requested=8434048 PASS
CONT1174_QUOTIENT_N4096 mass=68719476736 direct_set=64->66 historical_witness=64->66 build_ms=986.544 commit_ms=384.209 native_requested=14389792 PASS
CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=2371.001 commit_ms=674.505 native_requested=15804432 PASS
CONT1177_ATOM_CHURN commits=128 initial_atoms=4 max_atoms=108 final_atoms=48 rebases=2 elapsed_ms=1069.115 native_requested=726480 PASS
CONT1174_WITNESS_HIDDEN_KEY native reduction PASS
CONT1146_WITNESS_CYCLIC rows=5 PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=0 point=after_commit PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=1 point=after_commit PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=extent_reserved PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=extent_staged PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=before_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=after_prepare PASS
CONT1146_SEMANTIC_CRASH recursive=true witness=true aligned=false mode=2 point=after_commit PASS
CONT1146_WITNESS_LARGE input_mass=16777216 before=(4096, 4194304, 346092, 4194304) after=(8193, 4196352, 346326, 4196352) births=2048 ranges=2048 PASS
CONT1171_REDUCTION_ORACLE cases=65536 PASS
CONT1171_REDUCTION_WIDE mass=2^72 exact_sum=2^71 count_overflow=1 nonfinite_guard=1 PASS
CONT1119_TRANSFORMED_OBSERVATIONS mode=0 n=4096 staged=true paired=false factor=true canonical=true retries=2 cross_self_count cold PASS
CONT1163_NO_PREPARE mode=0 offset=0 PASS
CONT1163_RECOVERED_LEASE mode=0 staged=false charge=Some((139535, 168062)) PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=53.812 scratch_requested=512 native_requested=64000 physical_requested=19917 persistent_requested=135624 history_requested=136 codec_requested=480 native_live_before=33896 native_live_after=30920 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=71.191 scratch_requested=416 native_requested=21068 physical_requested=6287 persistent_requested=66360 history_requested=102 codec_requested=196968 native_live_before=30920 native_live_after=21160 PASS
CONT1163_REPREPARE mode=0 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=64.497 scratch_requested=992 native_requested=72319 physical_requested=11884 persistent_requested=139104 history_requested=238 codec_requested=840 native_live_before=45800 native_live_after=40512 PASS
CONT1163_RECOVERED_LEASE mode=0 staged=true charge=Some((149919, 180750)) PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.855 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=44640 native_live_after=44640 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=57.354 scratch_requested=512 native_requested=65412 physical_requested=14487 persistent_requested=123144 history_requested=136 codec_requested=524768 native_live_before=40872 native_live_after=21160 PASS
CONT1163_NO_PREPARE mode=1 offset=0 PASS
CONT1163_RECOVERED_LEASE mode=1 staged=false charge=Some((139535, 168062)) PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=31.904 scratch_requested=992 native_requested=56251 physical_requested=9636 persistent_requested=128712 history_requested=238 codec_requested=5718 native_live_before=48712 native_live_after=11208 PASS
CONT1163_REPREPARE mode=1 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=68.012 scratch_requested=1280 native_requested=96435 physical_requested=19418 persistent_requested=155672 history_requested=340 codec_requested=404681 native_live_before=24900 native_live_after=38240 PASS
CONT1163_REPREPARE mode=0 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=41.714 scratch_requested=1472 native_requested=137736 physical_requested=22705 persistent_requested=171472 history_requested=476 codec_requested=135565 native_live_before=43584 native_live_after=63700 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.096 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=48312 native_live_after=48312 PASS
CONT1163_RECOVERED_LEASE mode=1 staged=true charge=Some((149919, 180750)) PASS
CONT1163_NO_PREPARE mode=2 offset=0 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=41.054 scratch_requested=416 native_requested=54004 physical_requested=15322 persistent_requested=68912 history_requested=102 codec_requested=10831 native_live_before=11016 native_live_after=41928 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=24.392 scratch_requested=416 native_requested=22676 physical_requested=10314 persistent_requested=54456 history_requested=102 codec_requested=72281 native_live_before=62936 native_live_after=59128 PASS
CONT1163_RECOVERED_LEASE mode=2 staged=false charge=Some((139535, 168062)) PASS
CONT1163_REPREPARE mode=2 n=4 offset=4 suffix=5 materialized=true original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=156.829 scratch_requested=1472 native_requested=132029 physical_requested=30810 persistent_requested=252376 history_requested=408 codec_requested=474899 native_live_before=66616 native_live_after=48144 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_commit replacement=None retry_ms=0.076 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11016 native_live_after=11016 PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=14.065 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=240 native_live_before=11016 native_live_after=11208 PASS
CONT1163_RECOVERED_LEASE mode=2 staged=true charge=Some((149919, 180750)) PASS
CONT1163_REPREPARE mode=0 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.100 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=957480 native_live_after=957480 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=26.737 scratch_requested=224 native_requested=14924 physical_requested=4170 persistent_requested=1276544 history_requested=34 codec_requested=2933 native_live_before=883264 native_live_after=883464 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=13.993 scratch_requested=320 native_requested=173548 physical_requested=15153 persistent_requested=42856 history_requested=68 codec_requested=3053 native_live_before=1133192 native_live_after=1289160 PASS
CONT1163_REPREPARE mode=1 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=43.120 scratch_requested=224 native_requested=14828 physical_requested=5274 persistent_requested=38912 history_requested=34 codec_requested=2933 native_live_before=1690240 native_live_after=1686280 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=30.519 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=1284872 native_live_after=1285064 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=38.270 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3053 native_live_before=1284872 native_live_after=1285064 PASS
CONT1163_REPREPARE mode=1 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.152 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=1285160 native_live_after=1285160 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("before_write"))) retry_ms=33.732 scratch_requested=224 native_requested=15164 physical_requested=4170 persistent_requested=42848 history_requested=34 codec_requested=3035 native_live_before=1291120 native_live_after=1291320 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_body"))) retry_ms=51.092 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=0 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("torn_root"))) retry_ms=51.741 scratch_requested=224 native_requested=14828 physical_requested=4170 persistent_requested=38912 history_requested=34 codec_requested=3035 native_live_before=10816 native_live_after=11016 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("disabled", Some("after_sync"))) retry_ms=67.652 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_prepare", None)) retry_ms=59.056 scratch_requested=320 native_requested=16748 physical_requested=4670 persistent_requested=41320 history_requested=68 codec_requested=3155 native_live_before=11016 native_live_after=11208 PASS
CONT1163_REPREPARE mode=2 n=4 offset=1 suffix=1 materialized=false original=after_prepare replacement=Some(("after_commit", None)) retry_ms=0.105 scratch_requested=0 native_requested=0 physical_requested=0 persistent_requested=0 history_requested=0 codec_requested=0 native_live_before=11208 native_live_after=11208 PASS
CONT1163_REPREPARE mode=0 n=4096 offset=1 suffix=1 materialized=false original=after_prepare replacement=None retry_ms=827.647 scratch_requested=320 native_requested=1299880 physical_requested=904709 persistent_requested=16282664 history_requested=68 codec_requested=240 native_live_before=1277488 native_live_after=1277480 PASS
CONT1168_GROUP mode=0 n=4 group_ms=6.196 metadata_requested=6000 persistent_requested=32048 PASS
CONT1168_GROUP mode=1 n=4 group_ms=5.270 metadata_requested=2560 persistent_requested=13336 PASS
CONT1168_GROUP_CRASH mode=0 point=before_write committed=false PASS
CONT1168_GROUP_LEASE mode=0 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP mode=2 n=4 group_ms=9.508 metadata_requested=7024 persistent_requested=2096880 PASS
CONT1168_GROUP_CRASH mode=0 point=torn_body committed=false PASS
CONT1168_GROUP_LEASE mode=0 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_CRASH mode=0 point=torn_root committed=false PASS
CONT1168_STREAM mode=0 PASS
CONT1168_GROUP_LEASE mode=1 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_CRASH mode=0 point=after_sync committed=true PASS
CONT1168_STREAM mode=1 PASS
CONT1168_GROUP_CRASH mode=0 point=uncertain committed=true PASS
CONT1168_GROUP_LEASE mode=1 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_CRASH mode=1 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=torn_body committed=false PASS
CONT1168_GROUP_LEASE mode=2 staged=false charges=[(2140, 468), (2156, 516)] PASS
CONT1168_STREAM mode=2 PASS
CONT1168_GROUP_CRASH mode=1 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=1 point=after_sync committed=true PASS
CONT1168_GROUP_LEASE mode=2 staged=true charges=[(2140, 468), (2156, 516)] PASS
CONT1168_GROUP_CRASH mode=1 point=uncertain committed=true PASS
CONT1168_GROUP_CRASH mode=2 point=before_write committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=torn_body committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=torn_root committed=false PASS
CONT1168_GROUP_CRASH mode=2 point=after_sync committed=true PASS
CONT1168_GROUP_CRASH mode=2 point=uncertain committed=true PASS
CONT1168_GROUP mode=0 n=4096 group_ms=226.637 metadata_requested=83104 persistent_requested=135232 PASS
```
