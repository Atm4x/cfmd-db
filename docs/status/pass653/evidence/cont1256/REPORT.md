# CONT1256 — preformed prefix retirement and exact-cap refund

Candidate A; input CONT1255 B. UTC start observed 2026-12-03T01:17:35+00:00; evidence cutoff 2026-12-03T01:39:58.730403+00:00. Elapsed before packaging approximately 1344s. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production cutover

- `kernel-persistent/src/ordered.rs`: factor existing maximum page layout; consuming removal envelope uses maximum page layout times six times tree height, covering path and sibling COW, bounded array growth and route rebuilds. Entry-count bound uses at least two root children and half-full nonroot pages of insert/remove-built trees (not arbitrary bulk builders). Existing insertion bounds unchanged. No allocator change or cap raise.
- `kernel-query/src/differential_program/ordered_occurrence1105.rs`: reserve retirement headroom in the same local covered high-water and existing shared preview token, on top of admitted preview peak, before positive replay ACK. No new pool. The reservation is deliberately conservative, not actual traffic. Sum of outstanding/pinned preview tokens still <= 16 MiB. A new accepted step pays for the later removal envelope, rather than asking a full pool for new ordinary preview credits. Covered peak now includes escrow: not directly comparable with the previous scratch-only metric.
- `kernel-plan/src/direct_relation_root/physical_debt1114.rs`: outer page debt map and nested histories retained as the single existing owner. Pre-admit outer removal or mutable path plus nested removal. Each physical span charges existing graph work; distinct outer keys <= 65,536, one history entry per page per step from unique production span enumeration and at most 256 records. On private prefix retirement, consume-remove sole page entries; otherwise mutate the private outer path and consume-remove nested key. Exact max endpoint / inspected-byte / fragment semantics preserved.
- `kernel-plan/src/direct_relation_root.rs`: `prepare_prefix1256` on immutable exact replay cut folds work/covered refunds and consumes persistent COW removals into a private successor outside authority. Sum of retiring steps' escrow funds all cumulative requested-layout reservations; no new shared reservation, no emergency allocation. Whole-prefix retirement uses empty maps. `PreparedQueryPrefix1256::publish` verifies exact predecessor and swaps roots, retains old replay/debt/step roots for destruction after release. Existing graph owner and record IDs unchanged. Test-only synchronous wrapper uses same prepare/apply code.
- `kernel-plan/src/runtime_impl/durable/admission1090.rs`: existing fixed 256-slot charge ring stores modular cumulative scalar costs and graph work; prefix located by binary search (<= 9 comparisons), refund is modular difference and cursor update. Correct because any outstanding suffix is bounded below each integer modulus; explicit wrap oracle. Old slots contain scalar metadata only. Added fixed metadata footprint is not included in signed-preview pool. Exact `GroupLeaseStamp1237` plus tail identifies pin and rejects stale candidates from append/refund/close. `enter_with_refund1256` pin/prepare outside FIFO, reacquire, check, drop stale candidate after releasing authority; at most 256 invalidations while one holder has not refunded this synchronized prefix, since each admitted append consumes original record credit. Closure ends the retry without applying refund. This is a finite retry count, not a latency or starvation proof.
- `rowless_runtime371.rs`: existing advanced-source retry after successful stage sync enters with preformed refund when an open rolling attempt remains. Last retry closes existing lease as before. Same before/after_credit_refund crash boundaries, exact source-cut certification, no new record publisher, no SQL route, fallback or backward compatibility. Old replay root dropped after store and FIFO release. `test_parts/segment_07.rs`: three-profile physical stale writer test extends existing real refund to full shared-pool pressure, synthetic reservation fills available slack; exact unchanged HEAD and cold/compaction checks preserved.

## Exact scoped evidence and gaps

Direct 3-root physical graph/debt fixture: 16,777,216 B pool full, 120,144 B escrow, 18,080 B cumulative requested retirement envelope; partial debt compared with independent remaining suffix, pinned predecessor and stale writer; exact release after last pin. 256-step oracle retires 128+128, total 5,305,520 B, first half 2,546,032 B, partial retirement requested 1,364,016 B versus escrow 1,370,112 B. Exact-cap three-profile runtime stale-replay refund 3/3, each 16,777,216 B pinned / 119,264 B live, same-head stale rejection, cold compact. Ring 384 records and 128+256 refund across slot and integer wrap; stale append/refund rejected. Park/closed lease controlled synthetic pressure 4096->0 B with original ticket; no claim this is a hostile physical parked workload with full pool. Original 30 source + 42 migration crash cases and 18 small group writer cohorts complete on candidate A (see exact exits). N4096 unordered tree all three profiles complete: bootstrap covered 14,107,888 B / work 352,899 / shared nodes 12, signed source credits 415/1007, retirement escrow 229,584 B vs requested 32,576 B. Marked small-cohort max holder 6,261,457 ns, 16 writers 109–119 stale retries. The increase in reserved layout is not measured heap growth. No timing comparison under controlled conditions.

