# CONT1249 — common GroupJoin admission and independent cold contraction

Candidate C; input CONT1248 B. UTC start observed 2026-12-02T17:53:55+00:00, evidence cutoff 2026-12-02T18:14:08.851220+00:00, elapsed 20m 13s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production changes (B and retained in C)

- `ordered_occurrence1105.rs`: existing `JoinGroups1111` / `GroupMeasure1111` nested class, member and group owners use shared persistent backing, covered COW/limb/representative reservations, private touched pair and changed group rosters, checked temporary exact arithmetic layouts; use established common measure edit/retirement helpers. Reuse existing canonical key backing and validate removal witnesses against borrowed source rows instead of constructing a duplicate representative. No separate publisher or persistent index. Some removed retained backing remains conservatively charged.
- `rel_eval.rs`, `rel_eval_group1216.rs`: cut over the independent cold Group/Count/Sum Join evaluation to the existing `ColdTree1230` contraction (including direct two-side Join and nonprojected global/tree aggregates). Delete the three superseded paths `eval_global_join1213`, `eval_global_tree1214`, `eval_group_join1111`; no legacy routing or duplicate implementation. Remove the absorbed-linear requirement/switch. The independent cold contraction does not consult the hot graph. Count conversion no longer clones exact-natural coefficients into a temporary ExactCount. Existing non-Join/other ordinary evaluator behavior remains.
- `parts/relational_tests.rs`: 32 classes, three source occurrences per class; exact cancellation 1e300, 1, -1e300; delete whole class, signed magnitude edit, insert new matched class; four projected column patterns (empty, single side, two sides, duplicate column), Count / Sum left / Sum right. Independent finite Join enumeration + finite grouping result comparison for both hot and cold before/after. Exact and one-byte-short byte budgets, pinned preservation, retry. 12 cases on B (nine hot cases on A). C does not change kernel-query.

## Scope and decisions

Requested-layout admission covers the named owners, not measured heap, allocator capacity/overhead, all coefficient allocations, all graph/identity/row constructors, resident backing, concurrent previews, validation or comparison work. Common independent cold contraction remains measured without a production hard cap; no claim that hot acceptance implies a finite cold limit. Removing duplicate specialized cold implementations may change cold allocation/time profiles; original acceptance is checked by the actual ledger below, not by an asserted universal performance improvement. No cap raise, fallback, SQL route, disk format or backward-compatibility additions. #17 unchanged.

## Candidate C — outstanding covered suffix debt in the existing replay owner

`direct_relation_root.rs`, `runtime_impl/durable/admission1090.rs`: each private preview retains its covered peak; the existing `OrderedQueryLeaseReplay1107` owns the checked sum for outstanding admitted steps. Ordinary and private group pins receive remaining covered bytes; the actual `OccurrenceWork1105` limits the new preview before covered allocations. Live admission independently checks the remaining amount before physical-page reservation; commit charges the exact preview peak; exact synchronized prefix retirement refunds that prefix only. Bootstrap catch-up uses the same remaining-byte limit. No second owner, and no new WAL field. Existing numerical 16 MiB ceiling now also applies to the sum of covered peak reservations for the outstanding suffix, independently of physical I/O bytes and logical work. It may conservatively reject earlier admissible long suffixes because peak includes transient memory not retained, and excludes untracked allocation categories. The direct synthetic replay test verifies arithmetic and pinned clone, not a physical 16 MiB heap proof. C shares B's identical query code/unit oracle results.

Before graph activation, Building still has only per-record shallow capture plus logical and wire envelopes; no proof that an accepted Building suffix will fit covered catch-up. C can fail activation when the new aggregate policy is exhausted. This does not roll back an already acknowledged source write; it is a migration admission/activation failure, not a proved positive-progress contract. Retired graph state becomes the resident anchor; in-flight old pins and deallocation after refund are not counted. The proof is strictly the sum of covered per-step peaks for the currently owned admitted suffix, not all live memory or concurrent writers. Need a source-derived Building reservation and reconciliation plus actual retained backing and hot-to-cold admissibility; no gate promotion.

## Actual validation

