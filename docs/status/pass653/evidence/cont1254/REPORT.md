# CONT1254 — prepared replay and physical-debt successor outside FIFO

Candidate A; input CONT1253 A. UTC start observed 2026-12-02T21:18:29+00:00, evidence cutoff 2026-12-02T21:37:52.337422+00:00, elapsed 19m 23s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production change

- `kernel-plan/direct_relation_root.rs`: `OrderedQueryLeaseReplay1107.steps` is now one persistent ordered map keyed by target revision, with Arc preview values. The physical debt owner is Arc-shared. `PreparedOrderedQueryReplay1254` owns the exact predecessor snapshot, transition and fully formed successor (or physical rejection), prepared in the existing covered work ledger outside FIFO. Reserve checked COW path and insertion growth before constructing the preview reservation; actual record ID is assigned by the existing WAL callback, not predicted. After record/effect identity and exact replay cut validation, the single unbound entry is bound in a private path (runtime assertion requires zero COW layout) and the existing publisher transfers the successor. Cut equality includes graph and debt Arc identity, replay root, anchor, work and covered counters. No repeated debt computation or replay append in ACK. Suffix certification verifies the same contiguous record/effect identities by ranked map iteration. Prefix retirement pins the superseded whole snapshot until after the turn instead of cloning/collecting removed records; prefix mutation itself still occurs under authority.
- `kernel-plan/direct_relation_root/physical_debt1114.rs`: per-page endpoint multiset uses the existing persistent ordered map keyed by (bytes, revision), replacing the nested BTreeMap. Both levels reserve existing COW/map layouts through the same shared signed-preview ledger; count one actual visit per span; enforce original residual page/byte policies. Exact maximum endpoint and prefix refund retained. No numerical cap raise.
- `kernel-plan/runtime_impl/durable/admission1090.rs`: ordinary and atomic group preparation pin exact replay cuts, not only graph pointer; bootstrap seed used if replay not yet active. Pending charge owns the already bound replay. Stale candidates retain old pins until the guard leaves the turn; charge retained on failed durable preparation until guard drop. ACK moves the preformed replay. `rowless_runtime371.rs`: transfer owned preview instead of cloning it. One WAL and physical publisher, no storage-format change, fallback or compatibility code.
- Test additions: exact graph/debt/replay oracle with stale same-graph refund, one-short local/shared rejection, private record binding and pointer identity; 256 replay appends exercising persistent page boundaries then retirement of 128+128 while pinned, exact pool release; three-profile physical race of a prepared third write with refund of first write (same source HEAD), rejects stale, no credit loss, retries and verifies exact rows/cold/compaction. Existing physical debt and covered suffix boundary tests retained, adapted to persistent representation.

## Scoped resource contract and limitations

The new successor is a function of the exact immutable replay cut. A refund may change that cut without changing graph pointer or source HEAD, hence checking only graph identity is insufficient. New step insertion and debt map construction use the shared signed covered ledger before allocation; actual record binding is a scalar update of an already private entry. The 16 MiB limit is unchanged. The new reservation covers enumerated requested layouts, not allocator overhead, all reachable heap, or all affected work. Source capture/count/input maps and some effect/record clones, resident/retained graph and debt backing, full comparison/validation work and source-size-dependent cold output remain outside the proved bound. Pinned old steps may retain reservations after refund; exact shared pressure remains retry, not lease credit loss. Parking and guard lifetimes require further review; a parked or stale candidate may hold old backing longer, so no fairness guarantee. Prefix retirement still mutates maps under FIFO and its COW allocations are not fully admitted; old root destruction is deferred but retirement work is not. The separate existing `AdmissionLeaseState1098.charges1112` vector still appends under authority and scans/rotates on refund; it is not the replay step map removed here. Live record/authority comparisons, exact retry, epoch archive reads, residual packing/encryption, append/sync, initial bootstrap wait, final publication and other critical sections remain. No claim of constant whole-turn cost or starvation freedom.

