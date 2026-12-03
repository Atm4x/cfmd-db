# CONT1239 — off-turn Watch/history and native group authority

Canonical input CONT1238 B; output B. First observed UTC 2026-12-02T02:14:52+00:00; evidence cutoff 2026-12-02T02:34:15.326668+00:00, elapsed 0:19:23.326668. Packaging excluded. All 5254 input SHA256 entries checked before editing. Rust 1.100.0 offline locked, check -j2 / scoped test build -j1, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Required #17 cut A

Use existing PinnedCausalLedgerH0007, capture coverage floor and two persistent causal roots, expose only read1239 borrowed view and pin_causal_history1239. Original exact Watch lineage certification, ordered page, causal ideal and revision-effect record traversal are delegated to that same borrowed view; no duplicate data or alternate semantics. Runtime validates current exact live Physical/B1 root under supported lock, then releases lock before lineage/receipt/projection and migration-page validation. Cursor remains unchanged on error. Each new read sees its own live floor and exact root; an already pinned read may finish on the earlier cut even after append/retirement, which is ordinary read linearization and does NOT authorize publication from that cut. Both full and rowless revision_history use supported lock and pin/read after release. This also fixes read-only revision_history revoking a Building lease. Existing integrated crash history oracle now checks full revision_history equality and unchanged lease credit; no weakening of the other assertions. New plan Watch matrix in all three storage profiles checks append, stale pin rejection, cursor nonmutation, floor/retirement, and cold reopen. Extended H0007 ledger oracle keeps old pinned effect identity after append/rotation/retirement and verifies new live floor, with original 65 effects and five hostile same-WAL changes.

## Required #17 cut B

Native group decoder builds two allocator-aware rosters (transaction key, ordinal) and (effect ID, ordinal), sorts once and rejects duplicates before publication. For a live member at i, a roster lookup is accepted only when the matching ordinal is strictly less than i. With unique keys, this is exactly membership in the previous dynamically inserted sorted prefix. Native preflight still checks exact LSN, record limits, source/target, existing prepared/committed identities, live known effects, initial frontier and last effect. The same canonical decoder/admitter is used by cold replay. No new record format or permanent index. Sorting cost O(m log m) is off the detached append turn; roster allocation bounded by existing MAX_GROUP=1024, two entries per member, no incremental O(m²) sorted insertion under turn. Prerequisite traversal/live authority lookups and roster disposal remain inside append. Direct synchronous group paths still prepare synchronously. Independent old whole-state oracle retained; added positive previous-member / negative future-member and duplicate group tests. Initial group epoch-origin search is now on a read pin, only for actual inverse requests and exact initial HEAD/no retry. Archive replay still acquires its original read turn; later group issuance and publication revalidate exact origin and live authority. The epoch discovery pin remains in lexical scope on reacquire: its last-owner destruction is still a possible residual cost under turn. Move drop before reacquisition in next cut. No archive-read, retry, IO, or general pause bound claimed.

## Verification and limits

#14 production unchanged; tree Rank maps, canonical key normalization, Global coefficient products and independent cold scratch still require a common source-aware byte ceiling. Do not equate logical/payload units with heap bytes. No full workspace or all schedule certification. The 1/4/16 writer matrix is scoped small groups and does not establish starvation freedom or a worst-case bound. No claim that every Watch history query has bounded total time; only work placement changed. Watch root validation, initial pin, native authority lookups, residual migration archive/packing, sync and publication remain. Final combined crash matrix must be rerun after remaining #14/#17 production changes. Read and keep the original inherited mandatory acceptance.

## Changed source files (against input manifest)

- `crates/kernel-durability/src/lib.rs`
- `crates/kernel-durability/src/native_causal_journal.rs`
- `crates/kernel-durability/src/store/causal_ledger.rs`
- `crates/kernel-durability/src/store/parallel_history_h0007.rs`
- `crates/kernel-durability/src/store/replay_cut_h0001.rs`
- `crates/kernel-durability/src/store.rs`
- `crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs`
- `crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`
- `crates/kernel-plan/src/runtime_impl/durable/runtime_admin.rs`
- `crates/kernel-plan/src/test_parts/cont1168_relation_group.rs`

## Actual build/check exits

- check1239A: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 53.15s
- check1239tests: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 33.52s
- build1239A: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 13s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:13.97; Maximum resident set size (kbytes): 3215828; Exit status: 0
- build1239AD: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 04s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:04.46; Maximum resident set size (kbytes): 1585320; Exit status: 0
- check1239B: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.23s
- build1239B: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 39s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:39.60; Maximum resident set size (kbytes): 3218664; Exit status: 0
- build1239BD: exit 0 — Finished `test` profile [unoptimized] target(s) in 38.38s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:38.46; Maximum resident set size (kbytes): 1584492; Exit status: 0