Rust 1.100.0 offline locked, check -j2 / test -j1; CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_CODEGEN_UNITS=256; 4 GiB cgroup. Input manifest: all 5,274 entries verified before editing. A first compile error (borrowed join-key lookup) fixed, A full type check and nine-case hot oracle succeeded. B full original plan + runtime harness type check succeeded, 47.45 s. C first check command rejected duplicate --tests before compilation; corrected command fully type checked original harness in 36.35 s. 6 original source files changed; 5268 other originals byte-identical after temporary scoped test registrations were restored. Plan allocation-probe enabled.

### Exact boundaries B (same kernel-query source on C)

```
test relational_tests::cont1249_group_join_exact_admission ... CONT1249_GROUP_JOIN columns=[] measure=None classes=32 bootstrap=117552 signed=21456 cold=[40496, 41016] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[] measure=Some(2) classes=32 bootstrap=126048 signed=21456 cold=[49712, 50520] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[] measure=Some(5) classes=32 bootstrap=126048 signed=21568 cold=[49712, 50600] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[0] measure=None classes=32 bootstrap=177984 signed=32288 cold=[60648, 60928] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[0] measure=Some(2) classes=32 bootstrap=191040 signed=32560 cold=[80224, 80792] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[0] measure=Some(5) classes=32 bootstrap=191040 signed=33856 cold=[84256, 85384] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[4, 1] measure=None classes=32 bootstrap=161040 signed=25800 cold=[57640, 57920] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[4, 1] measure=Some(2) classes=32 bootstrap=171848 signed=25936 cold=[70496, 71064] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[4, 1] measure=Some(5) classes=32 bootstrap=171848 signed=26608 cold=[70496, 71624] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[3, 0, 3] measure=None classes=32 bootstrap=191296 signed=32800 cold=[84616, 84896] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[3, 0, 3] measure=Some(2) classes=32 bootstrap=204352 signed=33072 cold=[104160, 104728] exact=true one_short=true pinned=true PASS
CONT1249_GROUP_JOIN columns=[3, 0, 3] measure=Some(5) classes=32 bootstrap=204352 signed=34560 cold=[100128, 101256] exact=true one_short=true pinned=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 433 filtered out; finished in 0.43s
```

### Unit/integration ledger B (unchanged on C)

```
START kernel_query-f43229c03ea9147f 2026-12-02T18:01:59Z
kernel_query-f43229c03ea9147f exit=0 test result: ok. 413 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 94.51s
START kernel_persistent-215cb7eaf377c98f 2026-12-02T18:03:34Z
kernel_persistent-215cb7eaf377c98f exit=0 test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.79s
START kernel_semantics-4914fa600c44a64a 2026-12-02T18:03:47Z
kernel_semantics-4914fa600c44a64a exit=0 test result: ok. 107 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.60s
START kernel_aggregate-a59c58dfabc96279 2026-12-02T18:03:48Z
kernel_aggregate-a59c58dfabc96279 exit=0 test result: ok. 15 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.15s
START cont301_source_certified_successor-d2b0b3ff4780b75b 2026-12-02T18:03:48Z
cont301_source_certified_successor-d2b0b3ff4780b75b exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
START rnd61_join_count_oracle-53a87ec4555505e5 2026-12-02T18:03:48Z
rnd61_join_count_oracle-53a87ec4555505e5 exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
DONE
```

### Physical harness candidate B (8 completed passing filters, 0 other results)

```
    Finished `test` profile [unoptimized] target(s) in 2m 38s
	Elapsed (wall clock) time (h:mm:ss or m:ss): 2:38.37
	Maximum resident set size (kbytes): 3034924
	Exit status: 0
START cont1111_factorized_group_join_durable 2026-12-02T18:04:11Z
cont1111_factorized_group_join_durable exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 417 filtered out; finished in 11.09s
START cont1212_weighted_physical_sum_rolling_n4096 2026-12-02T18:04:22Z
cont1212_weighted_physical_sum_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 417 filtered out; finished in 22.35s
START cont1236_integrated_source_crash_matrix 2026-12-02T18:04:45Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 417 filtered out; finished in 7.15s
START cont1236_integrated_migration_crash_matrix 2026-12-02T18:04:52Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 417 filtered out; finished in 10.61s
START cont1213_multiway_global_rolling_n4096 2026-12-02T18:05:03Z
cont1213_multiway_global_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 417 filtered out; finished in 29.97s
START cont1214_tree_global_rolling_n4096 2026-12-02T18:05:32Z
cont1214_tree_global_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 417 filtered out; finished in 30.02s
START cont1242_unordered_tree_rolling_n4096 2026-12-02T18:06:03Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 417 filtered out; finished in 110.49s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T18:07:53Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 417 filtered out; finished in 51.54s
DONE
```

