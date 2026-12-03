# CONT1248 — owner retirement and nonprojected aggregate admission

Candidate B; input CONT1247 B. Start observed 2026-12-02T17:25:53Z; evidence cutoff 2026-12-02T17:45:36.980998+00:00, 19m 43s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion. Rust 1.100.0 offline locked, check -j2, test -j1; CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, 4 GiB cgroup. Input archive SHA-256 60cbaf0f676a37a69e34737da65d51bb452807f57255e90db739a0497840f4b9; all 5272 original manifest entries verified before editing.

## Production changes

- `kernel-query/src/differential_program/tree_group1216.rs`: existing hot COW settlement now uses signed structural layout change, not only positive growth. With predecessor pinned, reserve copy path + private insertion/deletion bound, settle to copy path + signed reachable layout delta. Selected temporary modified/touched/separator frontier trees retired after destruction. Exact sum/coefficients reserve requested limb growth before allocation and settle retained capacity after replacement. Shared class keys reused where available. Lookup-only canonical-key reserves restored only where resulting object does not own those temporary keys. This is scoped structural requested-layout settlement, not exact nested K/V backing or complete allocator lifetime accounting.
- `kernel-query/src/differential_program/ordered_occurrence1105.rs`: selected temporary projected debt frontier/transition reservations and uniquely retired coefficients released; debt temporary no-op/zero natural release and operand key reuse. Ordinary State.sums now holds Arc exact sums, accounts new clone/limbs and refunds retired unique backing. GlobalJoinClass1213 and TreeRoleState1214 use shared coefficient backing; existing common COW/limb ledger covers count/measure classes, role/posting/message tables, modified/touched/frontier maps and root aggregate state. Temporary exact contraction layouts derived from number of input roles and finite F64 magnitude (2098 bits), with conservative overlap margin; not from potential joined output mass. New root count changes reserve capacity before addition on private state. No additional physical owner, fallback, format or cap raise.
- `kernel-aggregate/src/lib.rs`: exact count and exact sum capacity/bit-length accessors and exact count reservation support used by the existing ledger.
- `kernel-persistent/src/ordered.rs`: prior independent reachable union page/route address oracle strengthened to check signed growth bound on 8192 randomized edits with pins; additionally deletes full successor under retained predecessor and older pin for 32 epochs, checks nonnegative cumulative structural charge.
- `kernel-query/src/parts/relational_tests.rs`: independent four-case nonprojected global/chain Join Count/Sum oracle, 32 classes / 3 roles / 3 rows per class, independent finite output, whole-class removal and signed measure edit, exact/one-short rejection and pinned retry. New private-page/sum/debt retirement test lives alongside ordered occurrence implementation; 8 full fill/delete cycles, pinned deletions, exact sum/debt edits; previous oracles retained.

## Scope and limitations

Existing 16 MiB covered policy unchanged. Signed COW layout settlement assumes predecessor roots remain pinned for the private graph transition. Some shared backing, retired root/row/identity/witness buffers and other owners remain conservative or uncovered. This is not a total requested allocator traffic, heap live/peak or process-wide bound. No claim that all strong-count-based allocations across arbitrary graph owners are exactly attributed. Nonmemo failure drops private candidate before restoring scoped checkpoints; failed shared forest memo remains disposable. Independent cold recovery still measuring rather than subject to a newly imposed finite ceiling. No finite hot-to-cold implication; not a complete Building/Staged source-bound memory/affected-work reservation. Remaining original grammar only if actual acceptance fails. #17 unchanged. Candidate A implemented retirement/ordinary sums, passed prior four edge oracles, new retirement oracle and unit suite (411 Query); B adds common global/tree aggregate owners, reruns original full harness check, edge and unit tests. No whole-workspace suite.

## Actual validation

Full original kernel-plan + cfmd-runtime type check (allocation-probe): exit 0, 48.86 s. Full unit test build: exit 0. Scoped physical harness build: exit 0. Original harness restored; all 5267 other original manifest files byte-identical.

```
    Finished `test` profile [unoptimized] target(s) in 2m 08s
	Elapsed (wall clock) time (h:mm:ss or m:ss): 2:08.40
	Maximum resident set size (kbytes): 3013844
	Exit status: 0
```

### Exact boundary and lifetime oracles (B)