Initial A full type-check predates last read-only admission/fixture assertions. A scoped build includes those changes. B full type-check covers final B before temporary registration; restored harness verified by manifest below.

## Actual candidate A plan filter ledger

```text
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.17s
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 6.02s
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 5.14s
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 7.89s
cont1168_group_cumulative_credit_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.78s
cont1168_group_streaming_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.28s
cont1214_mixed_group_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.24s
cont1215_group_fifo_parking_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.15s
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.75s
cont1219_guarded_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.56s
cont1219_guarded_group_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.95s
cont1223_mixed_inverse_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.23s
cont1223_reference_prefix_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.46s
cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.55s
cont1227_stale_prefix_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 6.16s
cont1217_group_historical_inverse_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.15s
cont1217_group_historical_inverse_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.25s
```

```text
CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
```

```text
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.422 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=15.763 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=117 elapsed_ms=174.562 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=3.580 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=18.149 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=107 elapsed_ms=143.517 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=3.381 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=14.958 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=115 elapsed_ms=148.691 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=3.718 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=14.866 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=109 elapsed_ms=143.699 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=4.355 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=19.698 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=116 elapsed_ms=157.726 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=5.508 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=26.504 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=113 elapsed_ms=199.675 credit=(224, 3936, 8370640, 1041472) PASS
```

```text
CONT1239_WATCH_CUT mode=0 append stale_pin cursor_floor cold PASS
CONT1239_WATCH_CUT mode=1 append stale_pin cursor_floor cold PASS
CONT1239_WATCH_CUT mode=2 append stale_pin cursor_floor cold PASS
```

Watch filter: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.17s

Durability h7 exit 0

```text
H0007_LEDGER profile=0 65 effects, 5 same-WAL hostile edits, append/rotation/release/reopen PASS
H0007_LEDGER profile=1 65 effects, 5 same-WAL hostile edits, append/rotation/release/reopen PASS
H0007_LEDGER profile=2 65 effects, 5 same-WAL hostile edits, append/rotation/release/reopen PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 722 filtered out; finished in 0.16s
```

126 scoped marked FIFO samples, ns. Nearest-rank p99. Not all holders; no hard pause bound.

| Metric | Min | Median | P99 | Max |
|---|---:|---:|---:|---:|
| wait | 952 | 1377.0 | 12133233 | 27306678 |
| parked | 0 | 0.0 | 0 | 0 |
| hold | 384284 | 670294.5 | 3931202 | 4603954 |

## Actual candidate B plan filter ledger

```text
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.14s
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 7.09s
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 5.83s
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 8.23s
cont1168_group_cumulative_credit_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.78s
cont1168_group_streaming_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.26s
cont1214_mixed_group_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.28s
cont1215_group_fifo_parking_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.16s
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.76s
cont1219_guarded_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.59s
cont1219_guarded_group_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 2.02s
cont1223_mixed_inverse_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.17s
cont1223_reference_prefix_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.49s
cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.60s
cont1227_stale_prefix_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 6.23s
cont1217_group_historical_inverse_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.17s
cont1217_group_historical_inverse_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.29s
```

```text
CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
```

```text
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=40.704 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=15.591 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=107 elapsed_ms=151.694 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=4.093 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=13.983 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=115 elapsed_ms=152.661 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=3.808 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=17.056 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=114 elapsed_ms=176.703 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=3.527 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=16.402 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=115 elapsed_ms=141.839 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=3.722 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=18.679 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=112 elapsed_ms=218.468 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=7.093 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=23.725 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=115 elapsed_ms=224.807 credit=(224, 3936, 8370640, 1041472) PASS
```

```text
CONT1239_WATCH_CUT mode=0 append stale_pin cursor_floor cold PASS
CONT1239_WATCH_CUT mode=1 append stale_pin cursor_floor cold PASS
CONT1239_WATCH_CUT mode=2 append stale_pin cursor_floor cold PASS
```

Watch filter: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.20s

Durability h7 exit 0

```text
H0007_LEDGER profile=0 65 effects, 5 same-WAL hostile edits, append/rotation/release/reopen PASS
H0007_LEDGER profile=1 65 effects, 5 same-WAL hostile edits, append/rotation/release/reopen PASS
H0007_LEDGER profile=2 65 effects, 5 same-WAL hostile edits, append/rotation/release/reopen PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 723 filtered out; finished in 0.15s
```

Durability journal exit 0

