# CONT1253 — graph successor and placement admission outside FIFO

Candidate A; input CONT1252 A. UTC start observed 2026-12-02T20:57:06+00:00, evidence cutoff 2026-12-02T21:17:03.123002+00:00, elapsed 19m 57s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production change

- `kernel-query/differential_program/ordered_occurrence1105.rs`: expose narrow checked plan-layout reserve/release and persistent map insertion through existing covered message ledger, not another pool. `OrderedOccurrenceForest1232::advance_shared1253` returns the existing Arc delta; original owned API delegates to it and copies only for callers that require owned output.
- `kernel-plan/direct_relation_root.rs`: `OrderedQueryLeaseGraph1112` uses a single PersistentOrdMap of graph/placement/dependency entries, immutable shared dependency union. `preview_effect` constructs persistent successor and shared Arc delta edit map, computed-owner memo, placement payload and page spans under existing covered ledger. Checked reserves for COW path, successor Arc and overlapping old/new span allocation; temporary computed map and per-root span arrays released after destruction. `OrderedQueryLeasePreview1107` retains exact predecessor and already formed successor. `OrderedQueryLeaseReplay1107::commit` asserts exact predecessor Arc and cursor identity before changing counters; switches to successor Arc instead of two Arc::make_mut BTreeMap copies. Preview pins prevent old graph destruction during the swap. Certified catch-up and private placement window borrow shared root delta rather than cloning whole arrays.
- `kernel-plan/direct_relation_root/physical_debt1114.rs`: placement preview reserves dirty page workspace (at most eight page IDs per row delta: old/new endpoints and up to three neighbor visits at each endpoint), COW payload map paths and exact deduplicated span layout including actual free pages and header. Drops dirty workspace before releasing its reservation. Existing placement and physical debt semantics and physical limits unchanged.
- New exact admission oracle: three Query roots, two identical Union roots, one unaffected Scan. Compare independent advancement; shared delta pointer identity, unaffected root identity, exact local peak 9600 B, local and shared one-byte-short rejection, rollback, pointer identity after ACK and release after retirement. Existing placement oracle (210 transitions) retained.

## Scoped invariant and limitations

Persistent successor retains unchanged pages and state owners. A changed root entry is replaced only after its COW path is reserved. The exact predecessor pointer ties successor formation to the actual live graph, in addition to existing source/target authority checks. ACK publishes that already-formed graph; no full map clone in ACK. Shared delta Arc is identical for equal computed root transitions while placement remains independently formed for each physical root. Shared covered high-water reservation includes new layouts before allocation and is retained with preview as in CONT1252. The bound is for enumerated requested layouts, not allocator traffic or all reachable heap. Graph backing can outlive the original step reservation after it becomes resident. Initial bootstrap, independent cold replay, source capture/count maps, some graph and physical debt metadata, full comparison/validation work and allocation overhead remain outside the proved bound. Preview still walks root/dependency entries; no claim of affected-root-only asymptotic work. Replay Vec growth, debt multiset updates, live binding, append/sync, retirement/drop and bootstrap wait remain #17 work. Do not equate exact pointer swap with constant-cost durable publication or infer starvation freedom from small cohorts. No new durable format, cap raise, fallback or new physical publisher.

A fixed incremental scratch ceiling does not by itself imply independent cold recomputation fits the same numerical ceiling: a growing source can be built through many admitted small changes. Need a finite source-size-aware cold recovery resource contract using actual accepted query and source state, distinguish resident/output and scratch, and prove compatibility with hot acceptance. Do not add a cold fixed-cap rejection absent that implication, or invent an equal 16 MiB cold cap requirement. Recovery remains independent and measurement-only for the covered counters. The original mandatory live-reference/recursive and large-intermediate scenarios are retained; rerun recursive/live reference tests below, not a proof of arbitrary grammar. #14/#17 remain open.

## Validation