`cont1111_factorized_group_join_durable` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(1128150) message_peak=5232 covered_peak=5232 visits=3848
CONT1244_COLD_QUERY relation=SemanticId(1128250) message_peak=5232 covered_peak=5232 visits=3848
CONT1244_COLD_QUERY relation=SemanticId(1128250) message_peak=5232 covered_peak=5232 visits=3848
CONT1244_COLD_QUERY relation=SemanticId(1128050) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128050) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128150) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128150) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128250) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128250) message_peak=5472 covered_peak=5472 visits=4617
```

`cont1212_weighted_physical_sum_rolling_n4096` bootstrap covered-layout diagnostics (not heap):

```
CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=57377 residual_work=0 shared_nodes=2 initial_payload=16385 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=6747840 residual_covered_scratch_peak=0 initial_normalization_peak=0 residual_normalization_peak=0 initial_key_backing_reserved=800 residual_key_backing_reserved=0 initial_message_peak=5043504 residual_message_peak=0
```

`cont1212_weighted_physical_sum_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2213151) message_peak=9256 covered_peak=9256 visits=36887
CONT1244_COLD_QUERY relation=SemanticId(2213150) message_peak=9256 covered_peak=9256 visits=20492
CONT1244_COLD_QUERY relation=SemanticId(2213151) message_peak=9256 covered_peak=9256 visits=36887
CONT1212_WEIGHTED_PHYSICAL_SUM mode=1 n=4096 attempts=3 ms=5224.118 PASS
CONT1244_COLD_QUERY relation=SemanticId(2213250) message_peak=9256 covered_peak=9256 visits=20492
CONT1244_COLD_QUERY relation=SemanticId(2213251) message_peak=9256 covered_peak=9256 visits=36887
CONT1244_COLD_QUERY relation=SemanticId(2213250) message_peak=9256 covered_peak=9256 visits=20492
CONT1244_COLD_QUERY relation=SemanticId(2213251) message_peak=9256 covered_peak=9256 visits=36887
CONT1212_WEIGHTED_PHYSICAL_SUM mode=2 n=4096 attempts=3 ms=6170.058 PASS
```

`cont1236_integrated_source_crash_matrix` integrated PASS scenario markers: 30.

`cont1236_integrated_source_crash_matrix` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=true point=uncertain committed=true migrated=false PASS
```

`cont1236_integrated_migration_crash_matrix` integrated PASS scenario markers: 42.

`cont1236_integrated_migration_crash_matrix` selected output:

```
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_commit committed=true migrated=true PASS
```

`cont1213_multiway_global_rolling_n4096` bootstrap covered-layout diagnostics (not heap):

```
CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=110665 residual_work=0 shared_nodes=6 initial_payload=24576 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=9462856 residual_covered_scratch_peak=0 initial_normalization_peak=0 residual_normalization_peak=0 initial_key_backing_reserved=960 residual_key_backing_reserved=0 initial_message_peak=6906952 residual_message_peak=0
```

`cont1213_multiway_global_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2214152) message_peak=9352 covered_peak=9352 visits=86064
CONT1213_MULTIWAY_GLOBAL mode=1 n=4096 attempts=3 ms=6583.402 PASS
CONT1244_COLD_QUERY relation=SemanticId(2214250) message_peak=9352 covered_peak=9352 visits=28688
CONT1244_COLD_QUERY relation=SemanticId(2214251) message_peak=9352 covered_peak=9352 visits=57376
CONT1244_COLD_QUERY relation=SemanticId(2214252) message_peak=9352 covered_peak=9352 visits=86064
CONT1244_COLD_QUERY relation=SemanticId(2214250) message_peak=9352 covered_peak=9352 visits=28688
CONT1244_COLD_QUERY relation=SemanticId(2214251) message_peak=9352 covered_peak=9352 visits=57376
CONT1244_COLD_QUERY relation=SemanticId(2214252) message_peak=9352 covered_peak=9352 visits=86064
CONT1213_MULTIWAY_GLOBAL mode=2 n=4096 attempts=3 ms=8650.837 PASS
```