Scoped retirement headroom does not establish a total process heap bound or prove all actual allocation requests: page envelope is for consuming edit-built maps, existing keys/values are scalars/shared Arcs, allocation overhead and comparison work not metered. Newly retained retirement successor pages remain live after retired step tokens release; no full resident lifetime accounting, and stale old resident pages are not yet independently tracked after step retirement. Must transfer actual retained backing to resident ownership or derive a consuming bound, not count same headroom twice. The conservative per-span worst-case escrow can reject near-cap previously admitted workloads; original physical filters are the acceptance criterion, not merely synthetic exact cap. Count-root deallocation, initial capture row arrays, output/value/Global backing, actual semantic work and finite cold recovery contract remain open. No proven complete CPU/I/O writer pause or hostile 1/4/16 progress. Do not treat 256 retries as a wall-clock bound.

## Validation and exact exits

Rust 1.100.0 offline locked, 4 GiB cgroup, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. All 5288 input manifest entries verified before edits. Full original harness type check `check --offline --locked -j2 -p kernel-plan --tests -p cfmd-runtime --features kernel-plan/allocation-probe` exit 0 (48.09s); final after test additions exit 0 (33.72s). Scoped `test --offline --locked -j1 -p kernel-plan --lib --no-run --features allocation-probe` exit 0 (2m17.74s, max RSS 3,279,520 KiB), 537 registered tests, 1310 unrelated registrations temporarily removed then all restored byte-for-byte. Changed 7 files: crates/kernel-persistent/src/ordered.rs, crates/kernel-plan/src/direct_relation_root.rs, crates/kernel-plan/src/direct_relation_root/physical_debt1114.rs, crates/kernel-plan/src/runtime_impl/durable/admission1090.rs, crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs, crates/kernel-plan/src/test_parts/segment_07.rs, crates/kernel-query/src/differential_program/ordered_occurrence1105.rs. Remaining 5281 input files unchanged. No whole-workspace suite; unchanged Semantics/Aggregate suites not rerun. Physical filters single-threaded, some running concurrently in separate processes within the same cgroup; timing is not controlled comparison.

Completed passing filters: 43. Nonpassing/incomplete exit filters: cont1251_building_exact_physical_revoke. Started but no exit at cutoff: none. Unstarted prior filters: none. Unstarted mandatory prior filters must not be counted as passes. Any exit 143/terminated filter is incomplete even if an intermediate profile printed PASS. The heavy exact-physical revoke printed mode 0 and mode 1 PASS, then was terminated at cycle cutoff before mode 2 completed. One redundant nonidentical forest rerun was canceled after its separate full exit-0 run, not counted as another completed filter. Exact batch logs retain both exits.

Query suite:
```
    Finished `test` profile [unoptimized] target(s) in 1m 09s
test result: ok. 415 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 51.90s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
	Maximum resident set size (kbytes): 1191860
EXIT=0
```

### c1256-batch-boundary
```
START cont1115_bootstrap_revocation_at_actual_boundaries 2026-12-03T01:35:50Z
cont1115_bootstrap_revocation_at_actual_boundaries exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 59.38s 2026-12-03T01:36:49Z
DONE
```

### c1256-batch-forest
```
START cont1232_nonidentical_query_forest_rolling 2026-12-03T01:38:55Z
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 33.64s 2026-12-03T01:39:29Z
DONE
```

### c1256-batch-heavy
```
START cont1251_building_exact_physical_revoke 2026-12-03T01:35:11Z
Terminated
cont1251_building_exact_physical_revoke exit=143  2026-12-03T01:39:56Z
DONE
```

### c1256-batch-large
```
START cont1242_unordered_tree_rolling_n4096 2026-12-03T01:35:11Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 127.34s 2026-12-03T01:37:18Z
START cont1115_bootstrap_physical_budget_revokes 2026-12-03T01:37:18Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 53.07s 2026-12-03T01:38:11Z
START cont1114_physical_only_budget_parks 2026-12-03T01:38:11Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 52.62s 2026-12-03T01:39:04Z
START cont1233_compound_project_one_survivor_query 2026-12-03T01:39:04Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 36.25s 2026-12-03T01:39:40Z
START cont1232_nonidentical_query_forest_rolling 2026-12-03T01:39:40Z
Terminated
cont1232_nonidentical_query_forest_rolling exit=143  2026-12-03T01:39:56Z
DONE
```

