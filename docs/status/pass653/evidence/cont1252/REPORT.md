# CONT1252 — runtime-wide concurrent preview admission

Candidate A; input CONT1251 A. UTC start observed 2026-12-02T19:58:05+00:00, evidence cutoff 2026-12-02T20:17:33.489446+00:00, elapsed 19m 28s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production change

- `kernel-query/ordered_occurrence1105.rs`: checked atomic `CoveredPreviewBudget1252` with immutable limit, unique nonclone `CoveredPreviewReservation1252` owned by `OccurrenceWork1105` when used for signed ordered migration preview. Existing covered-live checks reserve any increase in local high-water with checked AcqRel fetch_update before the covered allocation. The individual covered limit is checked first. Release uses AcqRel fetch_sub with underflow assertion. One optional reservation attached before covered allocation, then moved into successful preview. Local rollback does not prematurely release the retained high-water. New `OccurrenceSharedBudgetBusy1252` distinguishes simultaneous resource pressure from permanent local work/byte exhaustion. Public query exports and error variant updated; no new query engine or durable format.
- `direct_relation_root.rs`: `OrderedQueryLeasePreview1107` owns the reservation as its last field, shared across Arc clones. The existing replay step owns that same preview after ACK; no extra physical reserve or duplicate charge. Retired and stale preview pins continue holding their reservation until last owner destruction. Local covered suffix debt remains the existing logical admission limit, while physical reservation is attached to owner lifetime. Empty catch-up placeholder does not reserve anything.
- `admission1090.rs`, `rowless_runtime371.rs`: existing `DurableAdmission1090` owns one shared 16 MiB pool per runtime and passes it through the nonlinear lease and its preview pins. New lease does not reset outstanding reservations from old private previews. Ordinary shared-budget contention fails exact live matching as `StalePreparedTransition`, not permanent exhaustion/revoke. Group private prefix propagates the same stale error before exhausted/park handling; `rowless_durable370.rs` preserves the error rather than wrapping it as durability exhaustion. Existing authority, local logical suffix, credit, parking, retry, and atomic publication unchanged for actual cap exhaustion. No global preview serialization.
- `segment_07.rs`: retain single-flight test and add real two-preview barrier overlap, exact same-transaction retry, reservation transfer/last-owner release on all three storage profiles. Add controlled full-pressure test (one exact covered Vec allocation, unpopulated, used to occupy 16 MiB of reservations; not a measured RSS stress workload): ordinary write and group with Park policy both reject transiently without debiting credit or revoking Building; release and repeat same transaction IDs; suffix and pinned/cold/compaction checks, zero residual.

## Scoped invariant

