# CONT1238 — off-turn native group WAL seal and decode

Canonical input CONT1237 B; output B. First observed UTC 2026-12-02T01:44:03+00:00; evidence cutoff 2026-12-02T02:03:14.788849+00:00, elapsed 0:19:11.788849. Packaging excluded. All 5252 input SHA256 entries checked before editing. Rust 1.100.0 offline locked, check -j2 / scoped test build -j1, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Required #17 cut

A moves group_record1036 encoding and AEAD/hash-chain advance from the final FIFO turn to the existing off-turn native group preparation. Single-use NativeGroupSealer1238 captures NativeMigrationCut1091 from the original owner (generation, base, semantic head, LSN, physical root/length), weak owner token and reserved nonce where encrypted. Reject stale or foreign physical cuts before writing, even if semantic HEAD is unchanged. No nonce reuse for rejected candidates. Existing store-owner, persistent causal roots, coverage, checkpoint floor, semantic validation epoch and runtime lease stamps still checked. Native disk and volatile paths use same staged append/publication semantics. A still performed full record decoding under final turn.

B extracts common pure PREPARE decoding and COMMIT projection for hot/cold native group admission; the off-turn sealer decodes its exact record and checks full canonical descriptor and effect equality against the certified input. B stages typed members, stored bytes, next physical root and receipts, not an extra retained encrypted plaintext wire buffer. Live prepared-key, target/head, effect/causal-frontier and record/LSN limits remain checked in admit_decoded_group1238 using original semantics before append; cold replay uses the same decoder and live validator. Direct generic group path still calls the same sealer/publisher synchronously where no detached preparation exists. No new WAL format, additional persistent index or second publisher. No cap changes. Watch off-turn extraction was considered but not applied; #14 production unchanged.

## Verification scope and limitations

A and B independent builds and regressions below. B direct tests: three storage profiles reject foreign and changed physical prefix candidates and verify reopened causal state; distinct reserved encrypted nonces; volatile foreign-owner and live PREPARE conflict rejection; two 4096-row descriptors roundtrip in one 1.33 MB native group in each storage profile. Large record seal and append are directly measured WAL operations, NOT full runtime FIFO holder times. Diagnostic CFMD_FIFO_WAIT1114 logs marked active-turn hold_ns minus parked time; it does not instrument every initial pin or arbitrary holder. 126 samples in scoped small two-member Scan rewrite cohorts; 18/18 cohort scenarios, 6/6 competing retry and 72/72 integrated #16 crash scenarios. 16 writers had 101–118 stale formations per cohort; bounded test retry count is not starvation proof. Live authority admission still creates sorted temporary arrays and traverses prerequisites under final turn; append/sync, full publication/deallocation, residual migration pack/encoder, Watch/epoch history, initial pin/lease and aggregate resource ceilings remain. #14 aggregate canonical keys/maps/limb/cold/Global and source-aware byte/affected-work admission unchanged. No whole-workspace suite.

## Changed source files (input hash comparison after restoring full harness)

- `crates/kernel-durability/src/native_causal_journal.rs`
- `crates/kernel-durability/src/store/transition.rs`
- `crates/kernel-durability/src/wal/runtime.rs`
- `crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs`
- `crates/kernel-plan/src/runtime_impl/durable/admission1090.rs`

## Exact build/check ledger

- check1238A: exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 50.27s
- build1238A: exit 0; Finished `test` profile [unoptimized] target(s) in 2m 14s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:14.12; Maximum resident set size (kbytes): 3188604; Exit status: 0
- build1238AD: exit 0; Finished `test` profile [unoptimized] target(s) in 1m 05s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:05.08; Maximum resident set size (kbytes): 1583048; Exit status: 0
- check1238B: exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 52.02s
- build1238B: exit 0; Finished `test` profile [unoptimized] target(s) in 1m 36s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:36.25; Maximum resident set size (kbytes): 3203228; Exit status: 0
- build1238BD: exit 0; Finished `test` profile [unoptimized] target(s) in 31.31s; Elapsed (wall clock) time (h:mm:ss or m:ss): 0:31.32; Maximum resident set size (kbytes): 1580080; Exit status: 0
- check1238final: exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 44.76s

## Candidate A exact integration ledger