`cont1214_tree_global_rolling_n4096` bootstrap covered-layout diagnostics (not heap):

```
CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=159884 residual_work=0 shared_nodes=6 initial_payload=24588 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=9462856 residual_covered_scratch_peak=0 initial_normalization_peak=0 residual_normalization_peak=0 initial_key_backing_reserved=1728 residual_key_backing_reserved=0 initial_message_peak=6906952 residual_message_peak=0
```

`cont1214_tree_global_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2215152) message_peak=10896 covered_peak=10896 visits=86070
CONT1214_TREE_GLOBAL mode=1 n=4096 attempts=3 ms=6467.789 PASS
CONT1244_COLD_QUERY relation=SemanticId(2215250) message_peak=10896 covered_peak=10896 visits=28691
CONT1244_COLD_QUERY relation=SemanticId(2215251) message_peak=10896 covered_peak=10896 visits=57382
CONT1244_COLD_QUERY relation=SemanticId(2215252) message_peak=10896 covered_peak=10896 visits=86070
CONT1244_COLD_QUERY relation=SemanticId(2215250) message_peak=10896 covered_peak=10896 visits=28691
CONT1244_COLD_QUERY relation=SemanticId(2215251) message_peak=10896 covered_peak=10896 visits=57382
CONT1244_COLD_QUERY relation=SemanticId(2215252) message_peak=10896 covered_peak=10896 visits=86070
CONT1214_TREE_GLOBAL mode=2 n=4096 attempts=3 ms=8857.811 PASS
```

`cont1242_unordered_tree_rolling_n4096` bootstrap covered-layout diagnostics (not heap):

```
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
```

`cont1242_unordered_tree_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2242252) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242253) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242254) message_peak=30888 covered_peak=30888 visits=254124
CONT1244_COLD_QUERY relation=SemanticId(2242250) message_peak=27720 covered_peak=27720 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2242251) message_peak=30888 covered_peak=30888 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2242252) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242253) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242254) message_peak=30888 covered_peak=30888 visits=254124
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=33252.806 PASS
```

`cont1115_bootstrap_physical_budget_revokes` selected output:

```
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=140474498 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144050) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=154227469 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144150) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=127758000 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144250) message_peak=0 covered_peak=0 visits=0
```

### Physical harness candidate C (10 completed passing filters, 0 other results)

```
    Finished `test` profile [unoptimized] target(s) in 1m 11s
	Elapsed (wall clock) time (h:mm:ss or m:ss): 1:11.34
	Maximum resident set size (kbytes): 3018840
	Exit status: 0
START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-02T18:09:20Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 0.00s
START cont1236_integrated_source_crash_matrix 2026-12-02T18:09:20Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 7.64s
START cont1236_integrated_migration_crash_matrix 2026-12-02T18:09:28Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 10.98s
START cont1212_weighted_physical_sum_rolling_n4096 2026-12-02T18:09:39Z
cont1212_weighted_physical_sum_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 20.57s
START cont1111_factorized_group_join_durable 2026-12-02T18:09:59Z
cont1111_factorized_group_join_durable exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 10.29s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T18:10:10Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 53.40s
START cont1242_unordered_tree_rolling_n4096 2026-12-02T18:11:03Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 106.54s
START cont1237_group_rolling_writers_matrix 2026-12-02T18:12:49Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 8.19s
START cont1213_multiway_global_rolling_n4096 2026-12-02T18:12:58Z
cont1213_multiway_global_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 29.67s
START cont1214_tree_global_rolling_n4096 2026-12-02T18:13:27Z
cont1214_tree_global_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 29.64s
DONE
```

