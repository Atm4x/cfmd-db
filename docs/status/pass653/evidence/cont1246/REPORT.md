# CONT1246 — compound hot/cold debt and output admission

Candidate C; input canonical CONT1245 B (input ZIP SHA-256 `7f6a176e3a3e3a753a6aced96e9c4d31d33e5b681fb57194530b45397d8d2f73`). PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion. Start observed 2026-12-02T16:08:38Z; evidence cutoff 2026-12-02T16:30:00.189678+00:00, 21m 22s before packaging.

## Production change

- `kernel-query/src/differential_program/ordered_occurrence1105.rs`: existing `DebtState1221` mass/operand owners now store `Arc<ExactNatural>`; shallow COW page copies share coefficients and `CanonicalRowKey` backing. New coefficient construction reserves an operand-derived limb capacity before allocation (maximum input limb count, plus one for addition), checked addition within capacity, checked subtraction/saturation as before. Existing shared hot message ledger reserves DebtState Arc, exact-natural Arc and limb backing, private COW insert/edit/remove layouts, touched/toggled frontiers, preimage postings and exported changed-key Vec + Arc. Uses existing consuming persistent map helpers, not a second index. The private Debt step restores message reservation on failure; a failed candidate graph is discarded. `tree_group1216.rs` borrows the same coefficient owner during rank probes.
- `kernel-query/src/rel_eval_group1216.rs`: independent cold `Debt1221` replaces Global BTreeMap with private consuming PersistentOrdMap and existing RAII `ColdBytes`. Per-row key canonicalization reserves exact tuple layouts, nested key backing and normalization scratch; duplicate key reservations are dropped after temporary keys. Private table page/limb allocations reserved before allocation; exact additions reserve capacity then add without unchecked growth. Union and projection transfer cumulative child backing reservation, including retired table charges, with the surviving owner; subtraction, removal and copies do not consume hot roots. AntiJoin support uses the same private map and key reservation instead of Global BTreeSet. Existing cold Project/Rank uses one sorted exact-length preimage roster, borrowing raw keys and masses, with the existing `RankMergeLayout1235` checked workspace; no extra per-class BTreeMap and copied coefficient arrays. Known result descriptor/row/ordinal arrays of the direct tree rank path and projected suffix, and grouped row/metadata arrays, reserve checked layouts before allocation. `rel_eval.rs` consumes cold debt through its checked key method, preserving previous eager finite behavior where already present.
- `kernel-query/src/parts/relational_tests.rs`: independent explicit nested-loop + FIFO subtraction oracle for a compound Union/Project/Difference query on 12 classes, hot bootstrap/signed and cold before/after, exact/one-byte-short and pinned/retry assertions. Prior finite compound oracles remain unchanged. First local fixture with three simultaneous edits failed signed admission even with unbounded covered bytes; the exact error was `OccurrenceWorkBudgetExceeded1105`. The first run did not record the exhausted logical counter. Fixture adjusted to a single edit, preserving original 65,536 signed logical cap; no production limit change. This tests byte admission without claiming multi-edit logical acceptance beyond prior tests.

## Proof and limitations

Hot coefficient addition fits max(input limbs)+1, while checked subtraction cannot increase the old magnitude. Shared exact-natural Arc means shallow persistent page copy layouts no longer conceal an uncharged deep coefficient clone in the covered debt maps. Preimage nested map values share their roots. Cold tables are unique private owners, not clones of the hot graph; retained child backing is charged while accessible. Cold Project/Rank sorts by projected key then raw key, preserving the original canonical group and stream ordering; borrowed disjoint streams retain exact rank selection. `RankMergeLayout1235` bounds its reusable ranges/limbs, not recursive callback state. Exact output reservation covers known row/descriptors and direct-tree ordinals in the selected construction scopes only; returned rows outlive those scopes. No whole-query live/heap bound, comparison or validation bound, allocator overhead, all Global allocations, or concurrent peak guarantee. Cumulative charges may include retired keys, pages or coefficients and reject larger inputs conservatively. Generic hot Output/Desired/Fibers/placement/state maps and nonprojected group/count/join owners, recursive cold rank/callback/role evaluation and eager output arrays, and full source-derived Building/Staged reservation remain. Recovery remains independently computed with measuring ledger and no new finite rejection; no implication proven from hot acceptance to finite cold admission. No numerical cap raise, fallback, compatibility path, duplicate durable owner or disk/protocol change. #17 unchanged.

## Exact validation

Rust 1.100.0 offline locked, check -j2 and test -j1 under 4 GiB, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_TEST_DEBUG=0`, `CARGO_PROFILE_TEST_CODEGEN_UNITS=256`. Original source manifest 5268 entries verified before editing, identical to archive. Final full kernel-plan + cfmd-runtime harness type check with allocation-probe enabled. Scoped physical test registration restored byte-for-byte; only completed tests count.

Full harness type check: exit 0, 49.13 s. Full unit test build: exit 0. Scoped physical harness build: exit 0, 1m53s, peak RSS 3,017,740 KiB; 412 registered tests including crash worker. Original harness sources restored, all original manifest files except five named edits byte-identical.

### Final independent exact-budget oracle

```

running 1 test
test relational_tests::cont1246_compound_debt_exact_admission ... CONT1246_COMPOUND_DEBT classes=12 hot=111776 hot_message=91328 signed=21936 signed_message=13944 cold=[152384, 147568] exact=true one_short=true pinned_retry=true PASS
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 429 filtered out; finished in 6.34s