```text
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.16s
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 5.65s
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 5.86s
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 7.97s
cont1168_group_cumulative_credit_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.84s
cont1168_group_streaming_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.24s
cont1214_mixed_group_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.23s
cont1215_group_fifo_parking_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.14s
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.71s
cont1219_guarded_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.60s
cont1219_guarded_group_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 1.97s
cont1223_mixed_inverse_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 1.11s
cont1223_reference_prefix_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 1.48s
cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 1.45s
cont1227_stale_prefix_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 6.04s
cont1217_group_historical_inverse_storage_matrix exit=0 test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 666 filtered out; finished in 0.00s
cont1217_group_historical_inverse_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.30s
```

## Candidate B exact integration ledger

```text
cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.15s
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 5.48s
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 5.37s
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 7.80s
cont1168_group_cumulative_credit_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.75s
cont1168_group_streaming_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.24s
cont1214_mixed_group_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.22s
cont1215_group_fifo_parking_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.15s
cont1216_group_building_revocation_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.81s
cont1219_guarded_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.51s
cont1219_guarded_group_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 1.88s
cont1223_mixed_inverse_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 1.09s
cont1223_reference_prefix_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 1.51s
cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 1.48s
cont1227_stale_prefix_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 6.39s
cont1217_group_historical_inverse_storage_matrix exit=0 test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 666 filtered out; finished in 0.00s
cont1217_group_historical_inverse_lease_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.29s
cont1217_group_historical_inverse_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 665 filtered out; finished in 0.36s
```

One obsolete filter name (`cont1217_group_historical_inverse_storage_matrix`) ran zero tests in each candidate and is excluded. B ran the correct `cont1217_group_historical_inverse_matrix` separately. A 16 actual plan filters, B 17.

## Candidate A direct WAL test

```text

running 1 test
CONT1238_GROUP_WAL profile=0 bytes=593 stale=true foreign=true cold=true PASS
CONT1238_GROUP_WAL profile=1 bytes=593 stale=true foreign=true cold=true PASS
CONT1238_GROUP_WAL profile=2 bytes=627 stale=true foreign=true cold=true PASS
test native_causal_journal::tests::cont1238_staged_group_requires_exact_physical_cut_and_owner ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 720 filtered out; finished in 0.02s

```

## Candidate B direct WAL tests (exit 0)

```text

running 3 tests
CONT1238_VOLATILE_CUT foreign=true live_prepare_conflict=true PASS
test native_causal_journal::tests::cont1238_staged_group_volatile_owner_and_live_conflicts ... ok
CONT1238_GROUP_WAL profile=0 bytes=593 stale=true foreign=true cold=true PASS
CONT1238_GROUP_WAL profile=1 bytes=593 stale=true foreign=true cold=true PASS
CONT1238_GROUP_WAL profile=2 bytes=627 stale=true foreign=true cold=true PASS
test native_causal_journal::tests::cont1238_staged_group_requires_exact_physical_cut_and_owner ... ok
CONT1238_LARGE_WAL profile=0 bytes=1327645 seal_ns=311475556 append_ns=3969314 PASS
CONT1238_LARGE_WAL profile=1 bytes=1327645 seal_ns=296081397 append_ns=943725 PASS
CONT1238_LARGE_WAL profile=2 bytes=1327679 seal_ns=464975562 append_ns=847383 PASS
test native_causal_journal::tests::cont1238_staged_group_large_wire_roundtrip ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 720 filtered out; finished in 1.96s

```

## Candidate B native causal journal module (exit 0)

test native_causal_journal::tests::cont1080_group_overlay_abba ... ignored, isolated bounded overlay R&D; run with --ignored --nocapture --test-threads=1
test native_causal_journal::tests::cont1036_group_encoding_matches_independent_canonical_frames ... ok
test native_causal_journal::tests::cont1092_extent_crash_worker ... ok
test native_causal_journal::tests::cont1070_compact_commit_rejects_forged_binding_and_caller ... ok
test native_causal_journal::tests::cont1070_group_rejects_noncanonical_caller_projection ... ok
test native_causal_journal::tests::cont1092_extent_torn_geometry_is_only_recoverable_as_unissued_tail ... ok
test native_causal_journal::tests::cont1080_group_overlay_matches_clone_oracle_under_corruption ... ok
test native_causal_journal::tests::cont1153_reprepare_seeded_carry_and_exact_record_fences ... ok
test native_causal_journal::tests::cont1155_checkpoint_scratch_budget_cold_and_tail ... ok
test native_causal_journal::tests::cont1093_online_pack_survives_head_advance_and_reuses_two_ancestors ... ok
test native_causal_journal::tests::cont1238_staged_group_requires_exact_physical_cut_and_owner ... ok
test native_causal_journal::tests::cont1238_staged_group_volatile_owner_and_live_conflicts ... ok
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
test native_causal_journal::tests::cont1238_staged_group_large_wire_roundtrip ... ok
test native_causal_journal::tests::cont1092_extent_presealed_nonce_partial_orphan_reference_and_carry ... ok
test native_causal_journal::tests::cont1092_extent_process_crash_each_durable_boundary ... ok
test result: ok. 30 passed; 0 failed; 1 ignored; 0 measured; 692 filtered out; finished in 4.61s

