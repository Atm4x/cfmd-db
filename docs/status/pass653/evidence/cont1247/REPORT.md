# CONT1247 — common Output/Fibers admission

Candidate B; input CONT1246 C. Start observed 2026-12-02T16:43:31Z; evidence cutoff 2026-12-02T17:03:23.793855+00:00, 19m 52s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion. Rust 1.100.0 offline locked, check -j2, test -j1; CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, 4 GiB cgroup. Input archive SHA-256 1dbebd4554f06233e16135543098c1ad143d8e9ef8a8ce9d62eb294c38f057d4; all 5270 manifest entries verified before editing.

## Production changes

- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`: replaces private Desired BTreeMap with existing allocator-aware PersistentOrdMap. Both Output indexes and Delta backing charged via existing hot COW/layout helpers; geometric vector growth reserves new capacity before allocation and releases prior backing after replacement. Temporary Desired suppression roster and table pages accounted. Fibers nested maps/touched classes charged; canonical class backing reused rather than independently retained. Generic Scan, selected Project, Union and Join row/identity/order, Group row and Top order constructors now account selected layouts. Generic linear/union/rank-blocker arrays, State and placement COW/birth roster charged. NodeDeltas, NodeDebtChanges and tokens use private allocator-aware trees; ForestMemo dependency arrays and entry growth charged, same shared transition backing reused. Advance returns shared Delta; bootstrap avoids redundant clone of root Delta. Nonmemo retired unique transitions and maps release scoped reserve; signed export copy charged. Nonmemo private failed advance restores byte reservation checkpoints after dropping graph; logical work is not refunded. Failed forest memo candidate must be discarded, not reused as a whole-forest rollback.
- `crates/kernel-query/src/differential_program/tree_group1216.rs`: selected projected root row/key and Desired creation routed through existing ledger.
- `crates/kernel-query/src/parts/relational_tests.rs`: independent generic Union -> Group -> TopK 32-class bootstrap and signed delete/update/insert oracle against eager model, stable placement, pinned roots, exact/one-short admission and reuse of ledger after nonmemo rejection. Prior nested normalization oracle now separately measures combined bootstrap and signed boundaries because new owners are included; independent 1328-byte normalization scratch and key backing assertions retained. Other original oracles retained.

## Scope and limitations

Existing 16 MiB covered policy unchanged; no fallback, new persistent state, owner, storage format or cap raise. This is coverage of selected requested layouts, not a measured heap high-water or full query bound. Some cumulative COW/owner reservations retain charges after retirement and can conservatively reject larger requests. Not all generic constructors/recursive rank, output backing, nonprojected coefficient/aggregate and nested join owners, validation and comparison work, compiler/registry, cold recursive and eager paths, allocator overhead or concurrent peak are included. Cold recovery remains measuring rather than subject to a newly imposed finite cap; no implication from hot acceptance to finite cold admission established. Building/Staged source-derived full reservation not completed. #17 unchanged. Candidate A had two compile-time interface issues fixed, then passed query check and four exact oracles. Candidate B further uses exact dependency arrays and removes redundant bootstrap Delta cloning; final full type check and unit suites below. No separate compatibility path. No whole-workspace test suite.

## Actual validation

Full original kernel-plan + cfmd-runtime type check (allocation-probe): exit 0, 48.14 s. Full unit test build: exit 0. Scoped physical harness build: exit 0, 2m12.50s, peak RSS 3,016,996 KiB, 413 registered tests including crash worker. Original harness restored; all 5267 other original manifest files byte-identical.

### Exact boundary oracles

```
test relational_tests::cont1247_generic_output_fibers_exact_admission ... CONT1247_GENERIC_OUTPUT classes=32 bootstrap=93352 signed=42016 exact=true one_short=true same_ledger_retry=true placement=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 430 filtered out; finished in 0.01s
test relational_tests::cont1242_nested_normalization_admission ... CONT1242_NORMALIZATION capture=112 nested_sort=1328 combined=11688 signed_combined=12376 exact=true one_short=true signed_retry=true pinned_unchanged=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 430 filtered out; finished in 0.00s
test relational_tests::cont1245_hot_message_forest_exact_admission ... CONT1245_HOT_MESSAGE_FOREST roots=2 classes=64 bootstrap=967136 message=820704 visits=8274 signed=87232 signed_message=85200 signed_visits=250 exact=true one_short=true pinned_retry=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 430 filtered out; finished in 0.13s
test relational_tests::cont1246_compound_debt_exact_admission ... CONT1246_COMPOUND_DEBT classes=12 hot=214712 hot_message=193208 signed=38176 signed_message=37808 cold=[152384, 147568] exact=true one_short=true pinned_retry=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 430 filtered out; finished in 5.27s
```

### Unit/integration ledger

```
START kernel_query-f43229c03ea9147f 2026-12-02T16:55:59Z
kernel_query-f43229c03ea9147f exit=0 test result: ok. 410 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 94.17s
START kernel_persistent-215cb7eaf377c98f 2026-12-02T16:57:33Z
kernel_persistent-215cb7eaf377c98f exit=0 test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.30s
START kernel_semantics-4914fa600c44a64a 2026-12-02T16:57:43Z
kernel_semantics-4914fa600c44a64a exit=0 test result: ok. 107 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.62s
START kernel_aggregate-a59c58dfabc96279 2026-12-02T16:57:44Z
kernel_aggregate-a59c58dfabc96279 exit=0 test result: ok. 15 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.12s
START cont301_source_certified_successor-d2b0b3ff4780b75b 2026-12-02T16:57:44Z
cont301_source_certified_successor-d2b0b3ff4780b75b exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
START rnd61_join_count_oracle-53a87ec4555505e5 2026-12-02T16:57:44Z
rnd61_join_count_oracle-53a87ec4555505e5 exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
DONE
```

### Physical regression ledger (9 completed passing filters; 0 empty; 0 failing)

```
START cont1242_unordered_tree_rolling_n4096 2026-12-02T16:58:12Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 111.29s
START cont1231_compound_rank_one_survivor_query 2026-12-02T17:00:04Z
cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 34.89s
START cont1236_integrated_source_crash_matrix 2026-12-02T17:00:38Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 7.51s
START cont1236_integrated_migration_crash_matrix 2026-12-02T17:00:46Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 11.16s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T17:00:57Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 50.59s
START cont1228_typed_crossing_tree_rolling_n4096 2026-12-02T17:01:48Z
cont1228_typed_crossing_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 47.21s
START cont1106_private_graph_stable_placement_and_cold_fifo 2026-12-02T17:02:35Z
cont1106_private_graph_stable_placement_and_cold_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 1.14s
START cont1243_building_capture_layout_matches_replay 2026-12-02T17:02:36Z
cont1243_building_capture_layout_matches_replay exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 0.00s
START cont1233_compound_project_one_survivor_query 2026-12-02T17:02:36Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 36.43s
START cont1232_compound_anti_one_survivor_query 2026-12-02T17:03:13Z
STOPPED cont1232_compound_anti_one_survivor_query (time budget; no result counted)
```

Stopped at evidence cutoff. Only completed filters count; remaining scheduled filters not recertified.

Actual integrated scenario markers: source 30, migration 42.

Unordered N4096 nonzero bootstrap counters (covered policy 16,777,216 bytes, not a whole-heap bound):

```
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14265736 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11658184 residual_message_peak=0
```

`cont1242_unordered_tree_rolling_n4096` selected output:

```
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=26849.491 PASS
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
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=31691.077 PASS
```

`cont1231_compound_rank_one_survivor_query` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2301191) message_peak=44992 covered_peak=44992 visits=335506
CONT1244_COLD_QUERY relation=SemanticId(2301117) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2301190) message_peak=44992 covered_peak=44992 visits=167753
CONT1244_COLD_QUERY relation=SemanticId(2301191) message_peak=44992 covered_peak=44992 visits=335506
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1244_COLD_QUERY relation=SemanticId(2301217) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2301290) message_peak=44992 covered_peak=44992 visits=167753
CONT1244_COLD_QUERY relation=SemanticId(2301291) message_peak=44992 covered_peak=44992 visits=335506
CONT1244_COLD_QUERY relation=SemanticId(2301217) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2301290) message_peak=44992 covered_peak=44992 visits=167753
CONT1244_COLD_QUERY relation=SemanticId(2301291) message_peak=44992 covered_peak=44992 visits=335506
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
```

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

