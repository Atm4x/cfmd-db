# CONT1244 — independent cold contraction message admission

Candidate A, input CONT1243 C. UTC start observed 2026-12-02T14:03:01+00:00, evidence cutoff 2026-12-02T14:25:08.525997+00:00, elapsed 1328s (22.13 min) before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production changes

- Replace existing cold projected tree class/separator/message BTreeMaps with private consuming PersistentOrdMap, not a second algorithm or owner. Arc-shared projected keys and native vectors; reserve checked private-insert page layout before insertion, then retain requested reachable layout delta. Source visit and product work charged separately from bytes. Independent cold fold still obtains exact source rows and rebuilds classes, masses, winning witness and sum, never uses hot graph/cache. Exact prefix vector capacity.
- Existing OccurrenceWork1105 covered ledger now includes scoped message bytes and peak. ColdBytes ownership releases reservations on normal and error paths; ColdGroups retains ownership until the output table is consumed. Conservatively retains retired table charges through result lifetime. Class key backing and normalization, raw/coordinate/witness vectors, Arc projected key headers, table page layout, exact-natural limbs and finite-f64 sum limbs use checked estimates. Capacity for mass depends on sum of bit lengths of actual visited role row counts plus two limbs, finite f64 magnitude bound 2098 bits plus mass width; exact reserve before coefficient additions. Temporary product/merge estimates are scoped, not an allocator-enforced heap cap. Public API ExactNatural/ExactF64Sum reserve existing buffers, not alternate arithmetic. Shared key backing is not charged on each cloned Arc. Cold group sort borrows entries rather than cloning full messages.
- Existing RelEvalContext shares the ledger through nested eval; explicit PreparedRelExpr evaluate_with_work1244 routes via transport. Existing physical nonordered prepublication evaluation uses a separate finite covered budget 16 MiB for this contraction (not combined with the live hot forest owners). Cold reopen and ordinary evaluation use unbounded ledger (measurement only); physical cold root diagnostics cumulative peak/visits across roots. No new recovery refusal: we have not proved that every accepted hot state fits the cold estimate, and recovery must remain possible. No raised caps, storage changes or fallback. No new hot message admission beyond shared ledger ability; #17 unchanged.
- Eleven source files changed; other 5253 input files unchanged by SHA comparison against canonical ZIP, scoped registrations restored. One comment corrected to reflect cold coverage after compiling; no code difference from compiled candidate.

## Proof scope and gaps

Finite bound is a conservative requested-layout policy of the covered paths, not actual heap high-water or allocator overhead. Retained conservative charges include retired children/classes; potential false rejection for large finite prepublication cases, no universal parity proven. Other cold debt maps, generic evaluator, row materialization, preparation/validation, output copies, comparison/normalization work and temporary arithmetic internals outside modeled layouts, other hot coefficient maps, resident graph, source-derived Building/Staged and concurrency are still outside. No claim that visits measure actual comparison costs or that unbounded cold measurement provides a bound. Do not silently impose recovery cap before proving compatible admission. No optional Rank or grammar expansion. Unused private helper and magnitude bits accessor remain for follow-up cleanup; no execution path relies on them.

## Validation

Rust 1.100.0 offline locked, check -j2, test -j1; CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, 4 GiB cgroup. Input SHA manifest checked. Full original kernel-plan test harness + cfmd-runtime type check exit 0; initial compile exit 101 (allocator Vec Default and borrowed key type corrected). Scoped plan build exit 0, 2m20.39s, max RSS 3,067,280 KiB, 429 registered tests incl crash worker. Full registration restored. Allocation-probe enabled. First oracle was incorrectly routed to existing simpler evaluator (peak=0), exit 101; full first query run 406 existing passed and this one fixture failed. Corrected fixture alone wraps Join with existing Project grammar to execute actual cold fold. No production change for fixture correction.

Corrected oracle exit 0:
```
CONT1244_COLD_CONTRACTION classes=64 peak=120008 visits=1152 exact=true one_short=true retry=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 427 filtered out; finished in 0.02s
```
Corrected full query exit 0:
```
test result: ok. 407 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 95.23s
```
Semantics exit 0:
```
test result: ok. 107 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.73s
```
Integration tests:
```
running 2 tests
test cont301_bag_certified_successor_rejects_equal_value_foreign_authority ... ok
test cont301_set_certified_successor_is_exact_source_bound ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

cont301_source_certified_successor exit=0

running 2 tests
test bag_join_count_matches_eager_pairs_on_empty_skew_and_casefold ... ok
test set_and_mixed_join_count_preserve_existing_semantics ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

rnd61_join_count_oracle exit=0
```