```text
test native_causal_journal::tests::cont1036_group_encoding_matches_independent_canonical_frames ... ok
test native_causal_journal::tests::cont1070_compact_commit_rejects_forged_binding_and_caller ... ok
test native_causal_journal::tests::cont1070_group_rejects_noncanonical_caller_projection ... ok
test native_causal_journal::tests::cont1080_group_overlay_abba ... ignored, isolated bounded overlay R&D; run with --ignored --nocapture --test-threads=1
test native_causal_journal::tests::cont1080_group_overlay_matches_clone_oracle_under_corruption ... ok
test native_causal_journal::tests::cont1092_extent_crash_worker ... ok
test native_causal_journal::tests::cont1092_extent_presealed_nonce_partial_orphan_reference_and_carry ... ok
test native_causal_journal::tests::cont1092_extent_process_crash_each_durable_boundary ... CONT1092_EXTENT_CRASH,0,reservation-metadata,PASS
test native_causal_journal::tests::cont1092_extent_torn_geometry_is_only_recoverable_as_unissued_tail ... ok
test native_causal_journal::tests::cont1093_online_pack_survives_head_advance_and_reuses_two_ancestors ... CONT1093_PACK,profile=0,first=666208,second=198370,final=67122,new=65536,reused=598206
test native_causal_journal::tests::cont1153_reprepare_seeded_carry_and_exact_record_fences ... CONT1153_CARRY profile=0 seeded=false PASS
test native_causal_journal::tests::cont1155_checkpoint_scratch_budget_cold_and_tail ... CONT1155 scratch budget profile=1 count_bound=false reservations=1 bytes=268443403 PASS
test native_causal_journal::tests::cont1238_staged_group_large_wire_roundtrip ... CONT1238_LARGE_WAL profile=0 bytes=1327645 seal_ns=304123482 append_ns=3967230 PASS
test native_causal_journal::tests::cont1238_staged_group_requires_exact_physical_cut_and_owner ... CONT1238_GROUP_WAL profile=0 bytes=593 stale=true foreign=true cold=true PASS
test native_causal_journal::tests::cont1238_staged_group_volatile_owner_and_live_conflicts ... CONT1238_VOLATILE_CUT foreign=true live_prepare_conflict=true PASS
test native_causal_journal::tests::cont1239_group_roster_prefix_oracle ... ok
test native_causal_journal::tests::cont957_native_append_abort_and_pending_are_exact ... ok
test native_causal_journal::tests::cont957_native_append_binds_checkpoint_frontier_and_exact_token ... ok
test native_causal_journal::tests::cont957_native_append_prepare_commit_reopen_with_causal_chain ... ok
test native_causal_journal::tests::cont957_native_append_recovery_scan_preserves_exact_transaction_authority ... ok
test native_causal_journal::tests::cont957_native_append_replication_authority_and_corruption_fail_closed ... ok
test native_causal_journal::tests::cont957_native_append_root_bound_to_external_issuer_rejects_rollback ... ok
test native_causal_journal::tests::cont958_atomic_native_group_carries_exact_causal_chain_and_lsn ... ok
test native_causal_journal::tests::cont958_issuer_bound_recovery_cannot_erase_acknowledged_native_effect ... ok
test native_causal_journal::tests::cont958_issuer_bound_recovery_rejects_complete_corruption_and_foreign_root ... ok
test native_causal_journal::tests::cont958_issuer_bound_torn_tail_recovery_preserves_complete_native_group ... ok
test native_causal_journal::tests::cont958_native_group_failed_preflight_cannot_append_prefix ... ok
test native_causal_journal::tests::cont958_native_group_framing_blocks_partial_group_visibility ... ok
test native_causal_journal::tests::cont958_native_group_preserves_preexisting_pending_prepare ... ok
test native_causal_journal::tests::cont964_volatile_and_disk_share_canonical_causal_state_and_root ... ok
test native_causal_journal::tests::cont964_volatile_atomic_group_respects_head_and_retained_frontier ... ok
test native_causal_journal::tests::parallel_history_h0012_orphan_reservation_reuses_only_exact_tail ... ok
test result: ok. 31 passed; 0 failed; 1 ignored; 0 measured; 692 filtered out; finished in 9.95s
```

126 scoped marked FIFO samples, ns. Nearest-rank p99. Not all holders; no hard pause bound.

| Metric | Min | Median | P99 | Max |
|---|---:|---:|---:|---:|
| wait | 631 | 1562.0 | 20768010 | 25759943 |
| parked | 0 | 0.0 | 0 | 0 |
| hold | 359398 | 678360.0 | 5465499 | 20489385 |

## Additional actual B inverse/epoch filter ledger

