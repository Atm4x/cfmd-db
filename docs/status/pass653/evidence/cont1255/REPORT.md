# CONT1255 — prepared sparse source counts and fixed charge queue

Candidate B; input CONT1254 A. UTC start observed 2026-12-02T21:38:46+00:00, evidence cutoff 2026-12-02T21:58:22.944382+00:00, elapsed 19m 36s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production change

- `kernel-query/src/differential_program/ordered_occurrence1105.rs`: cardinality transfer takes a count accessor instead of a whole copied map; temporary mass and delta maps use PersistentOrdMap with existing COW layout admission and retirement, and TreeJoin role scratch arrays are reserved before allocation. Charge visited plan nodes and roles. Existing initial estimate and bound API used by current callers are retained (not a second runtime Query executor). Capture/input maps in ordered graph and forest now persistent, reserve insertion paths; shallow capture diagnostic remains separate. Generic graph build still clones row arrays without a new row-layout reservation; forest capture map reserve is conservative through preview end. Query tests adapt input-map constructors.
- `kernel-plan/src/direct_relation_root.rs`: `preview_effect_with1255` executes preparation of count successor within the existing shared ledger and returns it together with the private replay successor. Source edit and count maps use persistent layouts and metered mutation visits, private get_mut; release temporary count table before row capture. Uncached graph advance retires capture map reserve after drop. Existing shallow capture diagnostic remains distinct from total covered layout.
- `kernel-plan/src/runtime_impl/durable/admission1090.rs` and `rowless_runtime371.rs`: `NonlinearAdmission1107.counts` persistent, immutable join alias list Arc. Pin exact count root, prepare successor with creates/deletes/update and sparse positive insertions outside FIFO. Upper count equals old count plus all creates (no deletion credit in upper bound); preserve old alias and product formula. Node/role visits and count COW pages are included in signed shared ledger. Validate exact count predecessor with original replay cut; publication consumes already prepared successor and join work. Removes two full map copies from FIFO, no second count owner. Old resident backing after step retirement remains incompletely covered. Some predecessor destruction still under authority.
- Replace separate `charges1112` Vec with fixed 256-slot metadata-allocated ring `LeaseChargeQueue1255` at the original hard residual record ceiling; no suffix shifting or growth during charge/refund. Rust 1.100 allocator-aware VecDeque is unstable (first full check failed); fixed ring used instead. Refund still scans consumed prefix and mutates replay/debt under FIFO. Fixed ring is not a new WAL or publisher.
- Park path releases the store and writer authority, drops private pending/preview/relational ownership before waiting on original FIFO ticket; on revoked/no-lease path, drop turn before private owners. Test uses controlled synthetic shared reservation, not heavy physical preview. No change in format, fallback, caps or SQL routing.

## Scoped proof and remaining blockers

The count successor is determined by the exact immutable predecessor, and the sparse positive overlay preserves original upper count under interleaved deletion/insertion. Self-join roles each query the same upper count; repeated roles are deliberately not deduplicated. Private capture and transfer tables use existing COW bound; 4096-relation sparse oracle visits 11 logical units, 4 aliases, one affected relation, old count 7, net count 8, upper count 9, join work 344, covered peak 14568 B. Exact/one-byte-short/underflow and pinned predecessor verified. This is not a universal bound on all semantic validation or comparisons. Source capture row/backing and generic initial estimators, resident graph/count/output backing, full effect and record clones, allocator overhead, all cold paths and lifetime accounting still need coverage. Some count/root destruction can still occur under authority. New metering can conservatively reject workloads near the existing logical or byte cap; no cap raise. Original physical credit and logical work remain distinct.

Ring oracle: 256 charges, refund 128, append 128, refund 256, exact order and credit, no growth. Park oracle releases controlled 4096 B to zero before wait while retaining ticket. Prefix retirement still mutates maps under FIFO; need exact off-turn successor with stale cut and physical credit checks; count predecessor retirement and remaining archive/packing/encryption/append/sync/retry/authority still open. No proven starvation freedom or whole-turn wall-clock bound; I/O requires an explicit conditional service bound. Independent cold replay remains measurement-only: fixed incremental scratch cannot imply equal fixed full cold recovery memory. Need source-size-aware compatible resident/output/transient contract, no artificial cap preventing reopening acknowledged states. #14/#17 remain open. No grammar expansion.

## Validation