Cold replay remains independent and measurement-only: fixed incremental scratch cap does not imply cold recomputation fits the same 16 MiB. Need a finite source-size-aware resident/output/transient contract compatible with hot acceptance, not a new fixed cap rejection. #14 and #17 remain open. No grammar expansion.

## Validation

All 5284 input SHA-256 entries verified before changes. Final full original harness type check Rust 1.100.0 offline locked `check -j2 -p kernel-plan --tests -p cfmd-runtime --features kernel-plan/allocation-probe` exit 0, 40.38s; previous full production check exit 0, 38.40s. Scoped physical harness build `test -j1 --lib --no-run`, 424 registered, exit 0, 1m22.26s, max RSS 3,072,916 KiB; additional test-only build 426 registered, exit 0, 1m16.38s, max RSS 3,008,488 KiB. CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, 4 GiB cgroup. Both scoped registrations restored byte-for-byte; original crash workers retained. Production code identical in both builds. Five changed original files; other 5279 match input. Unchanged Query/Semantics/Persistent/Aggregate suites not rerun; no whole-workspace suite. Single-threaded individual physical tests run in parallel processes under same cgroup. Timing enabled; no comparable allocation traffic benchmark.

New exact oracle first peak 11584 B, stale second 11776 B, fresh after retirement 11584 B. 256 steps reserved 2563248 B, prefix 1174896 B, pin and final release checked. Real refund race three profiles: pinned 80720 B, live 26240 B after rejecting stale candidate, exact same-HEAD refund and retry. N4096 five roots, 17,167,292,415 logical combinations, bootstrap covered 14,107,616 B, work 352,899, shared nodes 12; graph-stage signed diagnostics 56224/119792 B and 371/929 work logged BEFORE new debt/replay charge, not final reservation. Actual source credit work 412/1001 (previous 404/991); page-span visits now charged. All three profiles complete rolling and cold compaction. 18 small group cohorts: max reported holder 2,645,673 ns, 16 writers 109–119 stale retries. Not an upper bound and not a hostile workload/starvation proof. Both integrated crash matrices pass 30/30 source and 42/42 migration on final production candidate. Heavy exact revoke/restart completed printed profiles: 3/3; see exact filter completion below.

### Exact executed filters (35 completed passing)