`cont1115_bootstrap_physical_budget_revokes` selected output:

```
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=161097094 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144050) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=169633043 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144150) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=136403682 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144250) message_peak=0 covered_peak=0 visits=0
```

`cont1228_typed_crossing_tree_rolling_n4096` selected output:

```
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=false mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=11776.146 PASS
CONT1244_COLD_QUERY relation=SemanticId(2228250) message_peak=22920 covered_peak=22920 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2228251) message_peak=26088 covered_peak=26088 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2228252) message_peak=26088 covered_peak=26088 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2228253) message_peak=26088 covered_peak=26088 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2228254) message_peak=26088 covered_peak=26088 visits=254124
CONT1244_COLD_QUERY relation=SemanticId(2228250) message_peak=22920 covered_peak=22920 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2228251) message_peak=26088 covered_peak=26088 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2228252) message_peak=26088 covered_peak=26088 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2228253) message_peak=26088 covered_peak=26088 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2228254) message_peak=26088 covered_peak=26088 visits=254124
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=false mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=13622.686 PASS
```

`cont1106_private_graph_stable_placement_and_cold_fifo` selected output:

```
CONT1114_PAGE_ORACLE transitions=210 native_pages=261 window_pages=136 PASS
CONT1112_PLACEMENT_ORACLE transitions=210 windows=74 barriers=39 PASS
```

`cont1233_compound_project_one_survivor_query` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2304191) message_peak=53648 covered_peak=53648 visits=630872
CONT1244_COLD_QUERY relation=SemanticId(2304117) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2304190) message_peak=53648 covered_peak=53648 visits=315436
CONT1244_COLD_QUERY relation=SemanticId(2304191) message_peak=53648 covered_peak=53648 visits=630872
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1244_COLD_QUERY relation=SemanticId(2304217) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2304290) message_peak=53648 covered_peak=53648 visits=315436
CONT1244_COLD_QUERY relation=SemanticId(2304291) message_peak=53648 covered_peak=53648 visits=630872
CONT1244_COLD_QUERY relation=SemanticId(2304217) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2304290) message_peak=53648 covered_peak=53648 visits=315436
CONT1244_COLD_QUERY relation=SemanticId(2304291) message_peak=53648 covered_peak=53648 visits=630872
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
```

## Remaining mandatory ZDM

#14: remaining nonprojected common aggregate/coefficients (`State.sums`, `GlobalJoinClass1213`, `TreeRoleState1214`, `JoinGroups1111`/`GroupMeasure1111`), uncovered constructors/limbs and recursive/eager cold output, exact lifetime/concurrent accounting, validation/compare work, explicit source-bound Building/Staged admission and a hot-to-cold admissibility implication. Do not equate requested layout to physical heap or cumulative reservation to live bytes. Stop optional grammar and Rank specializations. #17 unchanged: archive reads/drop pins, residual migration packing/live authority/retry/append/sync, hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final changes.