Nested fault-process helper output can contain intermediate results; final module summary is 30 passed, 0 failed, 1 ignored. Direct three tests are included, not additive.

## Candidate B broader durability run

Exit 124.


## Candidate B exact integration scenario markers

```text
--- cont1168_group_cumulative_credit_matrix ---
CONT1168_CUMULATIVE mode=0 staged=false coords=2250 remaining=1846 PASS
CONT1168_CUMULATIVE mode=0 staged=true coords=2250 remaining=1846 PASS
CONT1168_CUMULATIVE mode=1 staged=false coords=2250 remaining=1846 PASS
CONT1168_CUMULATIVE mode=1 staged=true coords=2250 remaining=1846 PASS
CONT1168_CUMULATIVE mode=2 staged=false coords=2250 remaining=1846 PASS
CONT1168_CUMULATIVE mode=2 staged=true coords=2250 remaining=1846 PASS
--- cont1168_group_streaming_matrix ---
CONT1168_STREAM mode=0 PASS
CONT1168_STREAM mode=1 PASS
CONT1168_STREAM mode=2 PASS
--- cont1214_mixed_group_lease_matrix ---
CONT1214_MIXED_GROUP mode=0 lease=Some(false) PASS
CONT1214_MIXED_GROUP mode=0 lease=Some(true) PASS
CONT1214_MIXED_GROUP mode=1 lease=Some(false) PASS
CONT1214_MIXED_GROUP mode=1 lease=Some(true) PASS
CONT1214_MIXED_GROUP mode=2 lease=Some(false) PASS
CONT1214_MIXED_GROUP mode=2 lease=Some(true) PASS
--- cont1215_group_fifo_parking_matrix ---
CONT1215_GROUP_PARK mode=0 writers=4 private_prefix_refund=true ticket_preserved=true PASS
CONT1215_GROUP_PARK mode=1 writers=4 private_prefix_refund=true ticket_preserved=true PASS
CONT1215_GROUP_PARK mode=2 writers=4 private_prefix_refund=true ticket_preserved=true PASS
--- cont1216_group_building_revocation_matrix ---
CONT1216_BUILDING_REVOCATION mode=0 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=1 exact_prefix_refund=true reissue=true PASS
CONT1216_BUILDING_REVOCATION mode=2 exact_prefix_refund=true reissue=true PASS
--- cont1217_group_historical_inverse_lease_matrix ---
CONT1217_HISTORICAL_LEASE mode=0 staged=false coordinates=20 bytes=2241 work=240 PASS
CONT1217_HISTORICAL_LEASE mode=0 staged=true coordinates=20 bytes=2241 work=240 PASS
CONT1217_HISTORICAL_LEASE mode=1 staged=false coordinates=20 bytes=2241 work=240 PASS
CONT1217_HISTORICAL_LEASE mode=1 staged=true coordinates=20 bytes=2241 work=240 PASS
CONT1217_HISTORICAL_LEASE mode=2 staged=false coordinates=20 bytes=2241 work=240 PASS
CONT1217_HISTORICAL_LEASE mode=2 staged=true coordinates=20 bytes=2241 work=240 PASS
--- cont1217_group_historical_inverse_matrix ---
CONT1217_GROUP_HISTORICAL mode=0 members=3 exact_handle=true conflict_atomic=true cold=true PASS
CONT1217_GROUP_HISTORICAL mode=1 members=3 exact_handle=true conflict_atomic=true cold=true PASS
CONT1217_GROUP_HISTORICAL mode=2 members=3 exact_handle=true conflict_atomic=true cold=true PASS
--- cont1219_guarded_crash_matrix ---
CONT1219_GUARDED_CRASH mode=0 point=before_write committed=false PASS
CONT1219_GUARDED_CRASH mode=0 point=torn_body committed=false PASS
CONT1219_GUARDED_CRASH mode=0 point=torn_root committed=false PASS
CONT1219_GUARDED_CRASH mode=0 point=after_sync committed=true PASS
CONT1219_GUARDED_CRASH mode=0 point=uncertain committed=true PASS
CONT1219_GUARDED_CRASH mode=1 point=before_write committed=false PASS
CONT1219_GUARDED_CRASH mode=1 point=torn_body committed=false PASS
CONT1219_GUARDED_CRASH mode=1 point=torn_root committed=false PASS
CONT1219_GUARDED_CRASH mode=1 point=after_sync committed=true PASS
CONT1219_GUARDED_CRASH mode=1 point=uncertain committed=true PASS
CONT1219_GUARDED_CRASH mode=2 point=before_write committed=false PASS
CONT1219_GUARDED_CRASH mode=2 point=torn_body committed=false PASS
CONT1219_GUARDED_CRASH mode=2 point=torn_root committed=false PASS
CONT1219_GUARDED_CRASH mode=2 point=after_sync committed=true PASS
CONT1219_GUARDED_CRASH mode=2 point=uncertain committed=true PASS
--- cont1219_guarded_group_lease_matrix ---
CONT1219_GUARDED_GROUP 0 Some(false) prefixed=false PASS
CONT1219_GUARDED_GROUP 0 Some(false) prefixed=true PASS
CONT1219_GUARDED_GROUP 0 Some(true) prefixed=false PASS
CONT1219_GUARDED_GROUP 0 Some(true) prefixed=true PASS
CONT1219_GUARDED_GROUP 1 Some(false) prefixed=false PASS
CONT1219_GUARDED_GROUP 1 Some(false) prefixed=true PASS
CONT1219_GUARDED_GROUP 1 Some(true) prefixed=false PASS
CONT1219_GUARDED_GROUP 1 Some(true) prefixed=true PASS
CONT1219_GUARDED_GROUP 2 Some(false) prefixed=false PASS
CONT1219_GUARDED_GROUP 2 Some(false) prefixed=true PASS
CONT1219_GUARDED_GROUP 2 Some(true) prefixed=false PASS
CONT1219_GUARDED_GROUP 2 Some(true) prefixed=true PASS
--- cont1223_mixed_inverse_crash_matrix ---
CONT1223_MIXED_INVERSE_CRASH mode=0 point=before_write committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=0 point=torn_body committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=0 point=torn_root committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=0 point=after_sync committed=true PASS
CONT1223_MIXED_INVERSE_CRASH mode=0 point=uncertain committed=true PASS
CONT1223_MIXED_INVERSE_CRASH mode=1 point=before_write committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=1 point=torn_body committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=1 point=torn_root committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=1 point=after_sync committed=true PASS
CONT1223_MIXED_INVERSE_CRASH mode=1 point=uncertain committed=true PASS
CONT1223_MIXED_INVERSE_CRASH mode=2 point=before_write committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=2 point=torn_body committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=2 point=torn_root committed=false PASS
CONT1223_MIXED_INVERSE_CRASH mode=2 point=after_sync committed=true PASS
CONT1223_MIXED_INVERSE_CRASH mode=2 point=uncertain committed=true PASS
--- cont1223_reference_prefix_lease_matrix ---
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=false stale=0 PASS
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=false stale=0 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=false stale=0 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=false stale=0 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=false stale=0 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=false stale=0 PASS
--- cont1224_epoch_group_field_lease_acceptance ---
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
--- cont1227_stale_prefix_lease_matrix ---
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=false stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=true stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=false stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=true stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=false stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=true stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=false stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=0 lease=Some(true) owned=true stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=false stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=true stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=false stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(false) owned=true stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=false stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=true stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=false stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=1 lease=Some(true) owned=true stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=false stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=true stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=false stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(false) owned=true stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=false stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=true stale=1 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=false stale=2 PASS
CONT1223_REFERENCE_PREFIX mode=2 lease=Some(true) owned=true stale=2 PASS
--- cont1236_integrated_migration_crash_matrix ---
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
--- cont1236_integrated_source_crash_matrix ---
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
--- cont1237_group_off_turn_retry_matrix ---
CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
--- cont1237_group_rolling_writers_matrix ---
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.619 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=14.829 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=101 elapsed_ms=163.567 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=3.599 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=12.786 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=114 elapsed_ms=133.418 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=3.584 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=12.559 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=118 elapsed_ms=123.680 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=3.941 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=12.869 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=112 elapsed_ms=120.179 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=4.346 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=15.893 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=110 elapsed_ms=119.871 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=3.798 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=15.259 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=108 elapsed_ms=129.396 credit=(224, 3936, 8370640, 1041472) PASS
```