```
START cont1253_graph_successor_exact_admission 2026-12-02T21:30:32Z
cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 0.01s 2026-12-02T21:30:32Z
START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-02T21:30:32Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 0.00s 2026-12-02T21:30:32Z
START cont1114_native_page_debt_is_unique_and_refundable 2026-12-02T21:30:32Z
cont1114_native_page_debt_is_unique_and_refundable exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 0.00s 2026-12-02T21:30:32Z
START cont1251_building_exact_single_flight_matrix 2026-12-02T21:30:32Z
cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 7.02s 2026-12-02T21:30:39Z
START cont1252_shared_preview_pressure_matrix 2026-12-02T21:30:39Z
cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 7.16s 2026-12-02T21:30:47Z
START cont1236_integrated_source_crash_matrix 2026-12-02T21:30:47Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 6.65s 2026-12-02T21:30:53Z
START cont1236_integrated_migration_crash_matrix 2026-12-02T21:30:53Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 10.50s 2026-12-02T21:31:04Z
START cont1237_group_rolling_writers_matrix 2026-12-02T21:31:04Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 7.36s 2026-12-02T21:31:11Z
START cont1237_group_off_turn_retry_matrix 2026-12-02T21:31:11Z
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 0.15s 2026-12-02T21:31:11Z
START cont1108_exact_ingress_rolling_certified_prefixes 2026-12-02T21:31:11Z
cont1108_exact_ingress_rolling_certified_prefixes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 17.68s 2026-12-02T21:31:29Z
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-02T21:31:29Z
cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 1.80s 2026-12-02T21:31:31Z
DONE

START cont1242_unordered_tree_rolling_n4096 2026-12-02T21:30:32Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 119.60s 2026-12-02T21:32:32Z
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T21:32:32Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 50.75s 2026-12-02T21:33:23Z
START cont1114_physical_only_budget_parks 2026-12-02T21:33:23Z
cont1114_physical_only_budget_parks exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 56.33s 2026-12-02T21:34:19Z
START cont1233_compound_project_one_survivor_query 2026-12-02T21:34:19Z
cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 38.04s 2026-12-02T21:34:57Z
START cont1232_nonidentical_query_forest_rolling 2026-12-02T21:34:57Z
cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 37.84s 2026-12-02T21:35:35Z
START cont1231_aggregate_query_forest_budget 2026-12-02T21:35:35Z
cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 1.84s 2026-12-02T21:35:37Z
START cont1234_payload_lease_history 2026-12-02T21:35:37Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 2.86s 2026-12-02T21:35:40Z
DONE

START cont1251_building_group_first 2026-12-02T21:30:32Z
cont1251_building_group_first exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 7.17s 2026-12-02T21:30:40Z
START cont1107_nonlinear_multi_query_concurrent_writers 2026-12-02T21:30:40Z
cont1107_nonlinear_multi_query_concurrent_writers exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 1.67s 2026-12-02T21:30:41Z
START cont1216_group_building_revocation_matrix 2026-12-02T21:30:41Z
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 0.84s 2026-12-02T21:30:42Z
START cont1115_guarded_recursive_query_lease 2026-12-02T21:30:42Z
cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 0.55s 2026-12-02T21:30:43Z
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-02T21:30:43Z
cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 8.88s 2026-12-02T21:30:52Z
START cont1117_live_reference_migration_crash 2026-12-02T21:30:52Z
cont1117_live_reference_migration_crash exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 2.56s 2026-12-02T21:30:54Z
START cont1251_building_exact_physical_revoke 2026-12-02T21:30:54Z
cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 423 filtered out; finished in 408.55s 2026-12-02T21:37:43Z
DONE

START cont1254_replay_page_boundaries_and_retirement 2026-12-02T21:33:45Z
cont1254_replay_page_boundaries_and_retirement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.02s 2026-12-02T21:33:45Z
START cont1254_stale_replay_after_refund_matrix 2026-12-02T21:33:45Z
cont1254_stale_replay_after_refund_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 7.47s 2026-12-02T21:33:53Z
START cont1115_bootstrap_revocation_at_actual_boundaries 2026-12-02T21:33:53Z
cont1115_bootstrap_revocation_at_actual_boundaries exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 56.00s 2026-12-02T21:34:49Z
START cont1106_private_graph_stable_placement_and_cold_fifo 2026-12-02T21:34:49Z
cont1106_private_graph_stable_placement_and_cold_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 1.05s 2026-12-02T21:34:50Z
DONE

START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-02T21:36:14Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.00s 2026-12-02T21:36:14Z
START cont1243_building_capture_layout_matches_replay 2026-12-02T21:36:14Z
cont1243_building_capture_layout_matches_replay exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.00s 2026-12-02T21:36:14Z
START cont1090_durable_admission_fifo_poison_and_no_barge 2026-12-02T21:36:14Z
cont1090_durable_admission_fifo_poison_and_no_barge exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.03s 2026-12-02T21:36:14Z
START cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo 2026-12-02T21:36:14Z
cont1091_admission_reservation_cancels_and_bucket_collisions_are_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.02s 2026-12-02T21:36:14Z
START cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane 2026-12-02T21:36:14Z
cont1098_lease_handoff_cancellation_preserves_ticket_and_one_lane exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.00s 2026-12-02T21:36:14Z
START cont1115_revoked_lease_cannot_capture_replacement 2026-12-02T21:36:14Z
cont1115_revoked_lease_cannot_capture_replacement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 425 filtered out; finished in 0.00s 2026-12-02T21:36:14Z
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
CONT1108_PREFIX,0,0,writer_elapsed_ns=7354259,PASS
CONT1108_PREFIX,0,1,writer_elapsed_ns=6212566,PASS
CONT1108_PREFIX,0,2,writer_elapsed_ns=4146448,PASS
CONT1108_ROLLING,0,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,1,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,1,0,writer_elapsed_ns=5980586,PASS
CONT1108_PREFIX,1,1,writer_elapsed_ns=4805854,PASS
CONT1108_PREFIX,1,2,writer_elapsed_ns=2981179,PASS
CONT1108_ROLLING,1,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1108_LEASE_LIFECYCLE,2,activation_stale,retirement_commit,cancelled_twice,PASS
CONT1108_PREFIX,2,0,writer_elapsed_ns=5096242,PASS
CONT1108_PREFIX,2,1,writer_elapsed_ns=6793764,PASS
CONT1108_PREFIX,2,2,writer_elapsed_ns=3522056,PASS
CONT1108_ROLLING,2,n=4096,three_exact_prefixes,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,0,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,1,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1111_TEXT_BOOTSTRAP,2,boot_bytes=6605,exact_bytes=25021,update_delete_bytes=19328,cold_compact,PASS
CONT1114_PHYSICAL_ONLY_PARK mode=0 chunk_bytes=9524874 exact=false staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=1 chunk_bytes=9524874 exact=true staged PASS
CONT1114_PHYSICAL_ONLY_PARK mode=2 chunk_bytes=9524874 exact=false staged PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=138377871 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=132620935 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=125255607 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=before_build source_committed_before_owner_resumed ns=195210570 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_reserved source_committed_before_owner_resumed ns=215572088 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=0 point=extent_partial source_committed_before_owner_resumed ns=169563937 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=before_build source_committed_before_owner_resumed ns=192998439 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_reserved source_committed_before_owner_resumed ns=154956681 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=1 point=extent_partial source_committed_before_owner_resumed ns=193030049 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=before_build source_committed_before_owner_resumed ns=266225429 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_reserved source_committed_before_owner_resumed ns=186277312 PASS
CONT1115_BOOTSTRAP_BOUNDARY mode=2 point=extent_partial source_committed_before_owner_resumed ns=180510735 PASS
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
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.660 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=17.058 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=116 elapsed_ms=247.249 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=4.814 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=19.796 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=119 elapsed_ms=216.203 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=8.740 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=25.217 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=114 elapsed_ms=238.005 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=4.896 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=5 elapsed_ms=22.996 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=112 elapsed_ms=217.034 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=4.699 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=24.626 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=109 elapsed_ms=230.675 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=5.280 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=29.775 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=113 elapsed_ms=222.469 credit=(224, 3936, 8370640, 1041472) PASS
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56224 normalization_peak=288 key_backing_reserved=1760 message_peak=54256
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=0 coordinates=29 bytes=4804 work=412
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=119792 normalization_peak=288 key_backing_reserved=2816 message_peak=116416
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=1 coordinates=54 bytes=9530 work=1001
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=49911.608 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56224 normalization_peak=288 key_backing_reserved=1760 message_peak=54256
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=0 coordinates=29 bytes=4804 work=412
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=119792 normalization_peak=288 key_backing_reserved=2816 message_peak=116416
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=1 attempt=1 coordinates=54 bytes=9530 work=1001
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=28462.784 PASS
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14107616 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11500064 residual_message_peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=34 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=56224 normalization_peak=288 key_backing_reserved=1760 message_peak=54256
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=0 coordinates=29 bytes=4804 work=412
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=102 rank_scratch_peak=0 rank_scratch_requested=0 covered_scratch_peak=119792 normalization_peak=288 key_backing_reserved=2816 message_peak=116416
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=2 attempt=1 coordinates=54 bytes=9530 work=1001
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=33595.181 PASS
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
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=11584 stale_peak=11776 fresh_peak=11584 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=11584 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
CONT1254_REPLAY_PAGES records=256 retired=128+128 total=2563248 prefix=1174896 private_binding=true pinned_refund=true released=true PASS
CONT1254_REFUND_STALE mode=0 pinned_bytes=80720 live_bytes=26240 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=0 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=1 pinned_bytes=80720 live_bytes=26240 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=1 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=2 pinned_bytes=80720 live_bytes=26240 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=2 exact_rows=true cold_compact=true released=true PASS
```

Started and unfinished: none. Nonzero exits excluding interrupted processes: none. Tests not listed were not run in this cycle. No gate promotion.
