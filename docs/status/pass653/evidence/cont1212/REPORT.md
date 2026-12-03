# CONT1212 — ZDM gate closure, exact separator and weighted physical Sum

Canonical input CONT1211 B, output D. UTC start 2026-12-01T13:56:35+00:00, evidence cutoff 2026-12-01T14:17:29.403045+00:00, elapsed 0:20:54.403045. Packaging excluded. All 5196 input SHA256 entries checked. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Priority change

Finish original acceptance criteria #14–17, not optional subsystem extensions. R&D allowed to eliminate actual blockers. No backward compatibility, SQL route, alternate persistent owner, weakened guards, or increased factor cap. Optional renderer optimizations, further persistent indexes, maximal historical pruning and general-purpose message DAGs deferred unless necessary to meet an original criterion.

## #14 — exact bounded contraction

`contract_reduction1212` replaces failure of a chosen elimination bucket with exact conditional elimination within the same annotated semiring. Factor cap remains 1+sum local class counts. A failed bucket identifies candidate separator variables, selects the smallest intersecting domain with >1 distinct values (pending-variable preference on ties), and partitions the factors by exact variable value. Unaffected factors share immutable Arcs; semijoin copies only on actual deletions. Recursion eliminates one variable per split; a retained variable is lifted back into its final output key. True oversized output remains rejected. No old engine or row enumeration fallback. Shared exact Rank uses the same contraction.

Lemma: assignments partition into disjoint fibers of the selected variable. For each fixed separator value, contraction on the restricted factors equals the corresponding fiber by distributivity. Merging fibers adds exact natural mass and signed finite sums, takes the minimum raw witness on nonempty support, and retains exact nonfinite flags. This also covers a retained separator, whose value uniquely labels the lifted output keys. Recursion terminates as a split removes a variable; if every intersecting domain is singleton, the bucket has at most one assignment. Each emitted intermediate factor respects the old row cap. This does NOT bound aggregate live/requested allocation across recursion, nor total work: branching can be exponential, parent factors and accumulated outputs coexist, and Global allocation remains unaccounted. Need explicit cumulative admission and affected-output work for original #14. No claim that every cyclic graph now has output-sensitive latency.

544 comparisons include K4 pair factors with domains 8^4, cap 385, where all original single-variable elimination buckets overflow; retained split, wide exact arithmetic, cancellation, witness and true final output cap rejection. D passed. B original partial-bound Rank rolling 3/3, B compound N4096 Rank and 32-root reduction/10-root shared Rank matrices. These B runs do not establish D full coverage.

## #14 — actual physical Query path

C adds real MigrationRelationRewrite::Query with composed three-way join, folded equality and grouped ExactF64Sum plus folded Distinct projection. All 6 (three profiles × Building/Staged) rolling cases pass on C and D, three attempts, concurrent source commits, positive charges, pinned snapshot, independent finite evaluation, cold checkpoint/compact.

D extends existing factorized GroupJoin lowering from Count to ExactF64Sum, including projected single-consumer measure lineage. The class owner retains exact sum and nonfinite count with existing member order; class deltas update these without materializing pairs. A matched pair of classes contributes S_L*m_R or m_L*S_R, with exact natural multiplication; remove old contribution and add new, preserving earliest raw pair representative, folded equality and ordering. Unmatched nonfinite values remain dormant; activation is rejected. Global empty sum is zero. Cold rel_eval recomputes independently from base buckets, not imported incremental state. Existing Count retained as another measure of the same mechanism. No disk format change.

N4096 both measure sides, 4095²=16,769,025 logical pairs, bootstrap work 32775, edit work 16/14 (OccurrenceWork counter, not CPU instruction count), exact cancellation, non-representative edits, dormant and activating NaN/Inf, pinned state and global empty. D physical rolling on all 3 profiles with 3 attempts each: 9.377/4.783/6.325 s, full filter 22.40 s; concurrent workload and debug build, not controlled latency comparison. No SQLite comparison requested or run. General multiway physical join, huge intermediate crossing/rank and aggregate scratch/touched-work still open; do not confuse direct physical GroupJoin with universal arbitrary Query.

## #15 — cumulative group credit acceptance

Previously ignored cumulative-only acceptance restored with 450 inserts per member (prior 1100 exceeded even individual admission), expected resulting row count 454. Assertions for cumulative rejection, no partial publication or charge, independently admitted first member and subsequent rejection, cold reopen retained. Per-member exact coordinate charge 2250 of 4096, residual 1846; two members 4500 > 4096. C and D both 6/6 storage × stage scenarios. This verifies genuine cumulative-only rejection rather than single-member rejection. Mixed/object/inverse/cascade groups, guarded/source-issued prefixes, exact identity/receipt after retirement and FIFO whole-group parking/refund remain. Rejection is not parking.

