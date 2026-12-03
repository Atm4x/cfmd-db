# CONT1222 — common historical mixed/model inverse group authority

Canonical input CONT1221 C; final D (B/C/D production identical; C fixes test lookup, D corrects inherited test grammar assertions only). Resumed after message-stream failure at 2026-12-01T19:00:20Z. This elapsed wall time includes the extended durability run and interruption, not a 20-minute iteration. First observed UTC 2026-12-01T18:25:31+00:00, evidence cutoff 2026-12-01T19:04:09.874407+00:00, elapsed 0:38:38.874407. Packaging excluded. All 5219 input SHA256 entries checked before editing. Rust 1.100.0 offline locked check -j2 test -j1 under 4 GiB; CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Required #15 cutover

Move the existing single mixed historical certificate (field/ownership returning chains, lifecycle barriers, exact occurrence continuity and disjoint-column merge) into kernel-durability/domain/historical_inverse1222.rs. Both single source issuance and grouped causal authority derive obligations from the same pure function with an authenticated oldest-first suffix. Exact same semantic epoch and contiguous single-revision edges are required. The source group publisher pins the original singleton frontier, appends the preceding private receipt sequence in correct order, checks exact reverse/forward model pair against the private model and invokes the existing B1 finite producer (or existing field-only ordinary issuer for empty relation obligations). The group WAL and persisted retry grammar admit this same certified historical marker; replay checks original model complement/forward pair, exact occurrence obligations, original frontier and whole causal suffix, using original canonical intent where Carrier causal projection removes redundant row mutations. New merged rows get independently issued B1 coordinates, no fabricated Carrier. The same group atomic publisher, publication lock, prefix credits and recovery remain. No SQL route, new fallback, additional persistent physical owner, compatibility reader or weakened history guards.

New 4-member fixture starts with an existing group containing model-only, relation-only and mixed edits, then stages an unrelated row and a field away-and-return pair before applying two historical inverses against private prefixes. It verifies exact deleted logical duplicate identity, unaffected old duplicates, model value, independently evaluated materialization, rejection of nonreturning model history/fake source effect, unchanged credit and debt on failure, exact retry, checkpoint/compaction and cold reopen. Ordinary same-epoch group also verifies retry after causal retirement. Building/Staged variants use the original migration with left filter and right duplication. B test selected first record in full causal ideal instead of record targeting requested revision; both new B tests rejected the wrongly addressed effect. C fixes lookup only and uses unchanged production and assertions. Initial B type check also caught physical slot vs StableRowHandle mismatch in new acceptance; corrected to logical occurrence identity.

## Remaining mandatory acceptance

Only scoped same-epoch mixed/model group inverse is covered. Cross-epoch inverse and general stale/reference-rich source-issued prefixes remain. New mixed-group-specific crash injection not run; prior relation-only group crash regression is not equivalent to a mixed-inverse crash matrix. Shared certificate scans retained suffix and allocates HistoryScratch/Global scratch; no universal aggregate budget, bounded pause, or arbitrary historical coverage claimed. #14 unchanged; general structural/shared forest, arbitrary typed crossing/Bag Rank and aggregate scratch/work remain. #16 integrated Q/I/H and #17 bounded writer pause/progress remain. Full workspace suite not run.

## Changed source files

- `crates/kernel-durability/src/domain.rs`
- `crates/kernel-durability/src/domain/causal.rs`
- `crates/kernel-durability/src/domain/transaction.rs`
- `crates/kernel-durability/src/lib.rs`
- `crates/kernel-durability/src/metadata/tests.rs`
- `crates/kernel-durability/src/store/causal_ledger.rs`
- `crates/kernel-durability/src/store/tests.rs`
- `crates/kernel-durability/src/store/transition.rs`
- `crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs`
- `crates/kernel-plan/src/runtime_impl/durable/source_historical_mixed_inverse676.rs`
- `crates/kernel-plan/src/test_parts/cont1168_relation_group.rs`
- NEW `crates/kernel-durability/src/domain/historical_inverse1222.rs`

## Build and verification scope

