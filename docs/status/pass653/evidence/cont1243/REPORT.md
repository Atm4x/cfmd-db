# CONT1243 — canonical key backing and source capture admission

Candidate C, input CONT1242 A. UTC start 2026-12-02T13:19:24+00:00; evidence cutoff 2026-12-02T13:43:27.386158+00:00; elapsed 0:24:03.386158 before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion. Input all 5262 manifest entries checked. Nine production/test sources changed; 5253 original entries unchanged including original test registrations, Legacy and vendor. No change to source format or cap value.

## Production changes

- `cfmd-allocator/src/payload.rs`: exact checked requested layout API for shared payload header, padding and capacity; ASCII lowercase copy size for changed shared text. Inline/shared unchanged text has no new block.
- `kernel-semantics/src/canonical_key.rs`: recursive checked upper envelope for newly constructed canonical equality/order payload backing (parent output + all children, unordered unique count at most source count). Existing normalization scratch is separate. `ordering.rs`: expose resolved primitive ordering contract; case-insensitive comparison uses folded byte iterators, rather than Global lowercase Strings, preserving ASCII folding and binary tie-break.
- `kernel-query/src/differential_program/ordered_occurrence1105.rs`, `tree_group1216.rs`: existing covered admission includes newly allocated key backing and exact tuple layout; reserve before constructing keys, restore per-key reserve on error. Exact primitive text shares payload. Predicate comparison reserves both temporary key outputs plus maximum sort layout and releases after operation. Existing tree class and touched frontier reuse equal key backing, dropping the provisional tuple before releasing its reservation. Preserve exact semantic class membership and raw witness order. No second index. Replace growing fallible tuple collection with exact lower-size mapped `PayloadVec::try_from_iter` in existing owners.
- `kernel-plan/src/runtime_impl/durable/admission1090.rs`, `rowless_runtime371.rs`: during Building without exact graph, precompute checked source capture bytes for each relevant source record (one shallow descriptor per mutation + before/after Value array layouts). Reuse existing physical 16 MiB covered policy independently of wire/cardinality credit. Only ordered Query dependency relations, not unrelated pointwise join inputs. Reject before credit/graph revision changes. Existing Staged actual covered preview remains authority. Replay serially captures records; no cumulative retained graph reservation implied.
- `kernel-plan/src/direct_relation_root.rs`: key backing reserve in existing production diagnostics; source capture layout parity, overflow and threshold arithmetic unit oracle. `kernel-query/src/parts/relational_tests.rs`: extended existing exact cap, signed retry, pinned preservation and shared capture tests to account for backing.

## Candidate decisions and proof scope

A rejected original unordered N4096 (`SchemaAwareTransitionUnavailable`, test exit 101 after 3.22s). A counted every newly constructed key backing cumulatively, including duplicate lookups. Do not retain A. B interrupted during build to restrict Building check to actual ordered dependencies. C uses existing class/touched keys directly; the candidate tuple has not escaped to another owner before the drop, so only its newly acquired reservation is released. Raw representatives are independent of canonical key identity; no reordering or alternative execution. This is a conservative requested-layout covered ceiling: monotone backing reservations for other paths (including temporarily discarded keys) and retained key blocks, not actual live heap, and potentially conservative rejection. Arc allocations, some other tuple/key builders and comparison/validation work, output and graph backing, other coefficients/messages and Global overhead, independent cold replay and concurrent peak are not proved. Building source-bound capture is only descriptor and shallow rows per record; no full pre-bootstrap graph key/coefficients/affected-work reservation. Actual Building branch not isolated via synthetic oversized public source record; only layout parity unit and recorded physical rolling cases. No proof of universal pause or aggregate heap. No #17 production changes. No change to numerical limits or generic fallback.

## Validation

Rust 1.100.0 offline locked, check -j2, test -j1; CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, 4 GiB cgroup. Allocation-probe enabled for plan. Full original kernel-plan test harness type check A exit 0; final C exit 0. C scoped plan executable build exit 0, 1m16s, max RSS 3,074,732 KiB. Temporary scope restoration verified byte-for-byte against input SHA manifest. A full query 406 passed / 21 ignored, semantics 107 passed / 1 ignored, integrations 2+2 PASS; A focused exact-cap oracles reported 5,152 nested cap, 100,040 combined bootstrap, 28,232 signed, Rank-only 27,208, exact one-short rejection. C rerun results below (A results not substituted for C).

C query build exit 0; query unit exit 0: test result: ok. 406 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 85.96s; semantics unit exit 0: test result: ok. 107 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.71s.

C focused exact admission oracles (separate rerun of already passing tests):
```
test relational_tests::cont1242_nested_normalization_admission ... CONT1242_NORMALIZATION capture=112 nested_sort=1328 combined=5152 exact=true one_short=true signed_retry=true pinned_unchanged=true PASS
test relational_tests::cont1240_rank_scratch_exact_admission ... CONT1240_RANK_SCRATCH bootstrap_peak=27208 bootstrap_requested=334346992 signed_peak=27208 signed_requested=9345488 exact=true one_byte_short_rejected=true pinned_unchanged=true PASS
CONT1241_COVERED_SCRATCH capture=38400 bootstrap_peak=96200 signed_peak=27880 exact=true one_byte_short_rejected=true rollback=true repeat=true PASS
```

C integration binaries:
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

### C physical acceptance