## Verification scope and exits

Rust 1.100.0 offline locked, check jobs 2, test jobs 1, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0, 4 GiB cgroup. Temporary scoped integration registration for B/C/D builds, all runtime unit tests retained; complete harness restored byte-for-byte except deliberate new/calibrated acceptance tests (diff against saved complete harness empty). D full kernel-plan --tests type check exit 0. No full workspace execution. No new OOM. A initial build error E0689 test float ambiguity corrected with explicit f64 return type; B/C/D builds passed. B reduction crash matrix timeout 240s, 10/15 markers, not completed, remains #16 work. No claim of D crash recertification.

- `c1212-A-build` exit 101 — error[E0689]: can't call method `to_bits` on ambiguous numeric type `{float}`; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:39.47; Maximum resident set size (kbytes): 2087156
- `c1212-B-build` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 13s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:13.41; Maximum resident set size (kbytes): 2942212
- `c1212-C-build` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 20s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:20.28; Maximum resident set size (kbytes): 2941968
- `c1212-D-build` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 57s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:57.82; Maximum resident set size (kbytes): 2945828
- `c1212-final-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.76s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:47.78; Maximum resident set size (kbytes): 2189640
- `c1212-input-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 53.67s
- `c1212-query-build` exit 0 — Finished `test` profile [unoptimized] target(s) in 34.45s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:34.47; Maximum resident set size (kbytes): 1033004
- `c1212-query-check` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.24s

### Exact test ledger

- `B-integrated-cont1168_group_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.81s; WALL=0.82 CPU=0.48 RSS=56564
- `B-integrated-cont1168_group_lease_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.53s; WALL=0.53 CPU=0.37 RSS=59116
- `B-integrated-cont1171_reduction_crash_matrix` exit 124 — WALL=240.00 CPU=226.85 RSS=74372
- `B-integrated-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 74.25s; WALL=74.25 CPU=73.96 RSS=75860
- `B-integrated-cont1172_compound_rank_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 18.66s; WALL=18.66 CPU=18.41 RSS=99548
- `B-integrated-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 68.56s; WALL=68.56 CPU=68.35 RSS=71608
- `B-local-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 3.55s; WALL=3.55 CPU=3.53 RSS=35000
- `B-local-cont1171_reduction_exact_wide_and_nonfinite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.08s; WALL=0.08 CPU=0.08 RSS=33832
- `B-local-cont1172_fused_bucket_selective_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.01s; WALL=0.01 CPU=0.01 RSS=25936
- `B-local-cont1173_boundary_support_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.01s; WALL=0.01 CPU=0.01 RSS=27728
- `B-local-cont1174_quotient_budget_and_empty` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.00s; WALL=0.00 CPU=0.00 RSS=34288
- `B-local-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.13s; WALL=0.13 CPU=0.12 RSS=37008
- `B-local-cont1186_bounded_contraction_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.80s; WALL=0.80 CPU=0.79 RSS=30404
- `B-local-cont1204_batch_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 1.66s; WALL=1.66 CPU=1.66 RSS=37636
- `B-local-cont1205_anti_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 1.12s; WALL=1.12 CPU=1.11 RSS=38560
- `B-local-cont1206_difference_finite_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 1.18s; WALL=1.18 CPU=1.17 RSS=37324
- `B-local-cont1211_vector_finite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.08s; WALL=0.08 CPU=0.06 RSS=31472
- `B-rolling-cont1207_rank_rolling_n4096_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 51.80s; WALL=51.80 CPU=51.23 RSS=131852
- `B-rolling-cont1207_rank_rolling_n4096_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 49.00s; WALL=49.02 CPU=48.67 RSS=128248
- `B-rolling-cont1207_rank_rolling_n4096_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 43.45s; WALL=43.46 CPU=43.14 RSS=127736
- `B-separator` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 515 filtered out; finished in 0.70s; WALL=0.71 CPU=0.70 RSS=29396
- `C-new-cont1168_group_cumulative_credit_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 516 filtered out; finished in 0.83s; WALL=0.83 CPU=0.74 RSS=60512
- `C-new-cont1212_composed_physical_query_lease_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 516 filtered out; finished in 1.19s; WALL=1.19 CPU=1.05 RSS=58204
- `D-new-cont1168_group_cumulative_credit_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 517 filtered out; finished in 0.92s; WALL=0.92 CPU=0.79 RSS=61080
- `D-new-cont1212_bounded_separator_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 517 filtered out; finished in 0.72s; WALL=0.72 CPU=0.71 RSS=31836
- `D-new-cont1212_composed_physical_query_lease_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 517 filtered out; finished in 1.09s; WALL=1.09 CPU=0.94 RSS=58232
- `D-new-cont1212_weighted_physical_sum_rolling_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 517 filtered out; finished in 22.40s; WALL=22.40 CPU=22.07 RSS=80184
- `D-query-cont1105_group_sum_empty_representative_and_generation` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 405 filtered out; finished in 0.01s; WALL=0.00 CPU=0.00 RSS=14012
- `D-query-cont1111_group_join_factorized_work` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 405 filtered out; finished in 0.30s; WALL=0.30 CPU=0.28 RSS=23868
- `D-query-cont1111_two_sided_projected_group_join` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 405 filtered out; finished in 0.28s; WALL=0.28 CPU=0.26 RSS=24292
- `D-query-cont1212_weighted_sum_join_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 405 filtered out; finished in 0.36s; WALL=0.36 CPU=0.36 RSS=25116
- `D-reg-cont1168_group_lease_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 517 filtered out; finished in 0.34s; WALL=0.34 CPU=0.25 RSS=59628
- `D-reg-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 517 filtered out; finished in 76.00s; WALL=76.00 CPU=75.57 RSS=75804
- `D-reg-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 517 filtered out; finished in 66.33s; WALL=66.33 CPU=65.73 RSS=71352