```
test direct_relation_root::cont1106_private_placement_tests::cont1249_covered_suffix_debt_retires_exact_prefix ... CONT1249_COVERED_SUFFIX cap=16777216 exact=true one_short=true pinned=true refund=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 418 filtered out; finished in 0.00s
```

`cont1249_covered_suffix_debt_retires_exact_prefix` selected output:

```
test direct_relation_root::cont1106_private_placement_tests::cont1249_covered_suffix_debt_retires_exact_prefix ... CONT1249_COVERED_SUFFIX cap=16777216 exact=true one_short=true pinned=true refund=true PASS
```

`cont1236_integrated_source_crash_matrix` integrated PASS scenario markers: 30.

`cont1236_integrated_source_crash_matrix` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=true point=uncertain committed=true migrated=false PASS
```

`cont1236_integrated_migration_crash_matrix` integrated PASS scenario markers: 42.

`cont1236_integrated_migration_crash_matrix` selected output:

```
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_commit committed=true migrated=true PASS
```

`cont1212_weighted_physical_sum_rolling_n4096` bootstrap covered-layout diagnostics (not heap):

```
CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=57377 residual_work=0 shared_nodes=2 initial_payload=16385 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=6747840 residual_covered_scratch_peak=0 initial_normalization_peak=0 residual_normalization_peak=0 initial_key_backing_reserved=800 residual_key_backing_reserved=0 initial_message_peak=5043504 residual_message_peak=0
```

`cont1212_weighted_physical_sum_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2213151) message_peak=9256 covered_peak=9256 visits=36887
CONT1244_COLD_QUERY relation=SemanticId(2213150) message_peak=9256 covered_peak=9256 visits=20492
CONT1244_COLD_QUERY relation=SemanticId(2213151) message_peak=9256 covered_peak=9256 visits=36887
CONT1212_WEIGHTED_PHYSICAL_SUM mode=1 n=4096 attempts=3 ms=4384.091 PASS
CONT1244_COLD_QUERY relation=SemanticId(2213250) message_peak=9256 covered_peak=9256 visits=20492
CONT1244_COLD_QUERY relation=SemanticId(2213251) message_peak=9256 covered_peak=9256 visits=36887
CONT1244_COLD_QUERY relation=SemanticId(2213250) message_peak=9256 covered_peak=9256 visits=20492
CONT1244_COLD_QUERY relation=SemanticId(2213251) message_peak=9256 covered_peak=9256 visits=36887
CONT1212_WEIGHTED_PHYSICAL_SUM mode=2 n=4096 attempts=3 ms=6161.360 PASS
```

`cont1111_factorized_group_join_durable` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(1128150) message_peak=5232 covered_peak=5232 visits=3848
CONT1244_COLD_QUERY relation=SemanticId(1128250) message_peak=5232 covered_peak=5232 visits=3848
CONT1244_COLD_QUERY relation=SemanticId(1128250) message_peak=5232 covered_peak=5232 visits=3848
CONT1244_COLD_QUERY relation=SemanticId(1128050) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128050) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128150) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128150) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128250) message_peak=5472 covered_peak=5472 visits=4617
CONT1244_COLD_QUERY relation=SemanticId(1128250) message_peak=5472 covered_peak=5472 visits=4617
```

`cont1115_bootstrap_physical_budget_revokes` selected output:

```
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=167155266 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144050) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=205678713 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144150) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=132787023 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144250) message_peak=0 covered_peak=0 visits=0
```

`cont1242_unordered_tree_rolling_n4096` bootstrap covered-layout diagnostics (not heap):

```
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
```

`cont1242_unordered_tree_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2242252) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242253) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242254) message_peak=30888 covered_peak=30888 visits=254124
CONT1244_COLD_QUERY relation=SemanticId(2242250) message_peak=27720 covered_peak=27720 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2242251) message_peak=30888 covered_peak=30888 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2242252) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242253) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242254) message_peak=30888 covered_peak=30888 visits=254124
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=31565.606 PASS
```