```text
cont1224_epoch_group_storage_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.40s
cont1224_epoch_group_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.18s
cont1224_epoch_group_suffix_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.38s
cont1224_epoch_group_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 1.98s
cont670_ exit=0 test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 662 filtered out; finished in 0.09s
cont671_ exit=0 test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 662 filtered out; finished in 0.12s
cont672_ exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 664 filtered out; finished in 0.08s
cont678_ exit=0 test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 658 filtered out; finished in 0.29s
ingress_i0005_ exit=0 test result: ok. 3 passed; 0 failed; 2 ignored; 0 measured; 660 filtered out; finished in 5.40s
```

```text
CONT1224_EPOCH_GROUP_CRASH mode=0 point=before_write committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=0 point=torn_body committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=0 point=torn_root committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=0 point=after_sync committed=true checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=0 point=uncertain committed=true checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=1 point=before_write committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=1 point=torn_body committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=1 point=torn_root committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=1 point=after_sync committed=true checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=1 point=uncertain committed=true checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=2 point=before_write committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=2 point=torn_body committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=2 point=torn_root committed=false checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=2 point=after_sync committed=true checkpoint=true PASS
CONT1224_EPOCH_GROUP_CRASH mode=2 point=uncertain committed=true checkpoint=true PASS
```

```text
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
```

```text
test tests::cont1224_epoch_group_storage_acceptance ... CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
```

```text
test tests::cont1224_epoch_group_suffix_acceptance ... CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
```

## Additional N4096 typed crossing (allocation instrumentation)

Exit 0. Global HeapProbe is disabled in this executable (kernel-plan allocation-probe feature not enabled); zero global counters are NOT zero Global allocations. Domain counters are active. Domain requested bytes are diagnostic, not a byte ceiling. Enable allocation-probe on next actual #14 test build.