Counts by candidate/exit: {('B', '0'): 20, ('B', '124'): 1, ('C', '0'): 2, ('D', '0'): 11}

### Selected acceptance markers

- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=0 point=before_write committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=0 point=torn_body committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=0 point=torn_root committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=0 point=after_sync committed=true PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=0 point=uncertain committed=true PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=1 point=before_write committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=1 point=torn_body committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=1 point=torn_root committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=1 point=after_sync committed=true PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=1 point=uncertain committed=true PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=2 point=before_write committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=2 point=torn_body committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=2 point=torn_root committed=false PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=2 point=after_sync committed=true PASS`
- `B-integrated-cont1168_group_crash_matrix: CONT1168_GROUP_CRASH mode=2 point=uncertain committed=true PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=0 point=extent_reserved PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=0 point=extent_staged PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=0 point=before_prepare PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=0 point=after_prepare PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=0 point=after_commit PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=1 point=extent_reserved PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=1 point=extent_staged PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=1 point=before_prepare PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=1 point=after_prepare PASS`
- `B-integrated-cont1171_reduction_crash_matrix: CONT1171_REDUCTION_CRASH mode=1 point=after_commit PASS`
- `B-separator: test runtime_impl::cont1212_bounded_separator_oracle ... CONT1212_SEPARATOR_ORACLE comparisons=544 all_original_buckets_blocked=true retained_separator=true exact_wide=true true_output_cap=true PASS`
- `D-new-cont1168_group_cumulative_credit_matrix: test tests::cont1168_group_cumulative_credit_matrix ... CONT1168_CUMULATIVE mode=0 staged=false coords=2250 remaining=1846 PASS`
- `D-new-cont1168_group_cumulative_credit_matrix: CONT1168_CUMULATIVE mode=0 staged=true coords=2250 remaining=1846 PASS`
- `D-new-cont1168_group_cumulative_credit_matrix: CONT1168_CUMULATIVE mode=1 staged=false coords=2250 remaining=1846 PASS`
- `D-new-cont1168_group_cumulative_credit_matrix: CONT1168_CUMULATIVE mode=1 staged=true coords=2250 remaining=1846 PASS`
- `D-new-cont1168_group_cumulative_credit_matrix: CONT1168_CUMULATIVE mode=2 staged=false coords=2250 remaining=1846 PASS`
- `D-new-cont1168_group_cumulative_credit_matrix: CONT1168_CUMULATIVE mode=2 staged=true coords=2250 remaining=1846 PASS`
- `D-new-cont1212_bounded_separator_oracle: test runtime_impl::cont1212_bounded_separator_oracle ... CONT1212_SEPARATOR_ORACLE comparisons=544 all_original_buckets_blocked=true retained_separator=true exact_wide=true true_output_cap=true PASS`
- `D-new-cont1212_composed_physical_query_lease_matrix: test tests::cont1212_composed_physical_query_lease_matrix ... CONT1212_PHYSICAL_QUERY mode=0 staged=false attempts=3 count=4 PASS`
- `D-new-cont1212_composed_physical_query_lease_matrix: CONT1212_PHYSICAL_QUERY mode=0 staged=true attempts=3 count=4 PASS`
- `D-new-cont1212_composed_physical_query_lease_matrix: CONT1212_PHYSICAL_QUERY mode=1 staged=false attempts=3 count=4 PASS`
- `D-new-cont1212_composed_physical_query_lease_matrix: CONT1212_PHYSICAL_QUERY mode=1 staged=true attempts=3 count=4 PASS`
- `D-new-cont1212_composed_physical_query_lease_matrix: CONT1212_PHYSICAL_QUERY mode=2 staged=false attempts=3 count=4 PASS`
- `D-new-cont1212_composed_physical_query_lease_matrix: CONT1212_PHYSICAL_QUERY mode=2 staged=true attempts=3 count=4 PASS`
- `D-new-cont1212_weighted_physical_sum_rolling_n4096: test tests::cont1212_weighted_physical_sum_rolling_n4096 ... CONT1212_WEIGHTED_PHYSICAL_SUM mode=0 n=4096 attempts=3 ms=9377.115 PASS`
- `D-new-cont1212_weighted_physical_sum_rolling_n4096: CONT1212_WEIGHTED_PHYSICAL_SUM mode=1 n=4096 attempts=3 ms=4782.824 PASS`
- `D-new-cont1212_weighted_physical_sum_rolling_n4096: CONT1212_WEIGHTED_PHYSICAL_SUM mode=2 n=4096 attempts=3 ms=6325.369 PASS`
- `D-query-cont1105_group_sum_empty_representative_and_generation: test relational_tests::cont1105_group_sum_empty_representative_and_generation ... CONT1105_SUM,global_and_keyed,empty_and_generation,PASS`
- `D-query-cont1111_group_join_factorized_work: test relational_tests::cont1111_group_join_factorized_work ... CONT1111_GROUP_JOIN,side=true,pairs=16777216,groups=16,bootstrap_units=32880,edit_units=120,bound=49180,PASS`
- `D-query-cont1111_group_join_factorized_work: CONT1111_GROUP_JOIN,side=false,pairs=16777216,groups=16,bootstrap_units=32880,edit_units=120,bound=49180,PASS`
- `D-query-cont1111_two_sided_projected_group_join: test relational_tests::cont1111_two_sided_projected_group_join ... CONT1111_TWO_SIDED_GROUP,pairs=16777216,groups=256,bootstrap_units=34560,edit_units=115,PASS`
- `D-query-cont1212_weighted_sum_join_n4096: test relational_tests::cont1212_weighted_sum_join_n4096 ... CONT1212_WEIGHTED_SUM side=0 pairs=16769025 bootstrap=32775 edit=16 PASS`
- `D-query-cont1212_weighted_sum_join_n4096: CONT1212_WEIGHTED_SUM side=1 pairs=16769025 bootstrap=32775 edit=14 PASS`
- `D-reg-cont1168_group_lease_matrix: test tests::cont1168_group_lease_matrix ... CONT1168_GROUP_LEASE mode=0 staged=false charges=[(2140, 468), (2156, 516)] PASS`
- `D-reg-cont1168_group_lease_matrix: CONT1168_GROUP_LEASE mode=0 staged=true charges=[(2140, 468), (2156, 516)] PASS`
- `D-reg-cont1168_group_lease_matrix: CONT1168_GROUP_LEASE mode=1 staged=false charges=[(2140, 468), (2156, 516)] PASS`
- `D-reg-cont1168_group_lease_matrix: CONT1168_GROUP_LEASE mode=1 staged=true charges=[(2140, 468), (2156, 516)] PASS`
- `D-reg-cont1168_group_lease_matrix: CONT1168_GROUP_LEASE mode=2 staged=false charges=[(2140, 468), (2156, 516)] PASS`
- `D-reg-cont1168_group_lease_matrix: CONT1168_GROUP_LEASE mode=2 staged=true charges=[(2140, 468), (2156, 516)] PASS`
- `D-reg-cont1171_reduction_migration_matrix: test tests::cont1171_reduction_migration_matrix ... CONT1171_REDUCTION mode=0 roots=32 attempts=3 PASS`
- `D-reg-cont1171_reduction_migration_matrix: CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS`
- `D-reg-cont1171_reduction_migration_matrix: CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS`
- `D-reg-cont1179_shared_rank_migration_matrix: test tests::cont1179_shared_rank_migration_matrix ... CONT1179_SHARED_RANK mode=0 roots=10 attempts=3 PASS`
- `D-reg-cont1179_shared_rank_migration_matrix: CONT1179_SHARED_RANK mode=1 roots=10 attempts=3 PASS`
- `D-reg-cont1179_shared_rank_migration_matrix: CONT1179_SHARED_RANK mode=2 roots=10 attempts=3 PASS`

## Source scope

- Changed `crates/kernel-plan/src/runtime_impl/causal_reduction1171.rs`
- Changed `crates/kernel-plan/src/test_parts/cont1168_relation_group.rs`
- Changed `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- Changed `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- Changed `crates/kernel-query/src/parts/relational_tests.rs`
- Changed `crates/kernel-query/src/rel_eval.rs`

Packaging prepends start page, adds current REPORT/NEXT_AGENT and regenerates source manifest. No Legacy/vendor edits.