All 5286 input SHA entries checked before edits. Initial query test type check failed on ten explicit test input constructors (exit 101), fixed. First full check with allocator VecDeque exit 101 (unstable allocator_ext), replaced fixed ring. Final complete original harness type check Rust 1.100.0 offline locked `check -j2 -p kernel-plan --tests -p cfmd-runtime --features kernel-plan/allocation-probe` exit 0, 38.66s; scoped physical harness `test -j1 --lib --no-run`, 437 tests registered, exit 0, 2m15.52s, max RSS 3,067,192 KiB. 1414 unrelated registrations temporarily removed, restored byte-for-byte; required crash workers retained. Query suite exit 0, 415 PASS, 21 existing ignored, 0 failed, 2+2 integrations PASS; unit runtime 94.91s. CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, 4 GiB cgroup. Five original files changed, remaining 5281 unchanged. Unchanged Semantics/Persistent/Aggregate suites not rerun. Individual physical filters single-threaded, some concurrently in separate processes within same cgroup; timing is not controlled comparison. No whole-workspace suite.

Both original integrated crash matrices 30/30 source and 42/42 migration pass; 18 small writer cohorts pass, reported max holder 4074689 ns, 16 writers 109–117 stale retries. N4096 completed printed profiles 3/3; observed bootstrap covered 14,107,888 B (previous 14,107,616), 352,899 logical work, 12 shared nodes, actual source credit work 415/1007 (previous 412/1001), now includes capture mutation visits. Heavy exact revoke/restart completed printed profiles 1/3. See exact exits below; printed intermediate profiles are not complete filter exit. No controlled performance or total RSS improvement claim.

### Exact executed filters (43 completed passing)