```text
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=204149122 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=204149122 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=3014936 live_after=3841104 peak_absolute=3841656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=204149122 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1314816 live_after=1319696 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=204149122 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2563200 live_after=2570304 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=17616 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=217408743 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=217408743 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=3843152 live_after=4669320 peak_absolute=4669872 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=217408743 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1323408 live_after=1328288 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=217408743 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2572864 live_after=2579968 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=37435 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=221836101 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=221836101 alloc=68402 grow=1794 shrink=0 free=66437 requested=11961768 adopted=0 live_before=4671368 live_after=5497016 peak_absolute=5497216 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=221836101 alloc=92 grow=0 shrink=0 free=62 requested=11936 adopted=0 live_before=1332000 live_after=1335552 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=221836101 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2582528 live_after=2589632 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=17686 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=202447583 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=202447583 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=5499064 live_after=6325232 peak_absolute=6325784 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=202447583 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1339264 live_after=1344144 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=202447583 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2592192 live_after=2599296 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=18197 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=161769328 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=161769328 alloc=72863 grow=1786 shrink=0 free=70887 requested=12259440 adopted=0 live_before=6327280 live_after=7153640 peak_absolute=7154480 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=161769328 alloc=45 grow=0 shrink=0 free=31 requested=2992 adopted=0 live_before=1347312 live_after=1347936 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=161769328 alloc=45053 grow=12287 shrink=0 free=45023 requested=5963360 adopted=0 live_before=2601664 live_after=2604976 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=11006 peak=0
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=98444 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=326950 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=326950 alloc=15 grow=0 shrink=0 free=2 requested=2128 adopted=0 live_before=7165144 live_after=7167240 peak_absolute=7167240 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=326950 alloc=38 grow=0 shrink=0 free=30 requested=6144 adopted=0 live_before=1357408 live_after=1358656 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=326950 alloc=7 grow=2 shrink=0 free=3 requested=1200 adopted=0 live_before=2605776 live_after=2606336 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=8943 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=166434 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=166434 alloc=15 grow=0 shrink=0 free=2 requested=2128 adopted=0 live_before=7167576 live_after=7169672 peak_absolute=7169672 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=166434 alloc=38 grow=0 shrink=0 free=30 requested=6144 adopted=0 live_before=1358656 live_after=1359904 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=166434 alloc=7 grow=2 shrink=0 free=3 requested=1200 adopted=0 live_before=2606336 live_after=2606896 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=6380 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=444492 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=444492 alloc=39 grow=4 shrink=0 free=14 requested=5648 adopted=0 live_before=7170008 live_after=7173688 peak_absolute=7173688 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=444492 alloc=171 grow=0 shrink=0 free=143 requested=22816 adopted=0 live_before=1359904 live_after=1363376 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=444492 alloc=9 grow=2 shrink=0 free=1 requested=1552 adopted=0 live_before=2606896 live_after=2608016 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=6589 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=148378 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=148378 alloc=15 grow=0 shrink=0 free=2 requested=2128 adopted=0 live_before=7174024 live_after=7176120 peak_absolute=7176120 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=148378 alloc=38 grow=0 shrink=0 free=30 requested=6144 adopted=0 live_before=1363376 live_after=1364624 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=148378 alloc=7 grow=2 shrink=0 free=3 requested=1200 adopted=0 live_before=2607664 live_after=2608224 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=1932 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=98714 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=98714 alloc=12 grow=0 shrink=0 free=0 requested=1840 adopted=0 live_before=7176184 live_after=7178024 peak_absolute=7178024 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=98714 alloc=12 grow=0 shrink=0 free=11 requested=1216 adopted=0 live_before=1364624 live_after=1364672 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=98714 alloc=3 grow=1 shrink=0 free=3 requested=416 adopted=0 live_before=2607872 live_after=2607872 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=2494 peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=371 payload=8 rank_scratch_peak=0 rank_scratch_requested=0
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=0 coordinates=29 bytes=2438 work=404
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=617616 peak=0
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=420047 peak=0
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=418104 peak=0
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=45546 peak=0
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=299169 peak=0
CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=604147 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=604147 alloc=62 grow=4 shrink=0 free=25 requested=9872 adopted=0 live_before=7196624 live_after=7202904 peak_absolute=7202904 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=604147 alloc=204 grow=0 shrink=0 free=166 requested=26048 adopted=0 live_before=1373568 live_after=1378080 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=604147 alloc=19 grow=6 shrink=0 free=9 requested=3248 adopted=0 live_before=2613232 live_after=2614560 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=10536 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=579431 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=579431 alloc=62 grow=4 shrink=0 free=25 requested=9872 adopted=0 live_before=7203240 live_after=7209520 peak_absolute=7209520 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=579431 alloc=204 grow=0 shrink=0 free=166 requested=26048 adopted=0 live_before=1378080 live_after=1382592 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=579431 alloc=19 grow=6 shrink=0 free=9 requested=3248 adopted=0 live_before=2614384 live_after=2615712 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=9073 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=501516 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=501516 alloc=55 grow=4 shrink=0 free=22 requested=9200 adopted=0 live_before=7209856 live_after=7215512 peak_absolute=7215512 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=501516 alloc=171 grow=0 shrink=0 free=143 requested=22816 adopted=0 live_before=1382592 live_after=1386064 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=501516 alloc=19 grow=6 shrink=0 free=11 requested=3248 adopted=0 live_before=2615536 live_after=2616656 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=9073 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=459604 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=459604 alloc=62 grow=4 shrink=0 free=25 requested=9872 adopted=0 live_before=7215848 live_after=7222128 peak_absolute=7222128 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=459604 alloc=204 grow=0 shrink=0 free=166 requested=26048 adopted=0 live_before=1386064 live_after=1390576 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=459604 alloc=19 grow=6 shrink=0 free=9 requested=3248 adopted=0 live_before=2616480 live_after=2617808 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=8593 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=324496 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=324496 alloc=57 grow=3 shrink=0 free=23 requested=8080 adopted=0 live_before=7222464 live_after=7227376 peak_absolute=7227408 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=324496 alloc=80 grow=0 shrink=0 free=68 requested=5440 adopted=0 live_before=1390576 live_after=1391120 peak_absolute=1758304 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=324496 alloc=13 grow=3 shrink=0 free=5 requested=1664 adopted=0 live_before=2617632 live_after=2618464 peak_absolute=3415168 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=3025 peak=0
CONT1232_FOREST_PREVIEW shared_nodes=12 work=929 payload=24 rank_scratch_peak=0 rank_scratch_requested=0
CONT1228_CONDITIONED_TREE_EDIT typed=true local=false mode=0 attempt=1 coordinates=54 bytes=4616 work=991
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=907202 peak=0
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=969463 peak=0
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=919419 peak=0
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=668321 peak=0
CONT1037_PHASE phase=migration1105_ordered_query alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=347790 peak=0
CONT1231_QUERY_FOREST roots=5 unique_initial=0 initial_work=0 residual_work=0 shared_nodes=0 initial_payload=0 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=112449257 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=115842769 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=111658948 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=110833597 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=75626281 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=104171579 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=111202137 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=112507383 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=106005330 peak=0
CONT1037_PHASE phase=query1216_cold_projected_tree alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=74852885 peak=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=16073.434 PASS
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=204072746 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=204072746 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=3014936 live_after=3841104 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=204072746 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1314816 live_after=1319696 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=204072746 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2563200 live_after=2570304 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=16855 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=237774071 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=237774071 alloc=68407 grow=1794 shrink=0 free=66437 requested=11962376 adopted=0 live_before=3843152 live_after=4669320 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=237774071 alloc=122 grow=0 shrink=0 free=77 requested=14672 adopted=0 live_before=1323408 live_after=1328288 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=237774071 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2572864 live_after=2579968 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=78866 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=217223978 peak=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=persistent elapsed_ns=217223978 alloc=68402 grow=1794 shrink=0 free=66437 requested=11961768 adopted=0 live_before=4671368 live_after=5497016 peak_absolute=7230112 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=native elapsed_ns=217223978 alloc=92 grow=0 shrink=0 free=62 requested=11936 adopted=0 live_before=1332000 live_after=1335552 peak_absolute=2669656 failures=0
CONT1055_ALLOC_DOMAIN phase=query1216_projected_tree_join domain=value elapsed_ns=217223978 alloc=61439 grow=24574 shrink=0 free=61385 requested=10420080 adopted=0 live_before=2582528 live_after=2589632 peak_absolute=10294464 failures=0
CONT1037_PHASE phase=query1106_placement alloc=0 grow=0 shrink=0 free=0 bytes=0 live_before=0 live_after=0 failures=0 elapsed_ns=17947 peak=0
CONT1037_PHASE phase=query1216_projected_tree_join alloc=0 gr
```