### c1256-batch-quick
```
START cont1255_source_counts_sparse_alias_admission 2026-12-03T01:35:11Z
cont1255_source_counts_sparse_alias_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.03s 2026-12-03T01:35:11Z
START cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane 2026-12-03T01:35:11Z
cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.01s 2026-12-03T01:35:11Z
START cont1126_join_transformed_migration 2026-12-03T01:35:11Z
cont1126_join_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.64s 2026-12-03T01:35:12Z
START cont1126_join_passthrough_migration 2026-12-03T01:35:12Z
cont1126_join_passthrough_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.79s 2026-12-03T01:35:14Z
START cont1127_product_transformed_migration 2026-12-03T01:35:14Z
cont1127_product_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.80s 2026-12-03T01:35:16Z
START cont1127_product_passthrough_migration 2026-12-03T01:35:16Z
cont1127_product_passthrough_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.73s 2026-12-03T01:35:18Z
START cont1126_join_crash_matrix 2026-12-03T01:35:18Z
cont1126_join_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.36s 2026-12-03T01:35:19Z
START cont1127_product_crash_matrix 2026-12-03T01:35:19Z
cont1127_product_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.46s 2026-12-03T01:35:21Z
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-03T01:35:21Z
cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.23s 2026-12-03T01:35:22Z
START cont1234_payload_lease_history 2026-12-03T01:35:22Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.88s 2026-12-03T01:35:25Z
START cont1115_guarded_recursive_query_lease 2026-12-03T01:35:25Z
cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.50s 2026-12-03T01:35:25Z
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-03T01:35:25Z
cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 7.24s 2026-12-03T01:35:33Z
START cont1117_live_reference_migration_crash 2026-12-03T01:35:33Z
cont1117_live_reference_migration_crash exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.38s 2026-12-03T01:35:35Z
START cont1107_nonlinear_multi_query_concurrent_writers 2026-12-03T01:35:35Z
cont1107_nonlinear_multi_query_concurrent_writers exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.66s 2026-12-03T01:35:37Z
START cont1237_group_off_turn_retry_matrix 2026-12-03T01:35:37Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.16s 2026-12-03T01:35:37Z
START cont1216_group_building_revocation_matrix 2026-12-03T01:35:37Z
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.13s 2026-12-03T01:35:38Z
START cont1108_exact_ingress_rolling_certified_prefixes 2026-12-03T01:35:38Z
cont1108_exact_ingress_rolling_certified_prefixes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 20.79s 2026-12-03T01:35:59Z
START cont1231_aggregate_query_forest_budget 2026-12-03T01:35:59Z
cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 2.06s 2026-12-03T01:36:01Z
START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-03T01:36:01Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T01:36:01Z
START cont1106_private_graph_stable_placement_and_cold_fifo 2026-12-03T01:36:01Z
cont1106_private_graph_stable_placement_and_cold_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 1.39s 2026-12-03T01:36:02Z
START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-03T01:36:02Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T01:36:02Z
START cont1243_building_capture_layout_matches_replay 2026-12-03T01:36:02Z
cont1243_building_capture_layout_matches_replay exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T01:36:02Z
START cont1114_native_page_debt_is_unique_and_refundable 2026-12-03T01:36:02Z
cont1114_native_page_debt_is_unique_and_refundable exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T01:36:02Z
START cont1090_durable_admission_fifo_poison_and_no_barge 2026-12-03T01:36:02Z
cont1090_durable_admission_fifo_poison_and_no_barge exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.05s 2026-12-03T01:36:02Z
START cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo 2026-12-03T01:36:02Z
cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.12s 2026-12-03T01:36:02Z
START cont1115_revoked_lease_cannot_capture_replacement 2026-12-03T01:36:02Z
cont1115_revoked_lease_cannot_capture_replacement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T01:36:02Z
DONE
```

### c1256-batch-urgent
```
START cont1255_charge_ring_wrap_and_refund 2026-12-03T01:35:11Z
cont1255_charge_ring_wrap_and_refund exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.01s 2026-12-03T01:35:11Z
START cont1255_park_releases_preview_before_wait 2026-12-03T01:35:11Z
cont1255_park_releases_preview_before_wait exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.00s 2026-12-03T01:35:11Z
START cont1253_graph_successor_exact_admission 2026-12-03T01:35:11Z
cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.01s 2026-12-03T01:35:11Z
START cont1254_replay_page_boundaries_and_retirement 2026-12-03T01:35:11Z
cont1254_replay_page_boundaries_and_retirement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 0.02s 2026-12-03T01:35:11Z
START cont1254_stale_replay_after_refund_matrix 2026-12-03T01:35:11Z
cont1254_stale_replay_after_refund_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 6.90s 2026-12-03T01:35:18Z
START cont1236_integrated_source_crash_matrix 2026-12-03T01:35:18Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 6.18s 2026-12-03T01:35:24Z
START cont1236_integrated_migration_crash_matrix 2026-12-03T01:35:24Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 8.68s 2026-12-03T01:35:33Z
START cont1237_group_rolling_writers_matrix 2026-12-03T01:35:33Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 6.72s 2026-12-03T01:35:39Z
START cont1252_shared_preview_pressure_matrix 2026-12-03T01:35:39Z
cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 7.69s 2026-12-03T01:35:47Z
START cont1251_building_exact_single_flight_matrix 2026-12-03T01:35:47Z
cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 9.75s 2026-12-03T01:35:57Z
START cont1251_building_group_first 2026-12-03T01:35:57Z
cont1251_building_group_first exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 536 filtered out; finished in 11.10s 2026-12-03T01:36:08Z
DONE
```