Full kernel-plan --tests check of final C; temporary scoped integration lib registration retains helpers and selected acceptance assertions. Original complete test_parts restored and compared byte-for-byte (empty diff). Prior B regression results apply to identical production; no claim that unrun tests passed.
- A production check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 59.59s
- B initial new test check: exit 101 — error[E0308]: mismatched types; error: could not compile `kernel-plan` (lib test) due to 1 previous error; 41 warnings emitted
- B corrected full harness check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.18s
- B scoped integration build: exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 26s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:26.56; Maximum resident set size (kbytes): 3055220
- C full harness check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 40.15s
- C scoped integration build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 23s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:23.90; Maximum resident set size (kbytes): 3026752

## Exact integration test ledger — B

- cont1213_exact_group_retry_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.15s; WALL=0.15 CPU=0.09 RSS=61952
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 0, write_successes: 0, write_requested_bytes: 0, write_completed_bytes: 0, sync_all_calls: 1, sync_all_successes: 1, sync_all_elapsed_ns: 265163, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 17, staged_table_validation_bytes_h0012: 0, staged_section_validations_h0012: 0, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 838471, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 2665944, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
- cont1214_mixed_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.13s; WALL=0.13 CPU=0.08 RSS=60372
  - CONT1214_MIXED_GROUP mode=1 lease=None PASS
  - CONT1214_MIXED_GROUP mode=2 lease=None PASS
- cont1215_cascade_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.27s; WALL=0.26 CPU=0.17 RSS=62296
  - CONT1215_CASCADE_GROUP mode=1 lease=None PASS
  - CONT1215_CASCADE_GROUP mode=2 lease=None PASS
- cont1217_group_historical_inverse exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 472 filtered out; finished in 0.48s; WALL=0.48 CPU=0.32 RSS=62800
  - CONT1217_HISTORICAL_LEASE mode=0 staged=true coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=1 staged=false coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=1 staged=true coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=2 staged=false coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=2 staged=true coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_GROUP_HISTORICAL mode=1 members=3 exact_handle=true conflict_atomic=true cold=true PASS
  - CONT1217_GROUP_HISTORICAL mode=2 members=3 exact_handle=true conflict_atomic=true cold=true PASS
- cont1218_historical_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 1.34s; WALL=1.34 CPU=0.88 RSS=62120
  - CONT1218_HISTORICAL_CRASH mode=0 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=uncertain committed=true PASS
- cont1219_guarded_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.57s; WALL=0.57 CPU=0.43 RSS=62796
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=true PASS
- cont1219_guarded_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.26s; WALL=0.26 CPU=0.13 RSS=57880
  - CONT1219_GUARDED_GROUP 0 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=true PASS
- cont1222_mixed_inverse_group_lease_matrix exit 101 — mixed historical group: Err(Runtime(InvalidRevisionTransition)); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.07s; WALL=0.07 CPU=0.02 RSS=78560
- cont1222_mixed_inverse_group_storage_matrix exit 101 — mixed historical group: Err(Runtime(InvalidRevisionTransition)); test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.06s; WALL=0.07 CPU=0.02 RSS=76980
- cont678_historical exit 0 — test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 467 filtered out; finished in 0.48s; WALL=0.48 CPU=0.17 RSS=59996
- cont679_historical exit 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 471 filtered out; finished in 0.16s; WALL=0.16 CPU=0.07 RSS=59332
- cont680_historical exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 469 filtered out; finished in 0.32s; WALL=0.32 CPU=0.12 RSS=59592

## Exact integration test ledger — C

- cont1168_group_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.79s; WALL=0.78 CPU=0.45 RSS=61832
  - CONT1168_GROUP_CRASH mode=0 point=before_write committed=false PASS
  - CONT1168_GROUP_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1168_GROUP_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1168_GROUP_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1168_GROUP_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1168_GROUP_CRASH mode=1 point=before_write committed=false PASS
  - CONT1168_GROUP_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1168_GROUP_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1168_GROUP_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1168_GROUP_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1168_GROUP_CRASH mode=2 point=before_write committed=false PASS
  - CONT1168_GROUP_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1168_GROUP_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1168_GROUP_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1168_GROUP_CRASH mode=2 point=uncertain committed=true PASS