## Mandatory remainder

## Current ZDM closure map — original gates

Urgent user directive: close original working mandatory scenarios, not speculative generalized subsystems. Carry this granular remaining map forward. 15/17 ZDM, 6/7 PASS653, I strict 2/10, H scoped 5/10. Original 13 baseline diagnostics remain as inherited.

### #14 Arbitrary Query rewrite — OPEN, immediate priority
- [x] Scoped factorized global/keyed Count/Sum, Distinct/Set projection, Filter/Bag projection over projected separator tree; exact signed incremental change and independent cold replay (CONT1213–1218).
- [x] Scoped compound Anti/Bag Difference, Union/Project exact FIFO natural debt, shared private debt owners (CONT1219–1221). N4096 physical and independent oracle scope only.
- [x] Typed inter-role equality crossing in existing conditioned tree, nested Seq<Option<Text>> finite oracle and N4096 three-profile rolling/cold evidence (CONT1228). This does not claim arbitrary typed composition or all Rank.
- [x] Exact saturated FIFO Rank in native full/persistent/bilateral owner; exact mass comparison and prefix selection, verified scoped tests (CONT1229).
- [x] Local typed EqConst/OrderConst admission in existing conditioned tree, independent finite/signed oracle and physical nested typed filter regression as recorded (CONT1229).
- [x] Native one-survivor signed toggle: fixture arity corrected, exact adjacent products, signed 1→0→1 with pinned coordinate, staged rolling and cold/compaction across three profiles (CONT1230).
- [x] Scoped direct Query rewrite of two large factorized Bag operands: projected separator mass, exact FIFO survivor rank, independently recomputed cold result; 1→0→1 on adjacent masses above 2^64, three profiles (CONT1230). Compound left/Anti boundaries and general shared forest remain.
- [x] Scoped full-row Bag compound-left Rank, including Union/Difference nesting, exact FIFO survivor selection and signed/cold parity; same coefficient graph, 1920 finite/signed oracle comparisons, huge compound 1→0→1 with two target relations, three profiles (CONT1231).
- [x] Scoped sharing: mass-only consumer of an earlier structurally equal Rank owner, identical target Query AST roots share compilation and persistent graph states; both physical identities and placement separately validated. Actual 2 roots / 1 initial graph owner, 51,414 charged work in each profile (CONT1231).
- [x] Scoped aggregate bootstrap and uncached residual work ledgers across ordered Query roots; original 1,048,576 / 65,536 caps unchanged. Staged preview already shares its work ledger. Directory many-root fail-closed public rejection passed; internal error code not isolated (CONT1231).
- [x] Scoped compound AntiJoin in factored left/right Bag Difference, exact matching full-row canonical class anti-key, FIFO rank/identity and independent cold replay. 1920 finite/signed oracle comparisons; three-profile 1→0→1 rolling over adjacent masses above 2^64 (CONT1232).
- [x] Scoped nonidentical target root shared subexpressions: same local NodeId/lowered op, exact predecessor Arc and child transition identity within one source edit/context; physical outputs and placements remain separate. Bootstrap and hot graph memo, exact finite signed/placement oracle and three-profile rolling fixture (CONT1232 B).
- [x] Scoped compound Bag Project, including hidden-key projection over Union/Difference/Anti and nested zero-column projection, exact FIFO merge of disjoint ordered class streams with exact-natural rank probes. 1920 finite/signed comparisons, large rank oracle through 2^72, actual 8341-row adjacent-mass two-target 1→0→1 migration and all three cold/compaction profiles (CONT1233 A).
- [ ] Remaining required typed/structural/shared forest outside tested grammar: only reproduce an actual original acceptance failure before expanding. Shifted NodeId shared derivation spaces are not certified; do not make optional commoning or arbitrary AST variants a new gate. Existing live-ref/recursive type and general huge-intermediate requirements remain scoped.
- [x] Scoped aggregate logical Building bound for forest memo dependencies, candidate comparisons, exports and output placement; shared Arc transition/debt buffers instead of duplicate vector backing; separately measured input/output payload units (CONT1234 B). Full prior logical oracle retained and augmented with 1960 shared forest transitions. Payload is a measured structural metric, NOT heap bytes and NOT consumed from cardinality credit.
- [x] Scoped exact hidden-preimage merge workspace: checked layout from class count and coefficient bit length, reused range/binary-search buffers, borrowed hot mass/preimage descriptors; includes Global limb reservation and Native descriptors, nested live/peak/requested ledger. Tested five streams at 2^1024 and original adjacent huge masses physical regression (CONT1235). Reservation excludes recursive callback scratch, return objects, existing input rank, allocator overhead and resident owners; not an overall heap cap.
- [x] Scoped hot Rank mass probe uses only temporary exact coefficient messages with fixed output coordinates and original crossing checks; no full role clone or first-witness/Raw/Order construction. Retires consumed child frontiers. CONT1235 B; exact arithmetic and cold path remain independently checked.
- [ ] Aggregate scratch incl Global, variable-size payloads, exact-natural arithmetic and actual affected-work admission. Remaining: rank probe temporary maps/limb products/canonical keys, cold replay scratch, forest-wide live/peak accounting including Global and canonical key comparison work, source-aware ceiling before allocation, explicit Building/Staged bound for unchanged resident inputs and fanout. CONT1234 A combined cardinality/payload cap is rejected by original 31×300 KiB physical bootstrap; do not reapply. Use existing byte/physical ceiling contracts and source-sized pinned initial owner, distinct metrics, no global allocator abort-based budget, no cap raise. Scoped rank layout and allocator-probe measurements do NOT prove whole-query scratch bound or writer pause. Stop optional rank refinements: solve remaining aggregate contract in existing owners; pursue integrated #16 crash tests when independent. No new grammar unless original required acceptance fails.

