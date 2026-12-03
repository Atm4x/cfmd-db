# CONT1245 — hot projected message admission

Candidate B; input canonical CONT1244 A. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion. Start observed 2026-12-02T15:18:51Z; evidence cutoff 2026-12-02T15:40:21.361705+00:00, 21m 30s before packaging.

## Production change

- `kernel-query/src/differential_program/tree_group1216.rs`: existing projected tree class/member and message owners share Arc backing for projected keys, group buckets and class records instead of deep key/coefficient copies on COW pages. Contraction traverses borrowed group descriptors, creates retained group coordinates and witness arrays only for insertions. Exact-length NativeAllocation vectors; coefficient temporaries reserved from operand bit lengths. The finite exact sum path reserves shifted mantissa storage and checked merge growth; signed sum arithmetic is unchanged. Changed/touched/modified frontier maps use existing private consuming PersistentOrdMap, not Global BTreeSet. Existing role snapshots, class/member/posting/separator maps, keys, witnesses, coefficients and COW copies reserve in the same hot message ledger used by covered capture/rank/key admission. No second message graph or format.
- `kernel-persistent/src/ordered.rs`: source-tree path-layout queries for existing COW insert/edit/remove, including inherited shared ancestors, route backing and removal sibling copy. A private edit reserves copy layouts + existing conservative insertion/deletion structural envelope before mutation; afterward retains copied layouts plus positive reachable page-layout growth and refunds unused envelope. Existing `get_mut` path copy similarly admitted. This is a conservative cumulative reservation, not exact live heap accounting. The independent reachable-union oracle compares pointer identities in pinned and new trees, not a second production owner.
- `kernel-aggregate/src/lib.rs`: exact-sum merge layout for same-sign growth or replacement of incoming magnitude, preserving exact arithmetic.
- `kernel-query/src/differential_program/ordered_occurrence1105.rs`: existing message ledger connected to hot projected contraction and private owner operations; rollback to entry reservation on failed private tree step. Failed private candidate is discarded; no guarantee of arbitrary continued use of a partially mutated graph. Existing 16 MiB covered policy unchanged.
- `kernel-plan/src/direct_relation_root.rs`: hot message_peak in existing forest/preview diagnostic, no new physical owner.
- `kernel-query/src/parts/relational_tests.rs`: two-root 64-class independent finite/cold grouped oracle, bootstrap and signed exact cap and one-byte-short checks, pinned retry, first representative removal, whole group deletion, insertion and negative sum change. Existing Rank oracle combined coverage assertion now includes the newly accounted message peak; rank-specific exact cap unchanged.

## Scope and proof limitations

The page-copy reservation bounds the requested shallow page/route layouts for the concrete persistent tree edit. It is not a recursive allocation bound for arbitrary K/V clones; this use relies on shared backing in the specific hot owners. New backing is charged at creation, not for each reference clone. Cumulative retained charges may include retired structures, so the policy can conservatively reject some previously admitted inputs; all completed original acceptance tests below are preserved. The removal structural allowance uses twice the existing insertion-layout envelope; additional path searches/comparisons are not separately work-metered. Checked exact arithmetic layout is scoped to the hot projected contraction. The covered metric does not include every resident/output/Global allocation, allocator overhead, all validation/comparison work or concurrent heap. Existing recovery remains independently computed and measures without a new finite rejection; no proof that hot admission implies finite cold recovery. Building still lacks the complete source-derived reserve. No raised caps, fallback, compatibility path, new disk format or duplicate publisher. #17 unchanged. Next close remaining existing cold debt/rank/output and hot nonprojected graph/debt/output owners and source-aware lifetime/work admission; no optional Rank or grammar refinements.

## Validation

Rust 1.100.0 offline locked, check -j2 and test -j1, 4 GiB cgroup, CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_CODEGEN_UNITS=256. Input SHA-256 manifest all 5266 entries verified. Original full kernel-plan tests + cfmd-runtime type checked on final B with allocation-probe enabled, exit 0 (50.38s). Query/semantics/persistent/aggregate test build exit 0; full suites and two integrations listed below. Scoped physical test executable: 412 registered tests, 2m12.94s build, max RSS 3,021,864 KiB; all temporarily changed test registrations restored exactly. Six original source files changed, all other 5260 entries unchanged. Not full-workspace or full plan test execution.

```
CONT1245_HOT_MESSAGE_FOREST roots=2 classes=64 bootstrap=669784 message=533592 visits=8274 signed=63168 signed_message=61776 signed_visits=250 exact=true one_short=true pinned_retry=true PASS
CONT1245_COW_UNION edits=8192 max_growth=840 max_reserved=1488 PASS
```

Both isolated oracles exit 0. COW oracle includes mixed deletion/insertion/replacement with pinned roots and page/bounds union; maximum observed positive reachable growth 840 B and maximum reserved 1488 B. The oracle is not a universal proof for all K/V layouts.

### N4096 physical projected Query

Unordered nested typed crossing: all three profiles, each of three attempts, 4096 rows per source, five Query roots, four groups, 17,167,292,415 logical combinations, independent raw/count/sum/distinct oracle and pinned/cold/compaction. Bootstrap work 352,899; shared nodes 12; covered requested reservation peak 7,681,840 B (key backing 48,832 B; normalization 288 B; hot message peak 5,077,104 B). Signed work 371 / 929, payload 34 / 102; covered 44,744 / 125,128 B; hot message 44,536 / 124,568 B. No physical cap raise. This is covered cumulative reservation, not peak heap.