- cont1168_group_cumulative_credit_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.96s; WALL=0.96 CPU=0.82 RSS=65712
  - CONT1168_CUMULATIVE mode=0 staged=true coords=2250 remaining=1846 PASS
  - CONT1168_CUMULATIVE mode=1 staged=false coords=2250 remaining=1846 PASS
  - CONT1168_CUMULATIVE mode=1 staged=true coords=2250 remaining=1846 PASS
  - CONT1168_CUMULATIVE mode=2 staged=false coords=2250 remaining=1846 PASS
  - CONT1168_CUMULATIVE mode=2 staged=true coords=2250 remaining=1846 PASS
- cont1168_group_streaming_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.34s; WALL=0.34 CPU=0.24 RSS=62252
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 0, write_successes: 0, write_requested_bytes: 0, write_completed_bytes: 0, sync_all_calls: 1, sync_all_successes: 1, sync_all_elapsed_ns: 357059, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 17, staged_table_validation_bytes_h0012: 0, staged_section_validations_h0012: 0, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1168_STREAM mode=0 PASS
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 3862688, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1168_STREAM mode=1 PASS
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 1177684, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1168_STREAM mode=2 PASS
- cont1213_exact_group_retry_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.18s; WALL=0.18 CPU=0.11 RSS=62008
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 0, write_successes: 0, write_requested_bytes: 0, write_completed_bytes: 0, sync_all_calls: 1, sync_all_successes: 1, sync_all_elapsed_ns: 316709, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 17, staged_table_validation_bytes_h0012: 0, staged_section_validations_h0012: 0, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 907644, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 1056464, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
- cont1214_mixed_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.62s; WALL=0.62 CPU=0.36 RSS=60012
  - CONT1214_MIXED_CRASH mode=0 point=before_write committed=false PASS
  - CONT1214_MIXED_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1214_MIXED_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1214_MIXED_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1214_MIXED_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1214_MIXED_CRASH mode=1 point=before_write committed=false PASS
  - CONT1214_MIXED_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1214_MIXED_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1214_MIXED_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1214_MIXED_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1214_MIXED_CRASH mode=2 point=before_write committed=false PASS
  - CONT1214_MIXED_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1214_MIXED_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1214_MIXED_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1214_MIXED_CRASH mode=2 point=uncertain committed=true PASS
- cont1214_mixed_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.31s; WALL=0.31 CPU=0.19 RSS=61824
  - CONT1214_MIXED_GROUP mode=0 lease=Some(false) PASS
  - CONT1214_GROUP_CREDIT mode=0 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(253, 4078, 8386847, 1048458)
  - CONT1214_MIXED_GROUP mode=0 lease=Some(true) PASS
  - CONT1214_GROUP_CREDIT mode=1 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(253, 4078, 8386847, 1048458)
  - CONT1214_MIXED_GROUP mode=1 lease=Some(false) PASS
  - CONT1214_GROUP_CREDIT mode=1 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(253, 4078, 8386847, 1048458)
  - CONT1214_MIXED_GROUP mode=1 lease=Some(true) PASS
  - CONT1214_GROUP_CREDIT mode=2 lease=Some(false) before=(256, 4096, 8388608, 1048576) after=(253, 4078, 8386847, 1048458)
  - CONT1214_MIXED_GROUP mode=2 lease=Some(false) PASS
  - CONT1214_GROUP_CREDIT mode=2 lease=Some(true) before=(256, 4096, 8388608, 1048576) after=(253, 4078, 8386847, 1048458)
  - CONT1214_MIXED_GROUP mode=2 lease=Some(true) PASS
- cont1214_mixed_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.13s; WALL=0.13 CPU=0.08 RSS=60692
  - CONT1214_MIXED_GROUP mode=1 lease=None PASS
  - CONT1214_MIXED_GROUP mode=2 lease=None PASS
- cont1215_cascade_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.03s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 1.36s; WALL=1.36 CPU=1.03 RSS=62404
  - CONT1215_CASCADE_CRASH mode=0 point=before_write committed=false PASS
  - CONT1215_CASCADE_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1215_CASCADE_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1215_CASCADE_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1215_CASCADE_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1215_CASCADE_CRASH mode=1 point=before_write committed=false PASS
  - CONT1215_CASCADE_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1215_CASCADE_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1215_CASCADE_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1215_CASCADE_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1215_CASCADE_CRASH mode=2 point=before_write committed=false PASS
  - CONT1215_CASCADE_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1215_CASCADE_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1215_CASCADE_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1215_CASCADE_CRASH mode=2 point=uncertain committed=true PASS