## Selected actual oracle output

### cont1115_bootstrap_revocation_at_actual_boundaries
```
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=before_build source_committed_before_owner_resumed ns=661263638 PASS
CONT1115_BOOTSTRAP_RESTART mode=0 point=before_build cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_reserved source_committed_before_owner_resumed ns=208259725 PASS
CONT1115_BOOTSTRAP_RESTART mode=0 point=extent_reserved cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_partial source_committed_before_owner_resumed ns=158829680 PASS
CONT1115_BOOTSTRAP_RESTART mode=0 point=extent_partial cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=before_build source_committed_before_owner_resumed ns=191237686 PASS
CONT1115_BOOTSTRAP_RESTART mode=1 point=before_build cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_reserved source_committed_before_owner_resumed ns=185982382 PASS
CONT1115_BOOTSTRAP_RESTART mode=1 point=extent_reserved cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_partial source_committed_before_owner_resumed ns=144685658 PASS
CONT1115_BOOTSTRAP_RESTART mode=1 point=extent_partial cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=before_build source_committed_before_owner_resumed ns=219447216 PASS
CONT1115_BOOTSTRAP_RESTART mode=2 point=before_build cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_reserved source_committed_before_owner_resumed ns=175525797 PASS
CONT1115_BOOTSTRAP_RESTART mode=2 point=extent_reserved cold_compact PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_partial source_committed_before_owner_resumed ns=172571159 PASS
CONT1115_BOOTSTRAP_RESTART mode=2 point=extent_partial cold_compact PASS
```

### cont1242_unordered_tree_rolling_n4096
```
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=50837.224 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=27826.691 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=41196.416 PASS
```

### cont1115_bootstrap_physical_budget_revokes
```
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=129586060 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=146403362 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=137948129 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
```

### cont1114_physical_only_budget_parks
```
CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
```

### cont1117_live_reference_query_order_and_cold_recovery
```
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
```

### cont1255_charge_ring_wrap_and_refund
```
CONT1255_CHARGE_RING records=384 refunded=128+256 wrapped=true integer_wrap=true stale_append=true stale_refund=true no_growth=true credit_exact=true PASS
```

### cont1255_park_releases_preview_before_wait
```
CONT1255_PARK_RELEASE reserved_before=4096 reserved_parked=0 ticket_preserved=true PASS
```

### cont1253_graph_successor_exact_admission
```
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=120144 requested=18080 stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=131856 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
```

### cont1254_replay_page_boundaries_and_retirement
```
CONT1254_REPLAY_PAGES records=256 retired=128+128 total=5305520 prefix=2546032 private_binding=true pinned_refund=true released=true PASS
```

### cont1254_stale_replay_after_refund_matrix
```
CONT1254_REFUND_STALE mode=0 pinned_bytes=16777216 live_bytes=119264 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=0 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=1 pinned_bytes=16777216 live_bytes=119264 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=1 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=2 pinned_bytes=16777216 live_bytes=119264 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=2 exact_rows=true cold_compact=true released=true PASS
```

### cont1236_integrated_source_crash_matrix
```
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
```

### cont1236_integrated_migration_crash_matrix
```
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
```

### cont1237_group_rolling_writers_matrix
```
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.343 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=5 elapsed_ms=30.436 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=113 elapsed_ms=188.047 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=4.947 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=27.006 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=109 elapsed_ms=207.182 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=6.531 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=31.617 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=113 elapsed_ms=216.074 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=9.800 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=27.830 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=109 elapsed_ms=205.958 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=6.378 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=32.159 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=119 elapsed_ms=295.587 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=5.035 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=24.193 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=115 elapsed_ms=246.938 credit=(224, 3936, 8370640, 1041312) PASS
```

### cont1251_building_exact_single_flight_matrix
```
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=608928 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=608928 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=608928 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
```

### cont1251_building_exact_physical_revoke
```
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
```