Physical original unordered N4096 PASS all three profiles; integrated source and migration crash matrices PASS 72/72 inherited cases; large payload revoke/restart PASS. Only completed exits count:
```
START cont1236_integrated_source_crash_matrix 2026-12-02T14:19:33Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 9.33s
START cont1236_integrated_migration_crash_matrix 2026-12-02T14:19:42Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 13.26s
START cont1242_unordered_tree_rolling_n4096 2026-12-02T14:19:55Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 117.49s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T14:21:53Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 55.28s
START cont1228_typed_crossing_tree_rolling_n4096 2026-12-02T14:22:48Z
cont1228_typed_crossing_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 49.01s
START cont1237_group_rolling_writers_matrix 2026-12-02T14:23:37Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 7.67s
START cont1234_payload_lease_history 2026-12-02T14:23:45Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 2.76s
START cont1233_compound_project_one_survivor_query 2026-12-02T14:23:48Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 37.98s
START cont1230_rank_one_survivor_query 2026-12-02T14:24:26Z
cont1230_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 33.98s
DONE
```
Selected physical diagnostics (cold peak cumulative across roots, not measured heap; visits cumulative; N4096 five roots, 17,167,292,415 logical combinations):
```
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=2605600 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=48832 residual_key_backing_reserved=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=1568 normalization_peak=288 key_backing_reserved=0
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=0 coordinates=29 bytes=4804 work=404
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=1920 normalization_peak=288 key_backing_reserved=0
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=1 coordinates=54 bytes=9530 work=991
CONT1244_COLD_QUERY relation=SemanticId(2242050) message_peak=27720 covered_peak=27720 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2242051) message_peak=30888 covered_peak=30888 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2242052) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242053) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242054) message_peak=30888 covered_peak=30888 visits=254124
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=48364.822 PASS
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=0 coordinates=29 bytes=4804 work=404
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=1 coordinates=54 bytes=9530 work=991
CONT1244_COLD_QUERY relation=SemanticId(2242150) message_peak=27720 covered_peak=27720 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2242151) message_peak=30888 covered_peak=30888 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2242152) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242153) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242154) message_peak=30888 covered_peak=30888 visits=254124
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=27415.773 PASS
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=0 coordinates=29 bytes=4804 work=404
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=1 coordinates=54 bytes=9530 work=991
CONT1244_COLD_QUERY relation=SemanticId(2242250) message_peak=27720 covered_peak=27720 visits=53286
CONT1244_COLD_QUERY relation=SemanticId(2242251) message_peak=30888 covered_peak=30888 visits=106572
CONT1244_COLD_QUERY relation=SemanticId(2242252) message_peak=30888 covered_peak=30888 visits=159853
CONT1244_COLD_QUERY relation=SemanticId(2242253) message_peak=30888 covered_peak=30888 visits=213139
CONT1244_COLD_QUERY relation=SemanticId(2242254) message_peak=30888 covered_peak=30888 visits=254124
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=34539.657 PASS
```
Global HeapProbe and domain measurements from unordered fixture, cumulative requested traffic and max absolute high-water across observed phase invocations (not additive, not scratch, no baseline speedup claim):

| Phase | Invocations | alloc calls | requested bytes | max absolute peak |
|---|---:|---:|---:|---:|
| migration1105_ordered_query | 30 | 4266 | 579486 | 68452061 |
| query1106_placement | 45 | 45 | 3192 | 68452061 |
| query1216_cold_projected_tree | 30 | 6732342 | 807997680 | 68452061 |
| query1216_projected_tree_join | 45 | 5451549 | 649931712 | 68452061 |

| Phase | Domain | Invocations | alloc calls | requested bytes | max absolute peak |
|---|---|---:|---:|---:|---:|
| migration1105_ordered_query | metadata | 30 | 66 | 6768 | 262912 |
| migration1105_ordered_query | native | 30 | 924 | 99360 | 2669080 |
| migration1105_ordered_query | persistent | 30 | 255 | 31848 | 7230112 |
| migration1105_ordered_query | value | 30 | 663 | 101952 | 18205024 |
| query1106_placement | metadata | 45 | 15 | 480 | 262912 |
| query1106_placement | native | 45 | 0 | 0 | 2669080 |
| query1106_placement | persistent | 45 | 15 | 1512 | 7230112 |
| query1106_placement | value | 45 | 0 | 0 | 18205024 |
| query1216_cold_projected_tree | metadata | 30 | 0 | 0 | 262912 |
| query1216_cold_projected_tree | native | 30 | 2067210 | 242488800 | 2669080 |
| query1216_cold_projected_tree | persistent | 30 | 348 | 142320 | 7230112 |
| query1216_cold_projected_tree | value | 30 | 2432832 | 369593856 | 18205024 |
| query1216_projected_tree_join | metadata | 45 | 300 | 2400 | 262912 |
| query1216_projected_tree_join | native | 45 | 1037553 | 121741728 | 2669080 |
| query1216_projected_tree_join | persistent | 45 | 1040640 | 180507312 | 7230112 |
| query1216_projected_tree_join | value | 45 | 1216944 | 184880160 | 18205024 |

## Remaining mandatory ZDM

#14: finish actual hot message/coefficients, shared/retained and output owners, Global/other cold paths, and source-bound Building/Staged memory/affected work; prove accepted hot state implies cold admissibility before using finite cap at reopen. Compare work/validation, actual aggregate peak and concurrency. Keep original required acceptance, no new optional grammar. #17 epoch archive reads/drop pins off-turn, migration packing/live authority/retry/append/sync, final resource admission, hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final changes. No gate promotion; no new SQLite speed comparison run. No whole workspace test claim.
