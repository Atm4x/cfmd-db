# CONT1242 — canonical finite-measure normalization admission

Candidate A; input CONT1241 A. UTC start observed 2026-12-02T12:23:10+00:00, evidence cutoff 2026-12-02T12:44:03.687732+00:00, elapsed 20m 53s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production change

- `crates/kernel-semantics/src/canonical_key.rs`: the existing canonical finite measure uses allocator-aware exact-source-length array `(atom, ordinal)`, in-place unstable sort with original ordinal tie-break, unique-class count, exact-length output collection and multiplicity folding. Retains the first equal atom just as the old BTreeMap. This is a replacement, not a second normalization path or format. `canonical_normalization_scratch_bound1242` uses checked layout of equality/order atom arrays (maximum of corresponding layouts); nested Set/Bag/Map parent plus maximum child, serial siblings. Product/Seq/Option/Variant recurse without own sorting array.
- `crates/kernel-semantics/src/equivalence.rs`: removes intermediate Global collection in three finite-measure fallback comparison routines; directly maps fallible source iterators into the same normalization.
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`, `tree_group1216.rs`: existing covered live ledger includes normalization reservations, released after each equality/order/predicate operation including error. Existing hot key and predicate callers use it; no cardinality or payload unit change. Two predicate operands normalize sequentially; returned first key remains allocated but outside the temporary-array budget.
- `crates/kernel-plan/src/direct_relation_root.rs`: report normalization peak beside covered/Rank peaks in existing production diagnostics. The existing physical 16 MiB covered policy applies, not a new numerical ceiling or source-derived total memory guarantee.
- `crates/kernel-query/src/parts/relational_tests.rs`: nested Bag<Set<Text>> case-fold group oracle, independent finite output, exact bootstrap/signed cap edge, rejection preserves pinned roots and retry.
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`: extends existing N4096 typed crossing fixture with an unordered nested Bag<Set<Text>> variant; manual first-raw/count/sum reference, five targets, edits, pinned and cold compaction. Old fixtures retain assertions and data.

## Proof scope and decisions

The array sorts by `(semantic atom, original ordinal)`: equal atoms form a contiguous run in original order, hence folding yields the old ordered counting measure with the same representative and count. The exact-length mapped collection iterators reserve the parent array before generating child keys. The recursive max envelope bounds simultaneous sort-array layouts under serial construction. This is a conservative requested-layout admission threshold, not measured heap peak. Output and retained canonical key backing (including children retained from earlier siblings), validation, lowercase/tokenizer buffers, compiler/registry scratch, allocator overhead, stack, actual growth of arbitrary unknown-length generic iterators, other coefficient/message maps, independent cold replay and concurrent peak are not covered. The sort can use more temporary memory than the former map on duplicate-heavy generic input (array scales with atom count rather than unique count); comparison work not explicitly metered. The same 16 MiB covered policy may now reject large unordered values that were previously admitted. No raised caps, fallback, second publisher, new persistent state or storage format. #17 production unchanged. No general Building byte reservation or whole-query bound. ZDM remains 15/17.

## Exact validation

Rust 1.100.0 offline locked, check -j2, test -j1; CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB cgroup. Input manifest: all 5260 entries checked before editing. Plan allocation-probe enabled. Complete original kernel-plan test harness type checks exit 0 (48.57s before new physical fixture, 49.68s with it). Semantics check exit 0 (3.11s). Query/semantics test build exit 0 (54.64s). Full semantics unit suite 107 passed / 0 failed / 1 existing ignored, exit 0, 0.61s; full query unit suite 406 passed / 0 failed / 21 existing ignored, exit 0, 79.27s; both integration binaries exit 0 (2+2 tests). Both standalone new oracles exit 0. Not a whole-workspace suite.

```
CONT1242_FINITE_MEASURE cases=280 first_representative=true exact_output_capacity=true PASS
CONT1242_NORMALIZATION capture=112 nested_sort=1328 combined=1440 exact=true one_short=true signed_retry=true pinned_unchanged=true PASS
```

### New physical N4096 nested unordered crossing

Three profiles: source relations each have 4096 rows, five target Query roots, 4 output groups, 17,167,292,415 logical combinations, 3 attempts with two source commits. Independent manual raw first representative/count/exact sum/distinct comparison on each attempt and after compaction and cold reopen; original pinned source checked. Bootstrap work 352,899; 12 shared nodes; covered peak 2,556,192 bytes (including 288 normalization bytes). Signed previews: work 371 / 929, payload 34 / 102, covered peak 496 / 848, normalization peak 288 on each. Source credit charges coordinates 29 / 54, bytes 4,804 / 9,530, work 404 / 991. No physical cap raise. This is a new unordered typed acceptance, not universal structural grammar coverage.