Input SHA-256 verified all 5282 entries. Rust 1.100.0 offline locked, full original harness check -j2 (kernel-plan --tests + cfmd-runtime, allocation-probe) final exit 0, 58.48s; initial check exit 0, 50.38s. Scoped physical test build -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, exit 0, 2m09.65s, max RSS 3,086,040 KiB, 420 registered tests. Additional scoped build including original recursive/live-reference tests and worker exit 0, 1m25.58s, max RSS 2,949,600 KiB, 424 registered. Both restore original test registration byte-for-byte; both original integrated crash workers retained. Three changed original files, all other 5279 entries unchanged after restoration. Independent test processes single-threaded in shared 4 GiB cgroup. Query unit build exit 0, 29.93s max RSS 1,184,060 KiB. Complete query unit suite exit 0:

```
test result: ok. 415 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 96.65s

```

Query tests/integration exit 0; this command repeated unit suite before running two integration binaries (not additional distinct unit tests):

```
test result: ok. 415 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 102.68s
     Running tests/cont301_source_certified_successor.rs (target/debug/build/kernel-query/d2b0b3ff4780b75b/out/cont301_source_certified_successor-d2b0b3ff4780b75b)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/rnd61_join_count_oracle.rs (target/debug/build/kernel-query/53a87ec4555505e5/out/rnd61_join_count_oracle-53a87ec4555505e5)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Unchanged Semantics/Persistent/Aggregate suites not rerun. No whole-workspace suite. Timing enabled for physical tests; allocation traffic phases not enabled, so no comparable traffic/RSS benchmark. N4096 five roots, 17,167,292,415 logical combinations: bootstrap covered 14,107,616 B, work 352,899, shared nodes 12; signed covered 56,224/119,792 B, work 371/929, payload 34/102; prior covered signed 54,408/118,072 B. Growth is accounted layout, not a measured heap increase. Three storage profiles preserve rolling and cold recovery. Across 18 small group-writer cohorts, the maximum of reported max_holder_ns was 2,793,145 ns, not a proven latency ceiling; the 16-writer cohorts still incurred 109–117 stale retries. The physical page debt uniqueness/refund oracle was also rerun. Original guarded recursive Query: 3/3 profiles; live references: 36/36 ordering/cold cases and 30/30 crash cases on the three profiles.

### Exact executed filters (26 completed passing)

```
START cont1253_graph_successor_exact_admission 2026-12-02T21:07:47Z
cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 0.01s 2026-12-02T21:07:47Z
START cont1106_private_graph_stable_placement_and_cold_fifo 2026-12-02T21:07:47Z
cont1106_private_graph_stable_placement_and_cold_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 1.38s 2026-12-02T21:07:49Z
START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-02T21:07:49Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 0.00s 2026-12-02T21:07:49Z
START cont1251_building_exact_single_flight_matrix 2026-12-02T21:07:49Z
cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 6.90s 2026-12-02T21:07:55Z
START cont1252_shared_preview_pressure_matrix 2026-12-02T21:07:55Z
cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 6.62s 2026-12-02T21:08:02Z
START cont1236_integrated_source_crash_matrix 2026-12-02T21:08:02Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 6.02s 2026-12-02T21:08:08Z
START cont1236_integrated_migration_crash_matrix 2026-12-02T21:08:08Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 9.02s 2026-12-02T21:08:17Z
START cont1237_group_rolling_writers_matrix 2026-12-02T21:08:17Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 7.20s 2026-12-02T21:08:24Z
DONE

START cont1242_unordered_tree_rolling_n4096 2026-12-02T21:07:47Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 112.98s 2026-12-02T21:09:39Z
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T21:09:39Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 57.93s 2026-12-02T21:10:37Z
START cont1233_compound_project_one_survivor_query 2026-12-02T21:10:37Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 40.41s 2026-12-02T21:11:18Z
START cont1232_nonidentical_query_forest_rolling 2026-12-02T21:11:18Z
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 38.02s 2026-12-02T21:11:56Z
START cont1231_aggregate_query_forest_budget 2026-12-02T21:11:56Z
cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 1.74s 2026-12-02T21:11:58Z
DONE