```
START cont1255_source_counts_sparse_alias_admission 2026-12-02T21:52:42Z
cont1255_source_counts_sparse_alias_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.03s 2026-12-02T21:52:42Z
START cont1255_charge_ring_wrap_and_refund 2026-12-02T21:52:42Z
cont1255_charge_ring_wrap_and_refund exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s 2026-12-02T21:52:42Z
START cont1255_park_releases_preview_before_wait 2026-12-02T21:52:42Z
cont1255_park_releases_preview_before_wait exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s 2026-12-02T21:52:42Z
START cont1253_graph_successor_exact_admission 2026-12-02T21:52:42Z
cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.01s 2026-12-02T21:52:42Z
START cont1254_replay_page_boundaries_and_retirement 2026-12-02T21:52:42Z
cont1254_replay_page_boundaries_and_retirement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.01s 2026-12-02T21:52:42Z
START cont1254_stale_replay_after_refund_matrix 2026-12-02T21:52:42Z
cont1254_stale_replay_after_refund_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 7.48s 2026-12-02T21:52:50Z
START cont1236_integrated_source_crash_matrix 2026-12-02T21:52:50Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 7.70s 2026-12-02T21:52:57Z
START cont1236_integrated_migration_crash_matrix 2026-12-02T21:52:57Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 10.58s 2026-12-02T21:53:08Z
START cont1237_group_rolling_writers_matrix 2026-12-02T21:53:08Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 6.64s 2026-12-02T21:53:15Z
START cont1252_shared_preview_pressure_matrix 2026-12-02T21:53:15Z
cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 6.49s 2026-12-02T21:53:21Z
START cont1251_building_exact_single_flight_matrix 2026-12-02T21:53:21Z
cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 6.53s 2026-12-02T21:53:28Z
START cont1251_building_group_first 2026-12-02T21:53:28Z
cont1251_building_group_first exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 6.88s 2026-12-02T21:53:34Z
START cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane 2026-12-02T21:53:34Z
cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s 2026-12-02T21:53:35Z
DONE

START cont1242_unordered_tree_rolling_n4096 2026-12-02T21:52:42Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 112.19s 2026-12-02T21:54:34Z
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T21:54:34Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 52.98s 2026-12-02T21:55:27Z
START cont1114_physical_only_budget_parks 2026-12-02T21:55:27Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 56.75s 2026-12-02T21:56:24Z
START cont1233_compound_project_one_survivor_query 2026-12-02T21:56:24Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 42.75s 2026-12-02T21:57:07Z
START cont1232_nonidentical_query_forest_rolling 2026-12-02T21:57:07Z
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 37.97s 2026-12-02T21:57:45Z
DONE

START cont1126_join_transformed_migration 2026-12-02T21:52:42Z
cont1126_join_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 1.43s 2026-12-02T21:52:43Z
START cont1126_join_passthrough_migration 2026-12-02T21:52:43Z
cont1126_join_passthrough_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 2.24s 2026-12-02T21:52:46Z
START cont1127_product_transformed_migration 2026-12-02T21:52:46Z
cont1127_product_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 1.93s 2026-12-02T21:52:48Z
START cont1127_product_passthrough_migration 2026-12-02T21:52:48Z
cont1127_product_passthrough_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 2.15s 2026-12-02T21:52:50Z
START cont1126_join_crash_matrix 2026-12-02T21:52:50Z
cont1126_join_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 1.39s 2026-12-02T21:52:51Z
START cont1127_product_crash_matrix 2026-12-02T21:52:51Z
cont1127_product_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 1.96s 2026-12-02T21:52:53Z
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-02T21:52:53Z
cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 2.00s 2026-12-02T21:52:55Z
START cont1234_payload_lease_history 2026-12-02T21:52:55Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 3.09s 2026-12-02T21:52:58Z
DONE

START cont1115_guarded_recursive_query_lease 2026-12-02T21:54:20Z
cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.50s 2026-12-02T21:54:21Z
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-02T21:54:21Z
cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 7.14s 2026-12-02T21:54:28Z
START cont1117_live_reference_migration_crash 2026-12-02T21:54:28Z
cont1117_live_reference_migration_crash exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 1.98s 2026-12-02T21:54:30Z
START cont1115_bootstrap_revocation_at_actual_boundaries 2026-12-02T21:54:30Z
cont1115_bootstrap_revocation_at_actual_boundaries exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 54.00s 2026-12-02T21:55:24Z
DONE

START cont1251_building_exact_physical_revoke 2026-12-02T21:54:20Z
cont1251_building_exact_physical_revoke exit=143  2026-12-02T21:58:21Z
DONE

START cont1107_nonlinear_multi_query_concurrent_writers 2026-12-02T21:56:26Z
cont1107_nonlinear_multi_query_concurrent_writers exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 1.37s 2026-12-02T21:56:27Z
START cont1237_group_off_turn_retry_matrix 2026-12-02T21:56:27Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.31s 2026-12-02T21:56:27Z
START cont1216_group_building_revocation_matrix 2026-12-02T21:56:27Z
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.98s 2026-12-02T21:56:28Z
START cont1108_exact_ingress_rolling_certified_prefixes 2026-12-02T21:56:28Z
cont1108_exact_ingress_rolling_certified_prefixes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 18.03s 2026-12-02T21:56:47Z
START cont1231_aggregate_query_forest_budget 2026-12-02T21:56:47Z
cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 1.64s 2026-12-02T21:56:48Z
DONE

START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-02T21:57:38Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s 2026-12-02T21:57:38Z
DONE

START cont1106_private_graph_stable_placement_and_cold_fifo 2026-12-02T21:57:56Z
cont1106_private_graph_stable_placement_and_cold_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 1.11s 2026-12-02T21:57:58Z
START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-02T21:57:58Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s 2026-12-02T21:57:58Z
START cont1243_building_capture_layout_matches_replay 2026-12-02T21:57:58Z
cont1243_building_capture_layout_matches_replay exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s 2026-12-02T21:57:58Z
START cont1114_native_page_debt_is_unique_and_refundable 2026-12-02T21:57:58Z
cont1114_native_page_debt_is_unique_and_refundable exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s 2026-12-02T21:57:58Z
START cont1090_durable_admission_fifo_poison_and_no_barge 2026-12-02T21:57:58Z
cont1090_durable_admission_fifo_poison_and_no_barge exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.02s 2026-12-02T21:57:58Z
START cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo 2026-12-02T21:57:58Z
cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.02s 2026-12-02T21:57:58Z
START cont1115_revoked_lease_cannot_capture_replacement 2026-12-02T21:57:58Z
cont1115_revoked_lease_cannot_capture_replacement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 436 filtered out; finished in 0.00s 2026-12-02T21:57:58Z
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
CONT1108_PREFIX,0,0,writer_elapsed_ns=26428861,PASS
CONT1108_PREFIX,0,1,writer_elapsed_ns=6370996,PASS
CONT1108_PREFIX,0,2,writer_elapsed_ns=3624179,PASS
CONT1108_ROLLING,0,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,1,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,1,0,writer_elapsed_ns=6243673,PASS
CONT1108_PREFIX,1,1,writer_elapsed_ns=5433920,PASS
CONT1108_PREFIX,1,2,writer_elapsed_ns=4575776,PASS
CONT1108_ROLLING,1,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,2,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,2,0,writer_elapsed_ns=7398006,PASS
CONT1108_PREFIX,2,1,writer_elapsed_ns=9678633,PASS
CONT1108_PREFIX,2,2,writer_elapsed_ns=5359910,PASS
CONT1108_ROLLING,2,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,0,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,1,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,2,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=130164201 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=137970544 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=138791999 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=before_build source_committed_before_owner_resumed ns=216831144 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_reserved source_committed_before_owner_resumed ns=142091300 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_partial source_committed_before_owner_resumed ns=169553273 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=before_build source_committed_before_owner_resumed ns=218460477 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_reserved source_committed_before_owner_resumed ns=157366879 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_partial source_committed_before_owner_resumed ns=143401853 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=before_build source_committed_before_owner_resumed ns=222685558 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_reserved source_committed_before_owner_resumed ns=189564538 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_partial source_committed_before_owner_resumed ns=217582345 PASS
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
CONT1126_JOIN_CRASH mode=0 point=extent_reserved PASS
CONT1126_JOIN_CRASH mode=0 point=extent_staged PASS
CONT1126_JOIN_CRASH mode=0 point=before_prepare PASS
CONT1126_JOIN_CRASH mode=0 point=after_prepare PASS
CONT1126_JOIN_CRASH mode=0 point=after_commit PASS
CONT1126_JOIN_CRASH mode=1 point=extent_reserved PASS
CONT1126_JOIN_CRASH mode=1 point=extent_staged PASS
CONT1126_JOIN_CRASH mode=1 point=before_prepare PASS
CONT1126_JOIN_CRASH mode=1 point=after_prepare PASS
CONT1126_JOIN_CRASH mode=1 point=after_commit PASS
CONT1126_JOIN_CRASH mode=2 point=extent_reserved PASS
CONT1126_JOIN_CRASH mode=2 point=extent_staged PASS
CONT1126_JOIN_CRASH mode=2 point=before_prepare PASS
CONT1126_JOIN_CRASH mode=2 point=after_prepare PASS
CONT1126_JOIN_CRASH mode=2 point=after_commit PASS
CONT1126_DIRECT_JOIN mode=0 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=0 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=0 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=0 staged=true passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=true passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=false passthrough=false two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=true passthrough=false two_queries retry=2 cold=2 PASS
CONT1127_PRODUCT_CRASH mode=0 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=after_commit binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=after_commit binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=after_commit binary=false nary=false multi=false cyclic=false PASS
CONT1216_BUILDING_REVOCATION mode=0 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=1 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=2 exact_prefix_refund=true reissue=true PASS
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
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.365 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=18.795 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=109 elapsed_ms=237.218 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=4.065 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=38.252 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=114 elapsed_ms=176.838 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=3.913 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=17.032 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=109 elapsed_ms=236.603 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=6.717 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=16.671 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=113 elapsed_ms=162.251 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=8.504 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=18.916 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=112 elapsed_ms=186.920 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=5.368 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=16.582 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=117 elapsed_ms=186.560 credit=(224, 3936, 8370640, 1041312) PASS
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107888 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500336 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=374 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56560 normalization_peak=288 key_backing_reserved=1760 message_peak=54592
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=0 coordinates=29 bytes=4804 work=415
CONT1232_FOREST_PREVIEW shared_nodes=12 work=935 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=120272 normalization_peak=288 key_backing_reserved=2816 message_peak=116896
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=1 coordinates=54 bytes=9530 work=1007
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=47640.617 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107888 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500336 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=374 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56560 normalization_peak=288 key_backing_reserved=1760 message_peak=54592
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=0 coordinates=29 bytes=4804 work=415
CONT1232_FOREST_PREVIEW shared_nodes=12 work=935 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=120272 normalization_peak=288 key_backing_reserved=2816 message_peak=116896
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=1 coordinates=54 bytes=9530 work=1007
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=25844.137 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107888 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500336 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=374 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56560 normalization_peak=288 key_backing_reserved=1760 message_peak=54592
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=0 coordinates=29 bytes=4804 work=415
CONT1232_FOREST_PREVIEW shared_nodes=12 work=935 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=120272 normalization_peak=288 key_backing_reserved=2816 message_peak=116896
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=1 coordinates=54 bytes=9530 work=1007
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=31806.369 PASS
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=71232 committed=35616 discarded_loser=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=71232 committed=35616 discarded_loser=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=71232 committed=35616 discarded_loser=true PASS
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=81440 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=81440 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=81440 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=11712 stale_peak=11904 fresh_peak=11712 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=11712 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
CONT1254_REPLAY_PAGES records=256 retired=128+128 total=2563248 prefix=1174896 private_binding=true pinned_refund=true released=true PASS
CONT1254_REFUND_STALE mode=0 pinned_bytes=81440 live_bytes=26480 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=0 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=1 pinned_bytes=81440 live_bytes=26480 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=1 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=2 pinned_bytes=81440 live_bytes=26480 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=2 exact_rows=true cold_compact=true released=true PASS
CONT1255_CHARGE_RING records=384 refunded=128+256 wrapped=true no_growth=true credit_exact=true PASS
CONT1255_PARK_RELEASE reserved_before=4096 reserved_parked=0 ticket_preserved=true PASS
test runtime_impl::cont1255_source_counts_sparse_alias_admission ... CONT1255_COUNTS relations=4096 affected=1 aliases=4 peak=14568 visits=11 join_work=344 exact=true one_short=true underflow=true pinned=true PASS
```

Started and unfinished/interrupted: cont1251_building_exact_physical_revoke. Nonzero exits excluding interrupted processes: none. Tests not listed were not run in this cycle. No gate promotion.