```
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=0 coordinates=29 bytes=4804 work=404
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=1 coordinates=54 bytes=9530 work=991
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=42510.911 PASS
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=0 coordinates=29 bytes=4804 work=404
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=1 coordinates=54 bytes=9530 work=991
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=25293.081 PASS
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=0 coordinates=29 bytes=4804 work=404
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=1 coordinates=54 bytes=9530 work=991
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=31312.813 PASS
```

Actual Global HeapProbe active (allocation-probe and CFMD_ALLOC_PHASES=1), totals across all observed invocations of each phase in this one physical test. `bytes` is cumulative allocator requested traffic, `peak` is an absolute probe high-water including other live state, not scratch or per-phase incremental peak. Domain probes are not added to Global (possible overlap). No baseline speedup or total cap claimed.

| Phase | Invocations | alloc calls | requested bytes | max absolute peak |
|---|---:|---:|---:|---:|
| query1216_projected_tree_join | 45 | 5635659 | 695083656 | 68452045 |
| query1106_placement | 45 | 45 | 3192 | 68452045 |
| migration1105_ordered_query | 30 | 4266 | 579486 | 68452045 |
| query1216_cold_projected_tree | 30 | 6725376 | 886201920 | 68452045 |

Selected per-domain probe totals (same fixture, requested traffic and absolute domain peak; not summed with Global):

| Phase | Domain | alloc calls | requested bytes | max absolute peak |
|---|---|---:|---:|---:|
| query1216_projected_tree_join | persistent | 1040640 | 180507312 | 7230112 |
| query1216_projected_tree_join | native | 1037442 | 121764576 | 2669656 |
| query1216_projected_tree_join | metadata | 300 | 2400 | 262912 |
| query1216_projected_tree_join | value | 1216944 | 225587952 | 18205024 |
| query1216_cold_projected_tree | native | 2067216 | 242649792 | 2669656 |
| query1216_cold_projected_tree | value | 2432832 | 450982944 | 18205024 |


Plan scoped test build exit 0, 1m57.87s, max RSS 3,079,412 KiB; 429 registered tests in scoped executable. Full original harness checked before scoping; all temporary registration changes restored byte-for-byte. Seven original source files changed; all other 5,253 original manifest entries verified unchanged.

### Exact plan regression ledger (15 completed passing filters)

```
START cont1242_unordered_tree_rolling_n4096 2026-12-02T12:36:57Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 105.81s
START cont1236_integrated_source_crash_matrix 2026-12-02T12:38:43Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 5.68s
START cont1236_integrated_migration_crash_matrix 2026-12-02T12:38:48Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 8.33s
START cont1237_group_rolling_writers_matrix 2026-12-02T12:38:57Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 5.81s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T12:39:03Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 50.39s
START cont1234_payload_lease_history 2026-12-02T12:39:53Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 2.64s
START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-02T12:39:56Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.00s
START cont1233_compound_project_one_survivor_query 2026-12-02T12:39:56Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 35.21s
START cont1230_rank_one_survivor_query 2026-12-02T12:40:31Z
cont1230_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 33.01s
START cont1228_typed_crossing_tree_rolling_n4096 2026-12-02T12:41:04Z
cont1228_typed_crossing_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 44.69s
START cont1232_nonidentical_query_forest_rolling 2026-12-02T12:41:49Z
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 33.09s
START cont1232_compound_anti_one_survivor_query 2026-12-02T12:42:22Z
cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 33.43s
START cont1231_aggregate_query_forest_budget 2026-12-02T12:42:55Z
cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 4.72s
START cont1237_group_off_turn_retry_matrix 2026-12-02T12:43:00Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 0.13s
START cont1114_physical_only_budget_parks 2026-12-02T12:43:00Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 52.52s
DONE
```

### Remaining mandatory ZDM

#14: bound retained canonical key/backing and validation/comparison work, other message/coefficients and independent cold replay scratch in existing shared owners; aggregate live/peak including Global and explicit source-bound Building/Staged reservation. Current policy only covers named layouts. #17: epoch archive read and pin drops, residual migration packing/authority and retry/append/sync, total final resource admission and hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final production changes. No further optional grammar or specialized Rank refinements.