START cont1107_nonlinear_multi_query_concurrent_writers 2026-12-02T21:07:47Z
cont1107_nonlinear_multi_query_concurrent_writers exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 1.49s 2026-12-02T21:07:48Z
START cont1251_building_group_first 2026-12-02T21:07:48Z
cont1251_building_group_first exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 6.90s 2026-12-02T21:07:55Z
START cont1234_payload_lease_history 2026-12-02T21:07:55Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 2.76s 2026-12-02T21:07:58Z
START cont1237_group_off_turn_retry_matrix 2026-12-02T21:07:58Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 0.19s 2026-12-02T21:07:58Z
START cont1114_physical_only_budget_parks 2026-12-02T21:07:58Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 54.32s 2026-12-02T21:08:52Z
START cont1108_exact_ingress_rolling_certified_prefixes 2026-12-02T21:08:52Z
cont1108_exact_ingress_rolling_certified_prefixes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 16.70s 2026-12-02T21:09:09Z
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-02T21:09:09Z
cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 1.37s 2026-12-02T21:09:10Z
DONE

START cont1251_building_exact_physical_revoke 2026-12-02T21:09:28Z
cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 419 filtered out; finished in 395.34s 2026-12-02T21:16:03Z
START cont1115_bootstrap_revocation_at_actual_boundaries 2026-12-02T21:16:03Z
cont1115_bootstrap_revocation_at_actual_boundaries exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 51.27s 2026-12-02T21:16:55Z
DONE

START cont1115_guarded_recursive_query_lease 2026-12-02T21:12:19Z
cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 0.64s 2026-12-02T21:12:19Z
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-02T21:12:19Z
cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 8.95s 2026-12-02T21:12:28Z
START cont1117_live_reference_migration_crash 2026-12-02T21:12:28Z
cont1117_live_reference_migration_crash exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 2.45s 2026-12-02T21:12:31Z
DONE