`cont1237_group_rolling_writers_matrix` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2239913) message_peak=0 covered_peak=0 visits=0
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=32.595 credit=(248, 4056, 8384128, 1047568) PASS
CONT1244_COLD_QUERY relation=SemanticId(2239914) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2239915) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2239916) message_peak=0 covered_peak=0 visits=0
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=84 elapsed_ms=301.206 credit=(224, 3936, 8370640, 1041472) PASS
CONT1244_COLD_QUERY relation=SemanticId(2239926) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2239927) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2239928) message_peak=0 covered_peak=0 visits=0
```

`cont1213_multiway_global_rolling_n4096` bootstrap covered-layout diagnostics (not heap):

```
CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=110665 residual_work=0 shared_nodes=6 initial_payload=24576 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=9462856 residual_covered_scratch_peak=0 initial_normalization_peak=0 residual_normalization_peak=0 initial_key_backing_reserved=960 residual_key_backing_reserved=0 initial_message_peak=6906952 residual_message_peak=0
```

`cont1213_multiway_global_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2214152) message_peak=9352 covered_peak=9352 visits=86064
CONT1213_MULTIWAY_GLOBAL mode=1 n=4096 attempts=3 ms=6636.719 PASS
CONT1244_COLD_QUERY relation=SemanticId(2214250) message_peak=9352 covered_peak=9352 visits=28688
CONT1244_COLD_QUERY relation=SemanticId(2214251) message_peak=9352 covered_peak=9352 visits=57376
CONT1244_COLD_QUERY relation=SemanticId(2214252) message_peak=9352 covered_peak=9352 visits=86064
CONT1244_COLD_QUERY relation=SemanticId(2214250) message_peak=9352 covered_peak=9352 visits=28688
CONT1244_COLD_QUERY relation=SemanticId(2214251) message_peak=9352 covered_peak=9352 visits=57376
CONT1244_COLD_QUERY relation=SemanticId(2214252) message_peak=9352 covered_peak=9352 visits=86064
CONT1213_MULTIWAY_GLOBAL mode=2 n=4096 attempts=3 ms=8720.881 PASS
```

`cont1214_tree_global_rolling_n4096` bootstrap covered-layout diagnostics (not heap):

```
CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=159884 residual_work=0 shared_nodes=6 initial_payload=24588 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=9462856 residual_covered_scratch_peak=0 initial_normalization_peak=0 residual_normalization_peak=0 initial_key_backing_reserved=1728 residual_key_backing_reserved=0 initial_message_peak=6906952 residual_message_peak=0
```

`cont1214_tree_global_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2215152) message_peak=10896 covered_peak=10896 visits=86070
CONT1214_TREE_GLOBAL mode=1 n=4096 attempts=3 ms=6408.055 PASS
CONT1244_COLD_QUERY relation=SemanticId(2215250) message_peak=10896 covered_peak=10896 visits=28691
CONT1244_COLD_QUERY relation=SemanticId(2215251) message_peak=10896 covered_peak=10896 visits=57382
CONT1244_COLD_QUERY relation=SemanticId(2215252) message_peak=10896 covered_peak=10896 visits=86070
CONT1244_COLD_QUERY relation=SemanticId(2215250) message_peak=10896 covered_peak=10896 visits=28691
CONT1244_COLD_QUERY relation=SemanticId(2215251) message_peak=10896 covered_peak=10896 visits=57382
CONT1244_COLD_QUERY relation=SemanticId(2215252) message_peak=10896 covered_peak=10896 visits=86070
CONT1214_TREE_GLOBAL mode=2 n=4096 attempts=3 ms=8758.858 PASS
```

Only completed passing filters count. B results are not silently attributed to C: B and C have identical query source, but different physical admission. Any scheduled filter absent from the relevant completed ledger was not recertified on that candidate. Full original harness type-checked; scoped physical registration is not the whole-workspace test suite.

## Remaining mandatory ZDM

#14: complete source-derived Building byte/affected-work reservation before acknowledging source records under a lease, reconcile to Staged actual covered transition debt, include resident/transient/output backing, untracked constructors and coefficient/validation/comparison work, and prove a compatible finite independent cold recovery admission. Do not equate physical wire bytes or logical terms to heap. Preserve original 31×300 KiB physical bootstrap/revoke and original N4096 scenarios. No optional Rank or grammar expansions. #17: epoch archive reads/drop pins off-turn, migration packing/live authority/retry/append/sync, hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final changes.