### #15 Mixed/object/inverse/group under rolling positive-credit lease — CLOSED original functional diagnostic
- [x] Native atomic group publisher; mixed/model, object annotations, cascade; private predecessor, shared WAL, all three profiles and Building/Staged tested.
- [x] Exact whole-group retry, no prefix/suffix masquerade, cumulative credit and FIFO park/revoke/refund/rollback.
- [x] Same-epoch relation/mixed historical inverse, scoped adjacent identity/field permutation epoch inverse; 18/18 strict epoch checkpoint scenarios.
- [x] Guarded scalar/private literal and typed reference/owned prefixes; intermediate double ownership rejected.
- [x] Retained stale relational formation (group initial and explicit earlier committed snapshot), contiguous committed/private suffix, participant ABA and exact query class preservation; 36/36 prior matrix rechecked.
- [x] Whole-member object/annotation prefix at certified atomic lifecycle boundary.
- [x] Strict migrated checkpoint, compaction, cold reopen, retry for guarded mixed lifecycle and scalar+relational group. CONT1228 archive replay and exact group header proof.
- [x] Original selected #15 acceptance matrix all 39 filters green on B. No further speculative inverse/prefix classes required by original map. No universal I/H promotion; revisit only if a required integrated regression actually fails.

### #16 Complete crash recertification — CLOSED original functional diagnostic (CONT1236 C)
- [x] Scoped isolated relation/mixed/cascade/object/inverse/epoch/reduction crash matrices and earlier 18/18 rolling-refund.
- [x] Integrated Q/I/H guarded mixed source group + real Query Filter/Union and Join/Count materialization, 30/30 source COMMIT faults including uncertainty, 42/42 extent/refund/PREPARE/COMMIT faults with a second source wave, exact live/cold causal history, retry, rollback and physical images/compaction; all three profiles, Building/Staged, C 72/72. Actual Watch lease revocation and recovered migration PREPARE conflict fixed on C. Changed-complement retry rejected in all six after_prepare cases. Five prior filters green on C. Small fixture; partial extent/stage failure/parking earlier isolated evidence not recertified on C.
- [x] CONT1237 off-turn group candidate recertified the 72 integrated cases as recorded.
- [x] CONT1238 B recertified all 72 integrated cases on final production candidate.
- [x] CONT1239 B recertified all 72 integrated cases, now including public revision_history equality under rolling lease and unchanged credit.
- [ ] Rerun same full integrated matrix after remaining #14/#17 production changes (final regression, not a new diagnostic or reason to expand grammar).