Unordered N4096 final test PASS, all three profiles; integrated source and migration crash matrices PASS (72/72 inherited cases); original large payload revoke/restart fixture PASS. First C source-crash attempt was a harness registration error: child `tests::cont1236_integrated_crash_worker` had been temporarily unregistered, so spawned worker exited 0 instead of reaching injected fault. Corrected scoped build exit 0; no production or permanent test source change to address this tooling error. Exact test ledger (only completed exits count; initial harness failure retained):

```
START cont1243_building_capture_layout_matches_replay 2026-12-02T13:38:25Z
cont1243_building_capture_layout_matches_replay exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 427 filtered out; finished in 0.00s
START cont1242_unordered_tree_rolling_n4096 2026-12-02T13:38:25Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 427 filtered out; finished in 113.57s
START cont1236_integrated_source_crash_matrix 2026-12-02T13:40:19Z
cont1236_integrated_source_crash_matrix exit=101 test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 427 filtered out; finished in 0.05s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T13:41:30Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 427 filtered out; finished in 52.45s
START cont1234_payload_lease_history 2026-12-02T13:42:23Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 427 filtered out; finished in 3.16s
START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-02T13:42:26Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 427 filtered out; finished in 0.00s
START cont1237_group_off_turn_retry_matrix 2026-12-02T13:42:26Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 427 filtered out; finished in 0.20s
START cont1228_typed_crossing_tree_rolling_n4096 2026-12-02T13:42:26Z
START cont1236_integrated_source_crash_matrix corrected harness 2026-12-02T13:42:51Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 9.01s
START cont1236_integrated_migration_crash_matrix corrected harness 2026-12-02T13:43:00Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 12.10s
START cont1237_group_rolling_writers_matrix corrected harness 2026-12-02T13:43:12Z
cont1228_typed_crossing_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 427 filtered out; finished in 53.28s
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 428 filtered out; finished in 8.35s
```

Selected N4096 physical and production ledger evidence (each source relation 4096 rows, five target Query roots; 17,167,292,415 logical combinations, 4 groups, raw first representative/count/sum/distinct, pinned/cold/compaction):

```
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=2605600 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=48832 residual_key_backing_reserved=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=1568 normalization_peak=288 key_backing_reserved=0
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=0 coordinates=29 bytes=4804 work=404
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=1920 normalization_peak=288 key_backing_reserved=0
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=1 coordinates=54 bytes=9530 work=991
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=45168.844 PASS
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=0 coordinates=29 bytes=4804 work=404
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=1 coordinates=54 bytes=9530 work=991
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=27108.786 PASS
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=0 coordinates=29 bytes=4804 work=404
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=1 coordinates=54 bytes=9530 work=991
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=34020.293 PASS
```

Global HeapProbe active (allocation-probe and CFMD_ALLOC_PHASES=1). Totals across observed invocations of each phase in this physical test, not per-phase incremental peak. Requested traffic and absolute high-water include other live state. No comparison speedup or total bound claimed. Domain values are not additive with Global.

| Phase | Invocations | alloc calls | requested bytes | max absolute peak |
|---|---:|---:|---:|---:|
| migration1105_ordered_query | 30 | 4266 | 579486 | 68452061 |
| query1106_placement | 45 | 45 | 3192 | 68452061 |
| query1216_cold_projected_tree | 30 | 6725376 | 886201920 | 68452061 |
| query1216_projected_tree_join | 45 | 5451438 | 649954560 | 68452061 |

| Phase | Domain | Invocations | alloc calls | requested bytes | max absolute peak |
|---|---|---:|---:|---:|---:|
| migration1105_ordered_query | metadata | 30 | 66 | 6768 | 262912 |
| migration1105_ordered_query | native | 30 | 924 | 99360 | 2669656 |
| migration1105_ordered_query | persistent | 30 | 255 | 31848 | 7230112 |
| migration1105_ordered_query | value | 30 | 663 | 101952 | 18205024 |
| query1106_placement | metadata | 45 | 15 | 480 | 262912 |
| query1106_placement | native | 45 | 0 | 0 | 2669656 |
| query1106_placement | persistent | 45 | 15 | 1512 | 7230112 |
| query1106_placement | value | 45 | 0 | 0 | 18205024 |
| query1216_cold_projected_tree | metadata | 30 | 0 | 0 | 262912 |
| query1216_cold_projected_tree | native | 30 | 2067216 | 242649792 | 2669656 |
| query1216_cold_projected_tree | persistent | 30 | 0 | 0 | 7230112 |
| query1216_cold_projected_tree | value | 30 | 2432832 | 450982944 | 18205024 |
| query1216_projected_tree_join | metadata | 45 | 300 | 2400 | 262912 |
| query1216_projected_tree_join | native | 45 | 1037442 | 121764576 | 2669656 |
| query1216_projected_tree_join | persistent | 45 | 1040640 | 180507312 | 7230112 |
| query1216_projected_tree_join | value | 45 | 1216944 | 184880160 | 18205024 |

## Remaining mandatory ZDM

#14: finish actual aggregate admission in shared message/coefficients, remaining key builders and independent cold replay; account validation/comparison work, actual affected work, output/resident and concurrency. The retained reservation is intentionally conservative and may count discarded backing outside the tree-class owner. Building shallow capture is not a full source-derived byte envelope. Need whole required Building/Staged source-bound admission before declaring #14. Do not manufacture optional Rank/grammar cases. #17 epoch archive reads/drop pins off-turn, migration packing/live authority/retry/append/sync, final resource admission, hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final production changes. No gate promotion; no new SQLite speed comparison run in this cycle.