START cont1114_native_page_debt_is_unique_and_refundable 2026-12-02T21:14:53Z
cont1114_native_page_debt_is_unique_and_refundable exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 0.00s 2026-12-02T21:14:53Z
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
CONT1108_PREFIX,0,0,writer_elapsed_ns=5916950,PASS
CONT1108_PREFIX,0,1,writer_elapsed_ns=4629768,PASS
CONT1108_PREFIX,0,2,writer_elapsed_ns=6481332,PASS
CONT1108_ROLLING,0,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,1,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,1,0,writer_elapsed_ns=5097073,PASS
CONT1108_PREFIX,1,1,writer_elapsed_ns=4534815,PASS
CONT1108_PREFIX,1,2,writer_elapsed_ns=3321663,PASS
CONT1108_ROLLING,1,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,2,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,2,0,writer_elapsed_ns=5370169,PASS
CONT1108_PREFIX,2,1,writer_elapsed_ns=5403956,PASS
CONT1108_PREFIX,2,2,writer_elapsed_ns=4312458,PASS
CONT1108_ROLLING,2,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,0,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,1,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,2,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=131600341 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=136606796 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=169422148 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=before_build source_committed_before_owner_resumed ns=242047802 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_reserved source_committed_before_owner_resumed ns=160111760 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_partial source_committed_before_owner_resumed ns=138375242 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=before_build source_committed_before_owner_resumed ns=190342435 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_reserved source_committed_before_owner_resumed ns=157777074 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_partial source_committed_before_owner_resumed ns=183236802 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=before_build source_committed_before_owner_resumed ns=268694102 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_reserved source_committed_before_owner_resumed ns=190252744 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_partial source_committed_before_owner_resumed ns=177546191 PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=0 kind=0 point=after_commit PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=0 kind=9 point=after_commit PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=1 kind=0 point=after_commit PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=1 kind=9 point=after_commit PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=2 kind=0 point=after_commit PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=extent_reserved PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=extent_staged PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=before_prepare PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=after_prepare PASS
CONT1117_LIVE_CRASH mode=2 kind=9 point=after_commit PASS
CONT1117_POST_CUTOVER_LIFECYCLE mode=0 create/delete/reject/cold PASS
CONT1117_LIVE_QUERY mode=0 kind=0 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=1 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=2 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=3 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=4 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=5 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=0 kind=11 stable_postings cold PASS
CONT1117_POST_CUTOVER_LIFECYCLE mode=1 create/delete/reject/cold PASS
CONT1117_LIVE_QUERY mode=1 kind=0 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=1 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=2 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=3 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=4 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=5 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=1 kind=11 stable_postings cold PASS
CONT1117_POST_CUTOVER_LIFECYCLE mode=2 create/delete/reject/cold PASS
CONT1117_LIVE_QUERY mode=2 kind=0 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=1 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=2 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=3 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=4 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=5 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=11 stable_postings cold PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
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
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=7.733 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=5 elapsed_ms=22.296 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=109 elapsed_ms=254.445 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=4.252 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=5 elapsed_ms=22.219 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=117 elapsed_ms=398.879 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=3.603 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=20.737 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=112 elapsed_ms=223.317 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=3.636 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=22.897 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=113 elapsed_ms=211.560 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=3.935 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=20.707 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=116 elapsed_ms=237.979 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=4.452 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=5 elapsed_ms=29.638 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=111 elapsed_ms=228.941 credit=(224, 3936, 8370640, 1041472) PASS
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56224 normalization_peak=288 key_backing_reserved=1760 message_peak=54256
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=119792 normalization_peak=288 key_backing_reserved=2816 message_peak=116416
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=45618.600 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56224 normalization_peak=288 key_backing_reserved=1760 message_peak=54256
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=119792 normalization_peak=288 key_backing_reserved=2816 message_peak=116416
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=27533.975 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56224 normalization_peak=288 key_backing_reserved=1760 message_peak=54256
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=119792 normalization_peak=288 key_backing_reserved=2816 message_peak=116416
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=32974.262 PASS
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=70976 committed=35488 discarded_loser=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=70976 committed=35488 discarded_loser=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=70976 committed=35488 discarded_loser=true PASS
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=80720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=80720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=80720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=9600 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
```

Integrated crash matrix 30/30 source and 42/42 migration passed on final A. Heavy exact physical-debt revoke/restart all three profiles completed. Started and unfinished: none. Nonzero exits excluding interrupted processes: none. Other unlisted planned tests not run.

## Next concrete owner cut

Do not keep expanding Query operator branches. Finish source-size-aware finite cold and resident/output lifetime contract for existing owners and actual validation/comparison work. In hot path `ordered_query_effect_changes1107` capture/count BTreeMaps and input maps still outside covered layouts; account or remove redundant storage using existing checked/persistent owners. `OrderedQueryLeaseReplay1107` physical-debt per-page multiset, step Vec, live record binding and retirement/drop still run in authority; preform exact successor/debt/step metadata outside FIFO using existing immutable predecessor pin, preserve live validation and one durable publisher. Important: `admission1090.rs` currently merges page debt under authority expressly because prefix retirement can change debt without changing graph cursor/pointer. A future off-turn debt successor must bind the exact live debt/anchor generation as well as graph predecessor, or use a proved bounded sparse reconciliation; graph pointer alone is insufficient. The same admission path clones `counts` twice, traverses all plans and join input envelopes and validates/binds record identity. Existing suffix record cap is not a bound on total bytes or actual computation. Prove compatible resource contracts before claiming #14, and actual bounded critical section / progress for #17 (archive/packing/append/sync/deallocation, bootstrap wait, 1/4/16 hostile writers, all profiles). Repeat #16 on final. No optional specialization, no cap raise, no cold rejection solely from a measurement.

## Changed original files

- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/direct_relation_root/physical_debt1114.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