### #17 Proven bounded writer pause — OPEN
- [x] Scoped positive credit, FIFO ticket preservation, debt/refund/placement accounting, previous 1/4/16-writer measurements; not a universal bound.
- [x] Scoped off-turn native group private B1/model/causal/guard/Query preview and cumulative credit/debt preparation. Sealed pin authority and exact retry on reacquire, rejected preview cannot publish. CONT1237 B: six racing retries and 18 small grouped writer cohorts passed.
- [x] Scoped historical suffix and inverse formation from pinned persistent causal roots outside FIFO (CONT1237 B only). Coverage/checkpoint floor exact on reacquire; initial epoch-origin and archive read cost remain.
- [x] Scoped off-turn native revision-group WAL preparation: existing WAL owner issues single-use physical-cut sealer, exact group encoding and strict descriptor/effect roundtrip, encrypted seal and hash-chain root before FIFO reacquisition. Live prepared-key/target/causal-frontier checks, same append, sync, publication remain. Directory/SingleFile/Encrypted reject changed physical cut with same semantic HEAD and foreign owner; encrypted competing nonces differ, volatile owner and live PREPARE conflict rejected. CONT1238 B 3 direct tests (including 1.33 MB record), 30 native causal journal tests passed, 1 ignored, 17 actual plan filters passed. Generic direct group entry uses same sealed publisher but may still run synchronously. No new WAL format, no extra publisher.
- [x] Scoped observed holder timings CONT1238 B: 126 marked writer turns in 18 small group cohorts; median 0.573 ms, p99 3.547 ms, max 4.412 ms. Wait max 19.288 ms; 16 writers 101–118 stale preparations. These are measurements, not hard ceilings, exclude unmarked initial capture and other critical sections. Direct 1.33 MB WAL seal 296–465 ms outside turn, append 0.85–3.97 ms, not whole runtime writer turn.
- [x] CONT1239 scoped detached Watch and revision/causal history: original two immutable COW roots + coverage floor captured while validating the exact current Physical/B1 root. Original lineage, ideal, page, migration proof and DTO projection run after release. Each new page validates current root and floor; error does not advance cursor. Full revision_history uses the supported read entrance, does not revoke lease or spend credit. Three-profile Watch append/stale-pin/retirement/cold oracle, H0007 65-effect/5 same-WAL authority edits pin oracle, integrated crash 72/72. No second index.
- [x] CONT1239 B moves initial historical group epoch-origin search off FIFO onto that same read pin; archive replay and final authority recheck unchanged. Epoch-discovery pin may still release its last reference under the reacquired turn; move that drop before reacquisition when addressing publication/deallocation. Same native group decoder builds two ordinal rosters off-turn, sorts once, rejects duplicate transaction/effect IDs, then live admission binary-searches only earlier members; no sorted insertion or roster construction inside detached append. Independent old state-clone corruption and explicit future-reference/duplicate tests, native journal suite, three-profile cross-epoch acceptance.
- [ ] Remaining initial/final turn work: lease pin/clone, epoch archive read/transport, exact retry and per-member live authority checks (prerequisite traversal and live target/identity lookups), residual migration encoder/pack/encrypt, native append/sync and full authority publication/deallocation. Bound aggregate work/scratch before allocation and measure actual critical sections; do not claim constant cost from off-turn group encoding. Synchronous generic path unchanged in lock placement. No duplicate owner.
- [x] Scoped small two-member relation-group Scan rewrites: 1/4/16 writers x Building/Staged x 3 profiles, all 18 passed with stale reformation and exact credit, pinned/cold verification. This is not a universal bound or starvation proof.
- [ ] Actual hostile rolling 1/4/16 writers with all required Q/I/H mechanisms, bounded holder time and progress, no ticket loss, no starvation; measure and prove actual hot critical-section bound including encrypted profile. No promotion from off-lock exact replay alone.

### Closure order
#14 aggregate scratch/affected-work admission and only remaining actual original typed/compound acceptance failures, then #17 bounded writer pause/progress, rerun #16 integrated matrix on final candidate. Do not continue #15 unless a real required scenario fails. I/H broader backlog preserved but not a parallel priority except when blocking these gates.