- cont1215_cascade_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.32s; WALL=0.32 CPU=0.23 RSS=62176
  - CONT1215_CASCADE_GROUP mode=1 lease=None PASS
  - CONT1215_CASCADE_GROUP mode=2 lease=None PASS
- cont1215_group_fifo_parking_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.20s; WALL=0.21 CPU=0.18 RSS=68536
  - CONT1215_GROUP_PARK mode=1 writers=4 private_prefix_refund=true ticket_preserved=true PASS
  - CONT1215_GROUP_PARK mode=2 writers=4 private_prefix_refund=true ticket_preserved=true PASS
- cont1216_group_building_revocation_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.89s; WALL=0.89 CPU=0.80 RSS=65872
  - CONT1216_BUILDING_REVOCATION mode=1 exact_prefix_refund=true reissue=true PASS
  - CONT1216_BUILDING_REVOCATION mode=2 exact_prefix_refund=true reissue=true PASS
- cont1217_group_historical_inverse exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 472 filtered out; finished in 0.56s; WALL=0.56 CPU=0.36 RSS=63188
  - CONT1217_HISTORICAL_LEASE mode=0 staged=true coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=1 staged=false coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=1 staged=true coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=2 staged=false coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_HISTORICAL_LEASE mode=2 staged=true coordinates=20 bytes=2241 work=240 PASS
  - CONT1217_GROUP_HISTORICAL mode=1 members=3 exact_handle=true conflict_atomic=true cold=true PASS
  - CONT1217_GROUP_HISTORICAL mode=2 members=3 exact_handle=true conflict_atomic=true cold=true PASS
- cont1218_historical_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.02s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 1.22s; WALL=1.22 CPU=0.84 RSS=61708
  - CONT1218_HISTORICAL_CRASH mode=0 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=before_write committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1218_HISTORICAL_CRASH mode=2 point=uncertain committed=true PASS
- cont1219_guarded_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.01s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.74s; WALL=0.74 CPU=0.43 RSS=60988
  - CONT1219_GUARDED_CRASH mode=0 point=before_write committed=false PASS
  - CONT1219_GUARDED_CRASH mode=0 point=torn_body committed=false PASS
  - CONT1219_GUARDED_CRASH mode=0 point=torn_root committed=false PASS
  - CONT1219_GUARDED_CRASH mode=0 point=after_sync committed=true PASS
  - CONT1219_GUARDED_CRASH mode=0 point=uncertain committed=true PASS
  - CONT1219_GUARDED_CRASH mode=1 point=before_write committed=false PASS
  - CONT1219_GUARDED_CRASH mode=1 point=torn_body committed=false PASS
  - CONT1219_GUARDED_CRASH mode=1 point=torn_root committed=false PASS
  - CONT1219_GUARDED_CRASH mode=1 point=after_sync committed=true PASS
  - CONT1219_GUARDED_CRASH mode=1 point=uncertain committed=true PASS
  - CONT1219_GUARDED_CRASH mode=2 point=before_write committed=false PASS
  - CONT1219_GUARDED_CRASH mode=2 point=torn_body committed=false PASS
  - CONT1219_GUARDED_CRASH mode=2 point=torn_root committed=false PASS
  - CONT1219_GUARDED_CRASH mode=2 point=after_sync committed=true PASS
  - CONT1219_GUARDED_CRASH mode=2 point=uncertain committed=true PASS
- cont1219_guarded_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.65s; WALL=0.65 CPU=0.42 RSS=63012
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 0 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 0 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 0 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 1 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 1 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 1 Some(true) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(false) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 2 Some(false) prefixed=true PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=false PASS
  - CONT1219_GUARDED_CREDIT 2 Some(true) prefixed=true (256, 4096, 8388608, 1048576) (253, 4073, 8385106, 1047441)
  - CONT1219_GUARDED_GROUP 2 Some(true) prefixed=true PASS
- cont1219_guarded_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.33s; WALL=0.33 CPU=0.19 RSS=61252
  - CONT1219_GUARDED_GROUP 0 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=true PASS