## Scoped writer hold distribution

126 marked writer turns, nanoseconds. Nearest-rank p99.

| Metric | Min | Median | P99 | Max |
|---|---:|---:|---:|---:|
| wait | 961 | 1236.5 | 12003717 | 19287837 |
| parked | 0 | 0.0 | 0 | 0 |
| hold | 372186 | 573337.0 | 3546855 | 4412285 |

```text
CONT1114_FIFO_WRITER wait_ns=1112 parked_ns=0 hold_ns=465523
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=4.619 credit=(254, 4086, 8387500, 1048372) PASS
CONT1114_FIFO_WRITER wait_ns=1382 parked_ns=0 hold_ns=778763
CONT1114_FIFO_WRITER wait_ns=1052 parked_ns=0 hold_ns=578915
CONT1114_FIFO_WRITER wait_ns=1012 parked_ns=0 hold_ns=435278
CONT1114_FIFO_WRITER wait_ns=1112 parked_ns=0 hold_ns=479263
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=14.829 credit=(248, 4056, 8384128, 1047568) PASS
CONT1114_FIFO_WRITER wait_ns=1272 parked_ns=0 hold_ns=594913
CONT1114_FIFO_WRITER wait_ns=19287837 parked_ns=0 hold_ns=669262
CONT1114_FIFO_WRITER wait_ns=11590735 parked_ns=0 hold_ns=856347
CONT1114_FIFO_WRITER wait_ns=5289203 parked_ns=0 hold_ns=513503
CONT1114_FIFO_WRITER wait_ns=4358947 parked_ns=0 hold_ns=579541
CONT1114_FIFO_WRITER wait_ns=8181577 parked_ns=0 hold_ns=642222
CONT1114_FIFO_WRITER wait_ns=4924467 parked_ns=0 hold_ns=481727
CONT1114_FIFO_WRITER wait_ns=3168701 parked_ns=0 hold_ns=440386
CONT1114_FIFO_WRITER wait_ns=981 parked_ns=0 hold_ns=386988
CONT1114_FIFO_WRITER wait_ns=1062 parked_ns=0 hold_ns=2852026
CONT1114_FIFO_WRITER wait_ns=2696958 parked_ns=0 hold_ns=573873
CONT1114_FIFO_WRITER wait_ns=1002 parked_ns=0 hold_ns=3075503
CONT1114_FIFO_WRITER wait_ns=1121 parked_ns=0 hold_ns=516068
CONT1114_FIFO_WRITER wait_ns=1002 parked_ns=0 hold_ns=372186
CONT1114_FIFO_WRITER wait_ns=1091 parked_ns=0 hold_ns=4412285
CONT1114_FIFO_WRITER wait_ns=1442 parked_ns=0 hold_ns=539241
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=101 elapsed_ms=163.567 credit=(224, 3936, 8370640, 1041472) PASS
CONT1114_FIFO_WRITER wait_ns=1162 parked_ns=0 hold_ns=535817
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=3.599 credit=(254, 4086, 8387500, 1048372) PASS
CONT1114_FIFO_WRITER wait_ns=1742 parked_ns=0 hold_ns=502337
CONT1114_FIFO_WRITER wait_ns=1251 parked_ns=0 hold_ns=421269
CONT1114_FIFO_WRITER wait_ns=1061 parked_ns=0 hold_ns=409872
CONT1114_FIFO_WRITER wait_ns=1162 parked_ns=0 hold_ns=453055
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=12.786 credit=(248, 4056, 8384128, 1047568) PASS
CONT1114_FIFO_WRITER wait_ns=1302 parked_ns=0 hold_ns=525151
CONT1114_FIFO_WRITER wait_ns=9372074 parked_ns=0 hold_ns=465223
CONT1114_FIFO_WRITER wait_ns=10249241 parked_ns=0 hold_ns=538591
CONT1114_FIFO_WRITER wait_ns=4939008 parked_ns=0 hold_ns=472764
CONT1114_FIFO_WRITER wait_ns=5363662 parked_ns=0 hold_ns=623955
CONT1114_FIFO_WRITER wait_ns=7766158 parked_ns=0 hold_ns=2358081
CONT1114_FIFO_WRITER wait_ns=7176792 parked_ns=0 hold_ns=480445
CONT1114_FIFO_WRITER wait_ns=2772910 parked_ns=0 hold_ns=439114
CONT1114_FIFO_WRITER wait_ns=1466562 parked_ns=0 hold_ns=586691
CONT1114_FIFO_WRITER wait_ns=1022 parked_ns=0 hold_ns=3013934
CONT1114_FIFO_WRITER wait_ns=972 parked_ns=0 hold_ns=604507
CONT1114_FIFO_WRITER wait_ns=982 parked_ns=0 hold_ns=1767874
CONT1114_FIFO_WRITER wait_ns=1072 parked_ns=0 hold_ns=531970
CONT1114_FIFO_WRITER wait_ns=1011 parked_ns=0 hold_ns=468858
CONT1114_FIFO_WRITER wait_ns=1102 parked_ns=0 hold_ns=788077
CONT1114_FIFO_WRITER wait_ns=1012 parked_ns=0 hold_ns=507585
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=114 elapsed_ms=133.418 credit=(224, 3936, 8370640, 1041472) PASS
CONT1114_FIFO_WRITER wait_ns=981 parked_ns=0 hold_ns=548365
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=3.584 credit=(254, 4086, 8387500, 1048372) PASS
CONT1114_FIFO_WRITER wait_ns=1082 parked_ns=0 hold_ns=500594
CONT1114_FIFO_WRITER wait_ns=1152 parked_ns=0 hold_ns=427318
CONT1114_FIFO_WRITER wait_ns=971 parked_ns=0 hold_ns=565460
CONT1114_FIFO_WRITER wait_ns=971 parked_ns=0 hold_ns=425665
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=12.559 credit=(248, 4056, 8384128, 1047568) PASS
CONT1114_FIFO_WRITER wait_ns=1392 parked_ns=0 hold_ns=521775
CONT1114_FIFO_WRITER wait_ns=6621353 parked_ns=0 hold_ns=527314
CONT1114_FIFO_WRITER wait_ns=8043845 parked_ns=0 hold_ns=854955
CONT1114_FIFO_WRITER wait_ns=7338260 parked_ns=0 hold_ns=509377
CONT1114_FIFO_WRITER wait_ns=6002169 parked_ns=0 hold_ns=602805
CONT1114_FIFO_WRITER wait_ns=3834919 parked_ns=0 hold_ns=689832
CONT1114_FIFO_WRITER wait_ns=1917304 parked_ns=0 hold_ns=2201771
CONT1114_FIFO_WRITER wait_ns=4769640 parked_ns=0 hold_ns=543868
CONT1114_FIFO_WRITER wait_ns=121969 parked_ns=0 hold_ns=578158
CONT1114_FIFO_WRITER wait_ns=864709 parked_ns=0 hold_ns=652868
CONT1114_FIFO_WRITER wait_ns=1001 parked_ns=0 hold_ns=572801
CONT1114_FIFO_WRITER wait_ns=1022 parked_ns=0 hold_ns=732946
CONT1114_FIFO_WRITER wait_ns=1181 parked_ns=0 hold_ns=484030
CONT1114_FIFO_WRITER wait_ns=1322 parked_ns=0 hold_ns=449740
CONT1114_FIFO_WRITER wait_ns=1231 parked_ns=0 hold_ns=597207
CONT1114_FIFO_WRITER wait_ns=1222 parked_ns=0 hold_ns=457742
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=118 elapsed_ms=123.680 credit=(224, 3936, 8370640, 1041472) PASS
CONT1114_FIFO_WRITER wait_ns=1071 parked_ns=0 hold_ns=536858
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=3.941 credit=(254, 4086, 8387500, 1048372) PASS
CONT1114_FIFO_WRITER wait_ns=1232 parked_ns=0 hold_ns=518761
CONT1114_FIFO_WRITER wait_ns=961 parked_ns=0 hold_ns=433156
CONT1114_FIFO_WRITER wait_ns=1302 parked_ns=0 hold_ns=601914
CONT1114_FIFO_WRITER wait_ns=991 parked_ns=0 hold_ns=404965
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=12.869 credit=(248, 4056, 8384128, 1047568) PASS
CONT1114_FIFO_WRITER wait_ns=1573 parked_ns=0 hold_ns=657966
CONT1114_FIFO_WRITER wait_ns=12003717 parked_ns=0 hold_ns=574002
CONT1114_FIFO_WRITER wait_ns=7563721 parked_ns=0 hold_ns=661991
CONT1114_FIFO_WRITER wait_ns=2420793 parked_ns=0 hold_ns=643364
CONT1114_FIFO_WRITER wait_ns=5347208 parked_ns=0 hold_ns=578549
CONT1114_FIFO_WRITER wait_ns=3518474 parked_ns=0 hold_ns=2378050
CONT1114_FIFO_WRITER wait_ns=2552847 parked_ns=0 hold_ns=548374
CONT1114_FIFO_WRITER wait_ns=450651 parked_ns=0 hold_ns=652998
CONT1114_FIFO_WRITER wait_ns=4146586 parked_ns=0 hold_ns=763661
CONT1114_FIFO_WRITER wait_ns=1433024 parked_ns=0 hold_ns=533122
CONT1114_FIFO_WRITER wait_ns=1011 parked_ns=0 hold_ns=581984
CONT1114_FIFO_WRITER wait_ns=1021 parked_ns=0 hold_ns=1806401
CONT1114_FIFO_WRITER wait_ns=992 parked_ns=0 hold_ns=569786
CONT1114_FIFO_WRITER wait_ns=1001 parked_ns=0 hold_ns=581253
CONT1114_FIFO_WRITER wait_ns=1012 parked_ns=0 hold_ns=699787
CONT1114_FIFO_WRITER wait_ns=1111 parked_ns=0 hold_ns=594683
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=112 elapsed_ms=120.179 credit=(224, 3936, 8370640, 1041472) PASS
CONT1114_FIFO_WRITER wait_ns=1241 parked_ns=0 hold_ns=464803
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=4.346 credit=(254, 4086, 8387500, 1048372) PASS
CONT1114_FIFO_WRITER wait_ns=1342 parked_ns=0 hold_ns=510069
CONT1114_FIFO_WRITER wait_ns=991 parked_ns=0 hold_ns=516388
CONT1114_FIFO_WRITER wait_ns=1292 parked_ns=0 hold_ns=829187
CONT1114_FIFO_WRITER wait_ns=1432 parked_ns=0 hold_ns=493344
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=15.893 credit=(248, 4056, 8384128, 1047568) PASS
CONT1114_FIFO_WRITER wait_ns=1151 parked_ns=0 hold_ns=552081
CONT1114_FIFO_WRITER wait_ns=8544220 parked_ns=0 hold_ns=576596
CONT1114_FIFO_WRITER wait_ns=4233744 parked_ns=0 hold_ns=671596
CONT1114_FIFO_WRITER wait_ns=5550707 parked_ns=0 hold_ns=532642
CONT1114_FIFO_WRITER wait_ns=6459080 parked_ns=0 hold_ns=434928
CONT1114_FIFO_WRITER wait_ns=8511046 parked_ns=0 hold_ns=586952
CONT1114_FIFO_WRITER wait_ns=359517 parked_ns=0 hold_ns=639959
CONT1114_FIFO_WRITER wait_ns=972 parked_ns=0 hold_ns=3546855
CONT1114_FIFO_WRITER wait_ns=1111 parked_ns=0 hold_ns=1075559
CONT1114_FIFO_WRITER wait_ns=1186942 parked_ns=0 hold_ns=568704
CONT1114_FIFO_WRITER wait_ns=1002 parked_ns=0 hold_ns=1223365
CONT1114_FIFO_WRITER wait_ns=1232 parked_ns=0 hold_ns=963724
CONT1114_FIFO_WRITER wait_ns=1282 parked_ns=0 hold_ns=425665
CONT1114_FIFO_WRITER wait_ns=981 parked_ns=0 hold_ns=625198
CONT1114_FIFO_WRITER wait_ns=1102 parked_ns=0 hold_ns=525191
CONT1114_FIFO_WRITER wait_ns=991 parked_ns=0 hold_ns=425625
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=110 elapsed_ms=119.871 credit=(224, 3936, 8370640, 1041472) PASS
CONT1114_FIFO_WRITER wait_ns=1011 parked_ns=0 hold_ns=502718
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=3.798 credit=(254, 4086, 8387500, 1048372) PASS
CONT1114_FIFO_WRITER wait_ns=1031 parked_ns=0 hold_ns=522537
CONT1114_FIFO_WRITER wait_ns=981 parked_ns=0 hold_ns=420638
CONT1114_FIFO_WRITER wait_ns=1342 parked_ns=0 hold_ns=673729
CONT1114_FIFO_WRITER wait_ns=992 parked_ns=0 hold_ns=508035
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=15.259 credit=(248, 4056, 8384128, 1047568) PASS
CONT1114_FIFO_WRITER wait_ns=1112 parked_ns=0 hold_ns=572700
CONT1114_FIFO_WRITER wait_ns=10976776 parked_ns=0 hold_ns=578179
CONT1114_FIFO_WRITER wait_ns=5543315 parked_ns=0 hold_ns=710663
CONT1114_FIFO_WRITER wait_ns=7716421 parked_ns=0 hold_ns=507555
CONT1114_FIFO_WRITER wait_ns=6105491 parked_ns=0 hold_ns=1005946
CONT1114_FIFO_WRITER wait_ns=1112 parked_ns=0 hold_ns=703582
CONT1114_FIFO_WRITER wait_ns=783119 parked_ns=0 hold_ns=1771575
CONT1114_FIFO_WRITER wait_ns=1021 parked_ns=0 hold_ns=598609
CONT1114_FIFO_WRITER wait_ns=3056576 parked_ns=0 hold_ns=780445
CONT1114_FIFO_WRITER wait_ns=991 parked_ns=0 hold_ns=1302221
CONT1114_FIFO_WRITER wait_ns=982 parked_ns=0 hold_ns=1981188
CONT1114_FIFO_WRITER wait_ns=991 parked_ns=0 hold_ns=636274
CONT1114_FIFO_WRITER wait_ns=1092 parked_ns=0 hold_ns=3542579
CONT1114_FIFO_WRITER wait_ns=961 parked_ns=0 hold_ns=589295
CONT1114_FIFO_WRITER wait_ns=1222 parked_ns=0 hold_ns=397944
CONT1114_FIFO_WRITER wait_ns=971 parked_ns=0 hold_ns=489789
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=108 elapsed_ms=129.396 credit=(224, 3936, 8370640, 1041472) PASS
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
- [ ] Rerun same full integrated matrix after remaining #14/#17 production changes (final regression, not a new diagnostic or reason to expand grammar).

### #17 Proven bounded writer pause — OPEN
- [x] Scoped positive credit, FIFO ticket preservation, debt/refund/placement accounting, previous 1/4/16-writer measurements; not a universal bound.
- [x] Scoped off-turn native group private B1/model/causal/guard/Query preview and cumulative credit/debt preparation. Sealed pin authority and exact retry on reacquire, rejected preview cannot publish. CONT1237 B: six racing retries and 18 small grouped writer cohorts passed.
- [x] Scoped historical suffix and inverse formation from pinned persistent causal roots outside FIFO (CONT1237 B only). Coverage/checkpoint floor exact on reacquire; initial epoch-origin and archive read cost remain.
- [x] Scoped off-turn native revision-group WAL preparation: existing WAL owner issues single-use physical-cut sealer, exact group encoding and strict descriptor/effect roundtrip, encrypted seal and hash-chain root before FIFO reacquisition. Live prepared-key/target/causal-frontier checks, same append, sync, publication remain. Directory/SingleFile/Encrypted reject changed physical cut with same semantic HEAD and foreign owner; encrypted competing nonces differ, volatile owner and live PREPARE conflict rejected. CONT1238 B 3 direct tests (including 1.33 MB record), 30 native causal journal tests passed, 1 ignored, 17 actual plan filters passed. Generic direct group entry uses same sealed publisher but may still run synchronously. No new WAL format, no extra publisher.
- [x] Scoped observed holder timings CONT1238 B: 126 marked writer turns in 18 small group cohorts; median 0.573 ms, p99 3.547 ms, max 4.412 ms. Wait max 19.288 ms; 16 writers 101–118 stale preparations. These are measurements, not hard ceilings, exclude unmarked initial capture and other critical sections. Direct 1.33 MB WAL seal 296–465 ms outside turn, append 0.85–3.97 ms, not whole runtime writer turn.
- [ ] Remaining initial/final turn work: lease pin/clone, epoch origin/archive, Watch lineage/projection, exact retry and per-member live authority checks (sorted temporary keys/effect IDs and prerequisite traversal), residual migration encoder/pack/encrypt, native append/sync and full authority publication/deallocation. Bound aggregate work/scratch before allocation and measure actual critical sections; do not claim constant cost from off-turn group encoding. Synchronous generic path unchanged in lock placement. No duplicate owner.
- [x] Scoped small two-member relation-group Scan rewrites: 1/4/16 writers x Building/Staged x 3 profiles, all 18 passed with stale reformation and exact credit, pinned/cold verification. This is not a universal bound or starvation proof.
- [ ] Actual hostile rolling 1/4/16 writers with all required Q/I/H mechanisms, bounded holder time and progress, no ticket loss, no starvation; measure and prove actual hot critical-section bound including encrypted profile. No promotion from off-lock exact replay alone.

### Closure order
#14 aggregate scratch/affected-work admission and only remaining actual original typed/compound acceptance failures, then #17 bounded writer pause/progress, rerun #16 integrated matrix on final candidate. Do not continue #15 unless a real required scenario fails. I/H broader backlog preserved but not a parallel priority except when blocking these gates.