```
test differential_program::ordered_occurrence1105::cont1248_owner_retirement::private_page_and_coefficient_reuse1248 ... CONT1248_RETIREMENT page_edits=16384 pinned_deletes=1024 sum_edits=512 debt_edits=256 page_peak=45792 live=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 432 filtered out; finished in 0.03s
test relational_tests::cont1242_nested_normalization_admission ... CONT1242_NORMALIZATION capture=112 nested_sort=1328 combined=11688 signed_combined=12264 exact=true one_short=true signed_retry=true pinned_unchanged=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 432 filtered out; finished in 0.00s
test relational_tests::cont1245_hot_message_forest_exact_admission ... CONT1245_HOT_MESSAGE_FOREST roots=2 classes=64 bootstrap=873688 message=727256 visits=8274 signed=72600 signed_message=70888 signed_visits=250 exact=true one_short=true pinned_retry=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 432 filtered out; finished in 0.12s
test relational_tests::cont1246_compound_debt_exact_admission ... CONT1246_COMPOUND_DEBT classes=12 hot=202480 hot_message=180976 signed=34856 signed_message=34568 cold=[152384, 147568] exact=true one_short=true pinned_retry=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 432 filtered out; finished in 4.98s
test relational_tests::cont1247_generic_output_fibers_exact_admission ... CONT1247_GENERIC_OUTPUT classes=32 bootstrap=93352 signed=36616 exact=true one_short=true same_ledger_retry=true placement=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 432 filtered out; finished in 0.01s
test relational_tests::cont1248_nonprojected_aggregate_exact_admission ... CONT1248_AGGREGATE chain=false sum=false classes=32 bootstrap=171400 signed=17872 exact=true one_short=true pinned=true PASS
CONT1248_AGGREGATE chain=false sum=true classes=32 bootstrap=180232 signed=17872 exact=true one_short=true pinned=true PASS
CONT1248_AGGREGATE chain=true sum=false classes=32 bootstrap=223360 signed=32816 exact=true one_short=true pinned=true PASS
CONT1248_AGGREGATE chain=true sum=true classes=32 bootstrap=232056 signed=32784 exact=true one_short=true pinned=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 432 filtered out; finished in 0.08s
test ordered::sparse_batch_proofs::cont1245_cow_path_reservations_cover_reachable_union ... CONT1245_COW_UNION edits=8192 max_growth=840 max_reserved=1488 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 75 filtered out; finished in 4.26s
```

### Unit/integration ledger

```
START kernel_query-f43229c03ea9147f 2026-12-02T17:39:27Z
kernel_query-f43229c03ea9147f exit=0 test result: ok. 412 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 95.58s
START kernel_persistent-215cb7eaf377c98f 2026-12-02T17:41:03Z
kernel_persistent-215cb7eaf377c98f exit=0 test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.07s
START kernel_semantics-4914fa600c44a64a 2026-12-02T17:41:19Z
kernel_semantics-4914fa600c44a64a exit=0 test result: ok. 107 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.70s
START kernel_aggregate-a59c58dfabc96279 2026-12-02T17:41:19Z
kernel_aggregate-a59c58dfabc96279 exit=0 test result: ok. 15 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.15s
START cont301_source_certified_successor-d2b0b3ff4780b75b 2026-12-02T17:41:20Z
cont301_source_certified_successor-d2b0b3ff4780b75b exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
START rnd61_join_count_oracle-53a87ec4555505e5 2026-12-02T17:41:20Z
rnd61_join_count_oracle-53a87ec4555505e5 exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
DONE
```

### Physical regression ledger (6 completed passing filters; 0 empty; 0 failing)

```
START cont1236_integrated_source_crash_matrix 2026-12-02T17:41:37Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 7.72s
START cont1236_integrated_migration_crash_matrix 2026-12-02T17:41:45Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 11.18s
START cont1213_multiway_global_rolling_n4096 2026-12-02T17:41:56Z
cont1213_multiway_global_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 30.46s
START cont1214_tree_global_rolling_n4096 2026-12-02T17:42:27Z
cont1214_tree_global_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 29.51s
START cont1242_unordered_tree_rolling_n4096 2026-12-02T17:42:56Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 106.82s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T17:44:43Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 414 filtered out; finished in 50.94s
DONE
```

Only completed passing filters count. Remaining scheduled filters not recertified if not present in the completed ledger. Scoped registration (not all plan tests executed). The original harness was fully type-checked before scoping.

Actual integrated scenario markers: source 30, migration 42.

`cont1236_integrated_source_crash_matrix` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_body committed=false migrated=false PASS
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

`cont1236_integrated_migration_crash_matrix` selected output:

```
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1244_COLD_QUERY relation=SemanticId(200) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(201) message_peak=0 covered_peak=0 visits=0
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

cont1213_multiway_global_rolling_n4096 nonzero bootstrap counters (covered policy 16,777,216 bytes, not a whole-heap bound):

```
CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=110665 residual_work=0 shared_nodes=6 initial_payload=24576 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=9462856 residual_covered_scratch_peak=0 initial_normalization_peak=0 residual_normalization_peak=0 initial_key_backing_reserved=960 residual_key_backing_reserved=0 initial_message_peak=6906952 residual_message_peak=0
```

`cont1213_multiway_global_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2214152) message_peak=9352 covered_peak=9352 visits=28688
CONT1244_COLD_QUERY relation=SemanticId(2214150) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2214151) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2214152) message_peak=9352 covered_peak=9352 visits=28688
CONT1213_MULTIWAY_GLOBAL mode=1 n=4096 attempts=3 ms=6625.212 PASS
CONT1244_COLD_QUERY relation=SemanticId(2214250) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2214251) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2214252) message_peak=9352 covered_peak=9352 visits=28688
CONT1244_COLD_QUERY relation=SemanticId(2214250) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2214251) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2214252) message_peak=9352 covered_peak=9352 visits=28688
CONT1213_MULTIWAY_GLOBAL mode=2 n=4096 attempts=3 ms=8974.273 PASS
```

cont1214_tree_global_rolling_n4096 nonzero bootstrap counters (covered policy 16,777,216 bytes, not a whole-heap bound):

```
CONT1231_QUERY_FOREST roots=3 unique_initial=3 initial_work=159884 residual_work=0 shared_nodes=6 initial_payload=24588 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=9462856 residual_covered_scratch_peak=0 initial_normalization_peak=0 residual_normalization_peak=0 initial_key_backing_reserved=1728 residual_key_backing_reserved=0 initial_message_peak=6906952 residual_message_peak=0
```

`cont1214_tree_global_rolling_n4096` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2215152) message_peak=9352 covered_peak=9352 visits=28688
CONT1244_COLD_QUERY relation=SemanticId(2215150) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2215151) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2215152) message_peak=9352 covered_peak=9352 visits=28688
CONT1214_TREE_GLOBAL mode=1 n=4096 attempts=3 ms=6411.111 PASS
CONT1244_COLD_QUERY relation=SemanticId(2215250) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2215251) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2215252) message_peak=9352 covered_peak=9352 visits=28688
CONT1244_COLD_QUERY relation=SemanticId(2215250) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2215251) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2215252) message_peak=9352 covered_peak=9352 visits=28688
CONT1214_TREE_GLOBAL mode=2 n=4096 attempts=3 ms=8497.993 PASS
```

cont1242_unordered_tree_rolling_n4096 nonzero bootstrap counters (covered policy 16,777,216 bytes, not a whole-heap bound):

```
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
```

`cont1242_unordered_tree_rolling_n4096` selected output:

```
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=26162.408 PASS
CONT1244_COLD_QUERY relation=SemanticId(2242250) message_peak=27720 covered_peak=27720 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2242251) message_peak=30888 covered_peak=30888 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2242252) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242253) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242254) message_peak=30888 covered_peak=30888 visits=254124
CONT1244_COLD_QUERY relation=SemanticId(2242250) message_peak=27720 covered_peak=27720 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2242251) message_peak=30888 covered_peak=30888 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2242252) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242253) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242254) message_peak=30888 covered_peak=30888 visits=254124
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=32017.581 PASS
```

`cont1115_bootstrap_physical_budget_revokes` selected output:

```
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=140268990 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144050) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=159163237 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144150) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=148720681 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144250) message_peak=0 covered_peak=0 visits=0
```

## Remaining mandatory ZDM

#14: remaining nonprojected common aggregate/coefficients (`JoinGroups1111`/`GroupMeasure1111` nested tables, representatives, exact arithmetic and temporary touched rosters), uncovered constructors/limbs and recursive/eager cold output, exact lifetime/concurrent accounting, validation/compare work, explicit source-bound Building/Staged admission and a hot-to-cold admissibility implication. `NonlinearAdmission1107::preview` currently checks per-record shallow capture at Building and uses `forest_bound1234` for logical work and output. Extend the existing contract with source-derived byte envelope, not a conflation with logical/physical wire credits; preserve original 31x300KiB physical bootstrap/revoke and original N4096 cases. Do not equate requested layout to physical heap or cumulative reservation to live bytes. Stop optional grammar and Rank specializations. #17 unchanged: archive reads/drop pins, residual migration packing/live authority/retry/append/sync, hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final changes.
