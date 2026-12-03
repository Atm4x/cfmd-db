# CONT1241 — Covered Query capture + Rank production admission

Candidate A, input CONT1240 B. UTC start observed 2026-12-02T11:56:37Z, evidence cutoff 2026-12-02T12:15:50+00:00, elapsed 19m 13s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production change

- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`: existing occurrence ledger now reserves the requested layouts of captured descriptors and shallow Row backing arrays, with checked combined live Rank+capture limit before reserve. Direct forest visitor checks row count; errors restore previous reservation. Scoped release after record processing. No second index or changes to semantic output.
- `crates/kernel-plan/src/direct_relation_root.rs`: actual bootstrap, Staged preview/Building replay and uncached catch-up instantiate the covered ceiling. Source descriptor capture uses exact counted reserves, direct bootstrap visitor avoids intermediate `(handle,row)` vector. Per-record capture scope and covered peak diagnostics; production policy boundary oracle.
- `crates/kernel-query/src/parts/relational_tests.rs`: existing Rank admission oracle extended without removing assertions. Shared two-root capture, exact and one-byte-short cap, capture rollback, signed repeat and pinned unchanged.

Decision: reuse numeric `MIGRATION_RESIDUAL_INSPECTED_BYTES1114` (16 MiB) as a **separate covered requested-layout scratch ceiling**, not subtraction from WAL budget or a theorem based on residual inspected I/O. This is a new admission restriction for covered storage and can reject previously admitted large captures; original tested large payload remains admitted. No raised caps, fallback, format or additional permanent owner. Logical credits unchanged. `Value` clone shares nested immutable payload backing. Covered metric is not resident heap/RSS, actual allocator capacity or total requested allocation traffic. Source count prepass map, visitor internals, canonical normalization/key allocations, other coefficient/message maps, graph states, cold scratch, output, allocator overhead and concurrent combined peak are outside this bound. No complete source-bound Building memory reserve yet. No Global HeapProbe measurement claimed: allocation-probe compiled, CFMD_ALLOC_PHASES not enabled. #17 production unchanged.

## Exact validation

Rust 1.100.0 offline locked, check -j2, test -j1, CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB cgroup. Plan allocation-probe feature. 5258 original input hashes verified. Full kernel-plan test harness check before scoped test build: exit 0 (1m40s). Query build exit 0 (53.45s), full unit 405 passed / 0 failed / 21 existing ignored (79.03s), two integration binaries 2+2 passed, exits 0. Edge oracle exit 0. Plan scoped test build exit 0 (2m01.68s; RSS 3009476 KiB); 1429 nonselected test registrations temporarily disabled, all restored byte-for-byte before packaging. 409 registered tests in scoped executable. Exactly three original source files changed; manifest comparison verified all others unchanged. Not a full workspace test.

```
test relational_tests::cont1240_rank_scratch_exact_admission ... CONT1240_RANK_SCRATCH bootstrap_peak=27208 bootstrap_requested=334346992 signed_peak=27208 signed_requested=9345488 exact=true one_byte_short_rejected=true pinned_unchanged=true PASS
CONT1241_COVERED_SCRATCH capture=38400 bootstrap_peak=65608 signed_peak=27368 exact=true one_byte_short_rejected=true rollback=true repeat=true PASS
```

Physical compound project initial covered peak 946,784 requested-layout bytes, Rank 9,280; 8,341 source rows; adjacent huge masses 60,571,013,235,989,232,964 and minus one. Original typed, forest, large-payload and crash fixtures unmodified.

### Exact physical / plan regression ledger (14 completed passing filters at cutoff)

```
START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-02T12:10:29Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 0.00s
START cont1233_compound_project_one_survivor_query 2026-12-02T12:10:29Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 36.42s
START cont1230_rank_one_survivor_query 2026-12-02T12:11:05Z
cont1230_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 33.12s
START cont1236_integrated_source_crash_matrix 2026-12-02T12:11:39Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 5.61s
START cont1236_integrated_migration_crash_matrix 2026-12-02T12:11:44Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 8.00s
START cont1237_group_rolling_writers_matrix 2026-12-02T12:11:52Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 5.70s
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T12:11:58Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 49.98s
START cont1228_typed_crossing_tree_rolling_n4096 2026-12-02T12:12:48Z
cont1228_typed_crossing_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 44.22s
START cont1232_nonidentical_query_forest_rolling 2026-12-02T12:13:32Z
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 32.94s
START cont1232_compound_anti_one_survivor_query 2026-12-02T12:14:05Z
cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 32.58s
START cont1234_payload_lease_history 2026-12-02T12:14:38Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 2.64s
START cont1231_aggregate_query_forest_budget 2026-12-02T12:14:40Z
cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 4.44s
START cont1237_group_off_turn_retry_matrix 2026-12-02T12:14:45Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 0.12s
START cont1114_physical_only_budget_parks 2026-12-02T12:14:45Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 408 filtered out; finished in 51.76s
```

### cont1114_physical_only_budget_parks selected evidence

```
test tests::cont1114_physical_only_budget_parks ... CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=302 residual_work=0 shared_nodes=0 initial_payload=28569630 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3696 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=24 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=302 residual_work=0 shared_nodes=0 initial_payload=28569630 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3696 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=10 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=302 residual_work=0 shared_nodes=0 initial_payload=28569630 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3696 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=24 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
```

### cont1115_bootstrap_physical_budget_revokes selected evidence

```
test tests::cont1115_bootstrap_physical_budget_revokes ... CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=302 residual_work=0 shared_nodes=0 initial_payload=28569630 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3696 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=24 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=166706371 PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=302 residual_work=0 shared_nodes=0 initial_payload=28569636 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3696 residual_covered_scratch_peak=0
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=302 residual_work=0 shared_nodes=0 initial_payload=28569630 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3696 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=10 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=156034432 PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=311 residual_work=0 shared_nodes=0 initial_payload=28569645 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3808 residual_covered_scratch_peak=0
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=302 residual_work=0 shared_nodes=0 initial_payload=28569630 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3696 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=24 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=129363368 PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=302 residual_work=0 shared_nodes=0 initial_payload=28569636 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=3696 residual_covered_scratch_peak=0
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
```

### cont1228_typed_crossing_tree_rolling_n4096 selected evidence

```
test tests::cont1228_typed_crossing_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=98444 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=2555904 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=8 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=208
CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=24 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=560
CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=17194.301 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=98444 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=2555904 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=8 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=208
CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=24 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=560
CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=10765.413 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=98444 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=2555904 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=8 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=208
CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=24 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=560
CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=13026.123 PASS
```

### cont1230_rank_one_survivor_query selected evidence

```
test tests::cont1230_rank_one_survivor_query ... CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=60348 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=68 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=7277 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=60348 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=68 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=7277 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=60348 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=68 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=7277 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=false anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
```

### cont1231_aggregate_query_forest_budget selected evidence

```
CONT1231_AGGREGATE_FOREST distinct_roots=65 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS
```

### cont1232_compound_anti_one_survivor_query selected evidence

```
test tests::cont1232_compound_anti_one_survivor_query ... CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=60368 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=84 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=7296 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=60368 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=84 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=7296 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=60368 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=84 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=7296 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
```

### cont1232_nonidentical_query_forest_rolling selected evidence

```
test tests::cont1232_nonidentical_query_forest_rolling ... CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=69358 residual_work=0 shared_nodes=29 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=29 work=182 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=29 work=7394 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=69358 residual_work=0 shared_nodes=29 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=29 work=182 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=29 work=7394 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1231_QUERY_FOREST roots=2 unique_initial=2 initial_work=69358 residual_work=0 shared_nodes=29 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=8848 initial_rank_scratch_requested=6296368 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=943040 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=29 work=182 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=29 work=7394 payload=0 rank_scratch_peak=8848 rank_scratch_requested=6296368 covered_scratch_peak=8960
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
```

### cont1233_compound_project_one_survivor_query selected evidence

```
test tests::cont1233_compound_project_one_survivor_query ... CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=9280 initial_rank_scratch_requested=12500936 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=946784 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=98 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=9280 rank_scratch_requested=12500936 covered_scratch_peak=9392
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=9280 initial_rank_scratch_requested=12500936 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=946784 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=98 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=9280 rank_scratch_requested=12500936 covered_scratch_peak=9392
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1231_QUERY_FOREST roots=2 unique_initial=1 initial_work=107420 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=9280 initial_rank_scratch_requested=12500936 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=946784 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=98 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=15054 payload=0 rank_scratch_peak=9280 rank_scratch_requested=12500936 covered_scratch_peak=9392
CONT1231_QUERY_FOREST roots=2 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
```

### cont1234_payload_lease_history selected evidence

```
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=23 residual_work=0 shared_nodes=0 initial_payload=15 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=320 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=512 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=1024 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=260 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=256
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=23 residual_work=0 shared_nodes=0 initial_payload=15 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=320 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=512 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=1024 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=260 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=256
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=23 residual_work=0 shared_nodes=0 initial_payload=15 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=320 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=512 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=1024 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=160
CONT1232_FOREST_PREVIEW shared_nodes=0 work=12 payload=260 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=256
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
```

### cont1236_integrated_migration_crash_matrix selected evidence

```
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=39 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=224 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=19 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=56 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=336 residual_covered_scratch_peak=0
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=39 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=224 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=19 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=56 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=336 residual_covered_scratch_peak=0
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=39 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=224 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=19 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
```

### cont1236_integrated_source_crash_matrix selected evidence

```
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=39 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=224 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=19 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=39 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=224 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=19 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1236_INTEGRATED mode=0 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=39 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=224 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=19 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=39 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=224 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=19 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=112
CONT1231_QUERY_FOREST roots=1 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1231_QUERY_FOREST roots=1 unique_initial=1 initial_work=39 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=224 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
```

### cont1237_group_off_turn_retry_matrix selected evidence

```
test tests::cont1237_group_off_turn_retry_matrix ... CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
```

### cont1237_group_rolling_writers_matrix selected evidence

```
test tests::cont1237_group_rolling_writers_matrix ... CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=6.385 credit=(254, 4086, 8387500, 1048372) PASS
CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=5 elapsed_ms=17.522 credit=(248, 4056, 8384128, 1047568) PASS
CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1231_QUERY_FOREST roots=0 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=0 residual_covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=0 work=0 payload=0 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=0
```

## Remaining mandatory closure

#14: canonical normalization, other temporary and retained message owners, exact arithmetic outside covered Rank, independent cold scratch, all-root and concurrent byte/Global admission, explicit Building/Staged resource acceptance. No speculative new grammar unless actual original acceptance fails. #17: archive read and pin drops, residual packing and live authority, aggregate publication bound, hostile cohorts and guaranteed progress. #15/#16 closed original functional scope; rerun #16 after final production changes.