C=16 MiB. For each participating preview i, let p_i be the maximum covered requested-layout live estimate observed so far, held until the last owner releases the reservation. At creation p_i=0. Only an atomic checked update that satisfies S+(p'_i-p_i)<=C can increase the high-water. Releasing a reservation subtracts exactly its accumulated p_i, once. The reservation moves, not clones, into Arc preview on success; ACK retains that Arc, and failed or obsolete preview owners retire it on drop. Thus at each atomic reservation linearization point S=sum of held p_i (including reserved growth not yet reflected in local token) is at most C. Local covered ledger admits only layouts within p_i and never charges payload units as bytes. This is a conservative bound on covered layouts across signed preview and retained step reservations, not on all reachable graph backing or all runtime resources. Old exact local suffix cap is still checked separately against the existing authoritative replay. New lease uses the same pool; separate runtime instances do not share one. Actual two-preview fixture reports 70976 B overlap, 35488 B after ACK/loser retirement on all profiles. Pressure fixture reserves 16777216 B; ordinary and Park group both reject stale, preserve credit and lease, then commit with 80720 B retained suffix and zero after migration. Unit exact-limit test distinguishes shared pressure vs local exhaustion, one-byte failure, last Arc, retry; 1/4/16 synthetic concurrent workers x 8 rounds, each asks 4 MiB, exactly min(workers,4) admitted while all successful tokens held, zero after join.

## Scope and limitations

Retaining high-water until destruction is deliberately conservative, even if temporary memory has already been freed. This can cause contention or stale retries without actual memory exhaustion; CAS retry and repeated preview formation do not imply bounded latency or fairness. Initial single-flight bootstrap and independent cold replay are not enrolled in this signed pool (within the same lease signed work follows initial graph creation); overlapping bootstrap/cold/old resident state outside the pool not bounded. Residual graph maps, physical placement/page span and other preview metadata, shared retained resident/output backing including descendants after original step retirement, actual allocation overhead, canonical comparison/validation and full affected work still require aggregate accounting; do not infer a heap/RSS bound or universal hot-to-cold admissibility from S<=C. Recovery remains independent and measurement-only. No cap raise or change to accepted logical units, no fallback, duplicate physical publisher or format compatibility layer. #14 and #17 remain open. No progress or starvation claim from 18 small writer cohorts or synthetic pressure. Next: finish existing shared backing and uncovered output/graph/metadata and cold recursive/general/eager output owners, not new grammar. Then prove finite hot-to-cold implication, retaining required N4096 and original large payload. Keep cold recovery measurement-only until implication. #17 archive/packing/live authority, retry/append/sync/deallocation, bootstrap wait and hostile writer pause/progress; repeat #16 at final candidate.

## Validation

Input SHA-256 verified all 5280 entries. Rust 1.100.0 offline locked, full check -j2 (kernel-plan + cfmd-runtime --tests, allocation-probe) exit 0, 54.83s; earlier check exit 0, 53.73s. Scoped physical test build -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, exit 0, 2m00.93s, max RSS 3,075,936 KiB, 417 registered tests. Full original harness checked before scoped build, both crash workers retained, temporary registration restored byte-for-byte. Independent single-threaded test streams in shared 4 GiB cgroup. Eight original changed files; all other 5272 original entries unchanged. Query unit build exit 0, 47.79s max RSS 1,188,712 KiB; complete query unit suite exit 0:

```
test result: ok. 415 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 108.70s

```

New query unit tests (exit 0):

```
running 2 tests
test differential_program::ordered_occurrence1105::cont1252_shared_preview_budget::cont1252_exact_peak_and_last_owner ... CONT1252_EXACT_PEAK cap=4096 one_short=true local_distinct=true last_arc=true retry=true live=0 PASS
ok
test differential_program::ordered_occurrence1105::cont1252_shared_preview_budget::cont1252_sixteen_concurrent_reservations ... CONT1252_CONCURRENT_RESERVE workers=1 rounds=8 admitted=1 cap=16777216 released=true PASS
CONT1252_CONCURRENT_RESERVE workers=4 rounds=8 admitted=4 cap=16777216 released=true PASS
CONT1252_CONCURRENT_RESERVE workers=16 rounds=8 admitted=4 cap=16777216 released=true PASS
ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 434 filtered out; finished in 0.02s
```

Query integration exit: 0.

```
     Running tests/cont301_source_certified_successor.rs (target/debug/build/kernel-query/d2b0b3ff4780b75b/out/cont301_source_certified_successor-d2b0b3ff4780b75b)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/rnd61_join_count_oracle.rs (target/debug/build/kernel-query/53a87ec4555505e5/out/rnd61_join_count_oracle-53a87ec4555505e5)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Unchanged kernel-semantics/persistent/aggregate unit suites not rerun. No claim of whole-workspace suite.

### Exact executed filters (16 completed passing)

```
START cont1252_shared_preview_pressure_matrix 2026-12-02T20:10:21Z
cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 7.20s 2026-12-02T20:10:28Z
START cont1251_building_exact_single_flight_matrix 2026-12-02T20:10:28Z
cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 7.01s 2026-12-02T20:10:35Z
START cont1251_building_group_first 2026-12-02T20:10:35Z
cont1251_building_group_first exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 8.33s 2026-12-02T20:10:43Z
START cont1236_integrated_source_crash_matrix 2026-12-02T20:10:43Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 7.34s 2026-12-02T20:10:51Z
START cont1236_integrated_migration_crash_matrix 2026-12-02T20:10:51Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 10.72s 2026-12-02T20:11:01Z
START cont1237_group_rolling_writers_matrix 2026-12-02T20:11:01Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 8.33s 2026-12-02T20:11:10Z
START cont1107_nonlinear_multi_query_concurrent_writers 2026-12-02T20:11:10Z
cont1107_nonlinear_multi_query_concurrent_writers exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 1.67s 2026-12-02T20:11:11Z
START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-02T20:11:11Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 0.00s 2026-12-02T20:11:11Z
START cont1234_payload_lease_history 2026-12-02T20:11:11Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 3.35s 2026-12-02T20:11:15Z
START cont1237_group_off_turn_retry_matrix 2026-12-02T20:11:15Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 0.21s 2026-12-02T20:11:15Z
START cont1115_bootstrap_revocation_at_actual_boundaries 2026-12-02T20:11:15Z
cont1115_bootstrap_revocation_at_actual_boundaries exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 56.30s 2026-12-02T20:12:11Z
START cont1114_physical_only_budget_parks 2026-12-02T20:12:11Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 57.85s 2026-12-02T20:13:09Z
START cont1108_exact_ingress_rolling_certified_prefixes 2026-12-02T20:13:09Z
cont1108_exact_ingress_rolling_certified_prefixes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 16.10s 2026-12-02T20:13:25Z
DONE

START cont1242_unordered_tree_rolling_n4096 2026-12-02T20:10:21Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 127.92s 2026-12-02T20:12:29Z
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T20:12:29Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 53.69s 2026-12-02T20:13:22Z
START cont1233_compound_project_one_survivor_query 2026-12-02T20:13:22Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 416 filtered out; finished in 40.60s 2026-12-02T20:14:03Z
DONE

START cont1251_building_exact_physical_revoke 2026-12-02T20:12:55Z
cont1251_building_exact_physical_revoke exit=143  2026-12-02T20:17:31Z
DONE
```

### Selected actual oracle output

```
CONT1107_MULTI_QUERY,0,1,PASS
CONT1107_MULTI_QUERY,0,4,PASS
CONT1107_MULTI_QUERY,0,16,PASS
CONT1107_MULTI_QUERY,1,1,PASS
CONT1107_MULTI_QUERY,1,4,PASS
CONT1107_MULTI_QUERY,1,16,PASS
CONT1107_MULTI_QUERY,2,1,PASS
CONT1107_MULTI_QUERY,2,4,PASS
CONT1107_MULTI_QUERY,2,16,PASS
CONT1108_LEASE_LIFECYCLE,0,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,0,0,writer_elapsed_ns=4501085,PASS
CONT1108_PREFIX,0,1,writer_elapsed_ns=3591783,PASS
CONT1108_PREFIX,0,2,writer_elapsed_ns=2360383,PASS
CONT1108_ROLLING,0,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,1,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,1,0,writer_elapsed_ns=5139149,PASS
CONT1108_PREFIX,1,1,writer_elapsed_ns=4526634,PASS
CONT1108_PREFIX,1,2,writer_elapsed_ns=3174493,PASS
CONT1108_ROLLING,1,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,2,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,2,0,writer_elapsed_ns=5408094,PASS
CONT1108_PREFIX,2,1,writer_elapsed_ns=4311910,PASS
CONT1108_PREFIX,2,2,writer_elapsed_ns=3758745,PASS
CONT1108_ROLLING,2,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=168907046 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=144117092 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=141207374 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=before_build source_committed_before_owner_resumed ns=253860924 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_reserved source_committed_before_owner_resumed ns=159297930 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_partial source_committed_before_owner_resumed ns=165466293 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=before_build source_committed_before_owner_resumed ns=212380725 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_reserved source_committed_before_owner_resumed ns=192666098 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_partial source_committed_before_owner_resumed ns=169624699 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=before_build source_committed_before_owner_resumed ns=271859837 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_reserved source_committed_before_owner_resumed ns=247795362 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_partial source_committed_before_owner_resumed ns=249196309 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.483 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=21.504 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=116 elapsed_ms=251.872 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=7.651 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=17.833 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=106 elapsed_ms=174.974 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=10.452 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=5 elapsed_ms=19.525 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=114 elapsed_ms=199.166 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=5.603 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=26.502 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=111 elapsed_ms=215.120 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=6.345 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=21.769 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=114 elapsed_ms=239.970 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=5.464 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=141.983 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=112 elapsed_ms=214.247 credit=(224, 3936, 8370640, 1041472) PASS
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=53437.519 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=28963.414 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=37865.406 PASS
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=70976 committed=35488 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=127504 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=70976 committed=35488 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=127504 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=70976 committed=35488 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=127504 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1251_GROUP_FIRST mode=0 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 92080, 2496) PASS
CONT1251_GROUP_FIRST mode=1 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 92080, 2496) PASS
CONT1251_GROUP_FIRST mode=2 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 92080, 2496) PASS
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=80720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=80720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=80720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
```

Integrated crash matrix 30/30 source and 42/42 migration passed on final A. Heavy exact physical-debt revoke/restart oracle not fully completed; only printed individual profile evidence above may be claimed. Unfinished filters: cont1251_building_exact_physical_revoke. Other planned or whole-workspace tests not shown were not run.

## Concrete next owner cut

`direct_relation_root.rs::OrderedQueryLeaseGraph1112::preview_effect` still constructs dependency BTreeSet, computed-owner/edits/variable-bytes/physical BTreeMaps, clones shared-root delta vectors and extends page spans outside covered reservation. `physical_debt1114.rs::OrderedPhysicalPlacement1114::preview` builds dirty and spans vectors and COW payload map paths outside it. Use existing checked layout / consuming persistent map mechanisms and actual affected counts, not arbitrary BTreeMap node estimates. `OrderedQueryLeaseReplay1107::commit` uses Arc::make_mut on graph with two BTreeMaps; clone and step/placement map growth under authority remain a #14/#17 concern. Carry actual shared backing ownership across replay anchor retirement; do not simply charge full resident database to the existing incremental 16 MiB scratch cap (preserve original large payload and N4096). Finish shared layout admission, then make independent cold resource admission provably consistent; no additional operator-specific branches.

## Changed original files

- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/lib.rs
- crates/kernel-query/src/rel_model.rs