Global HeapProbe enabled via allocation-probe and CFMD_ALLOC_PHASES=1. Totals across invocations of each phase in this same physical fixture. Requested bytes are cumulative traffic; absolute probe peak includes all live state, not per-phase incremental scratch. Domain counters can overlap Global; do not sum them. No controlled baseline speedup claim.

| Phase | Invocations | alloc calls | requested bytes | max absolute peak |
|---|---:|---:|---:|---:|
| query1216_projected_tree_join | 45 | 3506901 | 431201640 | 68452061 |
| query1106_placement | 45 | 45 | 3192 | 68452061 |
| migration1105_ordered_query | 30 | 4266 | 579486 | 68452061 |
| query1216_cold_projected_tree | 30 | 6732342 | 807997680 | 68452061 |

| Phase | Domain | alloc calls | requested bytes | max absolute domain peak |
|---|---|---:|---:|---:|
| query1216_projected_tree_join | persistent | 56325 | 21815712 | 7206736 |
| query1216_projected_tree_join | native | 1036359 | 121549872 | 2669080 |
| query1216_projected_tree_join | value | 1216944 | 184880160 | 18205024 |
| query1216_projected_tree_join | metadata | 300 | 2400 | 262912 |
| query1216_cold_projected_tree | persistent | 348 | 142320 | 7206736 |
| query1216_cold_projected_tree | native | 2067210 | 242488800 | 2669080 |
| query1216_cold_projected_tree | value | 2432832 | 369593856 | 18205024 |

Against the same recorded 45 hot-phase invocations in CONT1244, Global allocation calls decreased from 5,451,549 to 3,506,901 (-35.67%), requested traffic from 649,931,712 to 431,201,640 B (-33.65%), and persistent calls from 1,040,640 to 56,325 (-94.59%). These are observed allocation counters, not a controlled wall-time benchmark or proof of a heap bound.

### Actual unit/integration ledger

```
START kernel_query-f43229c03ea9147f 2026-12-02T15:30:21Z
kernel_query-f43229c03ea9147f exit=0 test result: ok. 408 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 88.22s
START kernel_persistent-215cb7eaf377c98f 2026-12-02T15:31:50Z
kernel_persistent-215cb7eaf377c98f exit=0 test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.21s
START kernel_semantics-4914fa600c44a64a 2026-12-02T15:32:01Z
kernel_semantics-4914fa600c44a64a exit=0 test result: ok. 107 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.65s
START kernel_aggregate-a59c58dfabc96279 2026-12-02T15:32:01Z
kernel_aggregate-a59c58dfabc96279 exit=0 test result: ok. 15 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.12s
START cont301_source_certified_successor-d2b0b3ff4780b75b 2026-12-02T15:32:02Z
cont301_source_certified_successor-d2b0b3ff4780b75b exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
START rnd61_join_count_oracle-53a87ec4555505e5 2026-12-02T15:32:02Z
rnd61_join_count_oracle-53a87ec4555505e5 exit=0 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
DONE
```

### Actual physical regression ledger (16 completed passing filters)

```
BIN target/debug/build/kernel-plan/50a1c75443a51cee/out/kernel_plan-50a1c75443a51cee
412 tests, 0 benchmarks
START cont1242_unordered_tree_rolling_n4096 2026-12-02T15:32:12Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 109.66s
START cont1236_integrated_source_crash_matrix 2026-12-02T15:34:02Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 7.32s
START cont1236_integrated_migration_crash_matrix 2026-12-02T15:34:09Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 10.55s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T15:34:20Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 50.63s
START cont1228_typed_crossing_tree_rolling_n4096 2026-12-02T15:35:10Z
cont1228_typed_crossing_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 47.62s
START cont1233_compound_project_one_survivor_query 2026-12-02T15:35:58Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 37.11s
START cont1230_rank_one_survivor_query 2026-12-02T15:36:35Z
cont1230_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 33.36s
START cont1237_group_rolling_writers_matrix 2026-12-02T15:37:08Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 8.49s
START cont1234_payload_lease_history 2026-12-02T15:37:17Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 2.67s
START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-02T15:37:20Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 0.00s
START cont1232_nonidentical_query_forest_rolling 2026-12-02T15:37:20Z
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 34.80s
START cont1232_compound_anti_one_survivor_query 2026-12-02T15:37:54Z
cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 34.81s
START cont1231_aggregate_query_forest_budget 2026-12-02T15:38:29Z
cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 4.35s
START cont1237_group_off_turn_retry_matrix 2026-12-02T15:38:34Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 0.23s
START cont1217_tree_quotient_rolling_n4096 2026-12-02T15:38:34Z
cont1217_tree_quotient_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 38.10s
START cont1114_physical_only_budget_parks 2026-12-02T15:39:12Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 411 filtered out; finished in 55.90s
DONE
```

### Remaining mandatory ZDM

#14: other hot debt/nonprojected messages, graph/output owners, cold debt and rank/output materialization, remaining canonical comparison/validation and full resource/affected-work bound, retained vs transient ownership, compatible hot/cold finite admission and source-derived Building/Staged reservation. #17: initial/final turn work including archive reads, pin drops, residual packing/authority and retry/append/sync, hostile 1/4/16 writer pause and progress. Repeat #16 integrated 72-case matrix after final changes. Do not expand optional grammar or specialized Rank refinements.