- cont1222_mixed_inverse_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 1.36s; WALL=1.36 CPU=1.19 RSS=63896
  - CONT1222_MIXED_INVERSE_GROUP mode=0 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=0 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=0 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=1 lease=Some(false) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=1 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=1 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=1 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=2 lease=Some(false) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=2 lease=Some(false) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_CREDIT mode=2 lease=Some(true) coordinates=18 bytes=2371 work=160
  - CONT1222_MIXED_INVERSE_GROUP mode=2 lease=Some(true) returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
- cont1222_mixed_inverse_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.17s; WALL=0.17 CPU=0.11 RSS=61268
  - CONT1222_MIXED_INVERSE_GROUP mode=1 lease=None returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
  - CONT1222_MIXED_INVERSE_GROUP mode=2 lease=None returning_field=true exact_duplicate_identity=true private_model_inverse=true cold_retry=true PASS
- cont671_ exit 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 471 filtered out; finished in 0.10s; WALL=0.10 CPU=0.03 RSS=58952
- cont672_ exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 473 filtered out; finished in 0.09s; WALL=0.09 CPU=0.06 RSS=56412
- cont678_historical exit 0 — test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 467 filtered out; finished in 0.38s; WALL=0.39 CPU=0.15 RSS=60180
- cont679_historical exit 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 471 filtered out; finished in 0.16s; WALL=0.15 CPU=0.07 RSS=58684
- cont680_historical exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 469 filtered out; finished in 0.47s; WALL=0.47 CPU=0.23 RSS=58900
- durability-build (lib test; --skip replication for execution): exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 13s
- durability-tests (lib test; --skip replication for execution): exit 101 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 719 filtered out; finished in 0.86s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 719 filtered out; finished in 5.39s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 719 filtered out; finished in 1.79s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 719 filtered out; finished in 5.34s; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 719 filtered out; finished in 1.73s; failures:; failures:; test result: FAILED. 652 passed; 3 failed; 5 ignored; 0 measured; 60 filtered out; finished in 881.53s

## Baseline comparison and test-only D corrections

The extended C durability run (`--skip replication`) completed with 652 passed, 3 failed, 5 ignored, 60 filtered out (exit 101). Recompiled the untouched CONT1221 C input in a separate target and reproduced all three failures at the same assertions. No change to the tested codec or history format occurred in CONT1222. D corrects only the test expectations in metadata/tests.rs and store/tests.rs: the ungrouped/unguarded retry prefix is now explicitly checked as [0,0,intent-tag]; the historical frame assertion now requires the current CPH2 tag rather than obsolete CPH1. The original round-trip, fail-closed, 70-checkpoint, compaction and cold reopen assertions remain. No production or acceptance limit change. The full durability suite was not rerun on D; the affected metadata and wide-history filters were rerun.

- baseline-build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 14s
- baseline-cont623_migration_client_intent_checkpoint_version_and_fail_closed_legacy: exit 101 — thread 'metadata::tests::cont623_migration_client_intent_checkpoint_version_and_fail_closed_legacy' (97151) panicked at crates/kernel-durability/src/metadata/tests.rs:689:5:; assertion `left == right` failed: new canonical migration checkpoint tag; left: 0; right: 7; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 719 filtered out; finished in 0.00s
- baseline-cont805_relation_retention_is_canonical_wal_and_retry_identity: exit 101 — thread 'metadata::tests::cont805_relation_retention_is_canonical_wal_and_retry_identity' (97153) panicked at crates/kernel-durability/src/metadata/tests.rs:1137:9:; assertion `left == right` failed; left: 0; right: 8; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 719 filtered out; finished in 0.00s
- baseline-cont690_wide_early_source_survives_70_checkpoints_and_cold_reopen: exit 101 — thread 'store::tests::cont690_wide_early_source_survives_70_checkpoints_and_cold_reopen' (97155) panicked at crates/kernel-durability/src/store/tests.rs:14644:5:; assertion `left == right` failed; left: 0; right: 1; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 719 filtered out; finished in 0.82s
- durability-d-build: exit 0 — Finished `test` profile [unoptimized] target(s) in 39.20s
- durability-d-metadata__tests__: exit 0 — test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 691 filtered out; finished in 0.44s
- durability-d-cont690_wide_early_source: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 718 filtered out; finished in 0.65s

Cgroup memory.events at cutoff:
```
low 0
high 0
max 74077
oom 0
oom_kill 0
oom_group_kill 0
```