```

### Actual unit/integration ledger

```
START kernel_query-f43229c03ea9147f 2026-12-02T16:22:59Z
kernel_query-f43229c03ea9147f exit=0 test result: ok. 409 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 93.19s
START kernel_persistent-215cb7eaf377c98f 2026-12-02T16:24:32Z
kernel_persistent-215cb7eaf377c98f exit=0 test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.58s
START kernel_semantics-4914fa600c44a64a 2026-12-02T16:24:43Z
kernel_semantics-4914fa600c44a64a exit=0 test result: ok. 107 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.75s
START kernel_aggregate-a59c58dfabc96279 2026-12-02T16:24:43Z
kernel_aggregate-a59c58dfabc96279 exit=0 test result: ok. 15 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.18s
START cont301_source_certified_successor-d2b0b3ff4780b75b 2026-12-02T16:24:44Z
cont301_source_certified_successor-d2b0b3ff4780b75b exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
START rnd61_join_count_oracle-53a87ec4555505e5 2026-12-02T16:24:44Z
rnd61_join_count_oracle-53a87ec4555505e5 exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
DONE
```

### Actual physical regression ledger (7 completed passing filters; 1 empty filters; 0 failing filters)

```
START cont1233_compound_project_one_survivor_query 2026-12-02T16:24:53Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 40.67s
START cont1232_compound_anti_one_survivor_query 2026-12-02T16:25:34Z
cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 35.74s
START cont1231_compound_left_one_survivor_query 2026-12-02T16:26:10Z
cont1231_compound_left_one_survivor_query exit=0 test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 0.00s
START cont1230_rank_one_survivor_query 2026-12-02T16:26:10Z
cont1230_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 35.36s
START cont1236_integrated_source_crash_matrix 2026-12-02T16:26:45Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 6.97s
START cont1236_integrated_migration_crash_matrix 2026-12-02T16:26:52Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 10.79s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T16:27:03Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 52.65s
START cont1242_unordered_tree_rolling_n4096 2026-12-02T16:27:56Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 108.09s
START cont1228_typed_crossing_tree_rolling_n4096 2026-12-02T16:29:44Z
STOP after completed unordered N4096; typed crossing interrupted and later filters not run.
```

The scoped harness omitted the compound-left test under its actual name `cont1231_compound_rank_one_survivor_query` (requested filter was incorrectly named `cont1231_compound_left_one_survivor_query`). A zero-test run is not acceptance. Full original harness restored.

Execution stopped at evidence cutoff. Only completed filters count; remaining scheduled filters were not recertified.

Actual integrated scenario markers: source 30, migration 42.

Unordered N4096 nonzero bootstrap counters:

```
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=7681840 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=48832 residual_key_backing_reserved=0 initial_message_peak=5077104 residual_message_peak=0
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

`cont1232_compound_anti_one_survivor_query` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2303191) message_peak=54200 covered_peak=54200 visits=340038
CONT1244_COLD_QUERY relation=SemanticId(2303117) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2303190) message_peak=54200 covered_peak=54200 visits=170019
CONT1244_COLD_QUERY relation=SemanticId(2303191) message_peak=54200 covered_peak=54200 visits=340038
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1244_COLD_QUERY relation=SemanticId(2303217) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2303290) message_peak=54200 covered_peak=54200 visits=170019
CONT1244_COLD_QUERY relation=SemanticId(2303291) message_peak=54200 covered_peak=54200 visits=340038
CONT1244_COLD_QUERY relation=SemanticId(2303217) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2303290) message_peak=54200 covered_peak=54200 visits=170019
CONT1244_COLD_QUERY relation=SemanticId(2303291) message_peak=54200 covered_peak=54200 visits=340038
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
```

`cont1230_rank_one_survivor_query` selected output:

```
CONT1244_COLD_QUERY relation=SemanticId(2300090) message_peak=29592 covered_peak=29592 visits=119073
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1244_COLD_QUERY relation=SemanticId(2300117) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2300190) message_peak=29592 covered_peak=29592 visits=119073
CONT1244_COLD_QUERY relation=SemanticId(2300117) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2300190) message_peak=29592 covered_peak=29592 visits=119073
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1244_COLD_QUERY relation=SemanticId(2300217) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2300290) message_peak=29592 covered_peak=29592 visits=119073
CONT1244_COLD_QUERY relation=SemanticId(2300217) message_peak=0 covered_peak=0 visits=0
CONT1244_COLD_QUERY relation=SemanticId(2300290) message_peak=29592 covered_peak=29592 visits=119073
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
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
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=159412949 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144050) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=133123435 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144150) message_peak=0 covered_peak=0 visits=0
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=144826869 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1244_COLD_QUERY relation=SemanticId(1144250) message_peak=0 covered_peak=0 visits=0
```

`cont1242_unordered_tree_rolling_n4096` selected output:

```
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=26841.804 PASS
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
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=31831.822 PASS
```

### Remaining mandatory ZDM

#14: generic hot Output/Desired/Fibers/placement/state maps and nonprojected group/count/join owners, cold recursive callbacks and general eager output paths, validation and comparison work, full resident/transient/output lifetime and concurrent admission, source-derived Building/Staged reservation and compatible hot-to-cold finite admission. No optional grammar or specialized Rank refinements. #17 unchanged: archive reads/drop pins, residual migration packing/live authority/retry/append/sync, hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final changes.
