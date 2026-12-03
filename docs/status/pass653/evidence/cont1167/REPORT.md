# CONT1167 — Exact verified replay publication witness (H10k)

Canonical V3; input CONT1166 V4 SHA256 manifest verified. Rust 1.100.0 offline locked jobs 2; test debug=0/codegen units=256/incremental=0. Recorded edit start UTC 2026-11-30T01:39:41+00:00, pre-packaging UTC 2026-11-30T01:53:58.853157+00:00, elapsed since recorded edit start 0:14:17.853157. Investigation preceded edit start. PASS653 6/7; ZDM 13/17; I 11/13 local, 2/10 strict; H 5/10; H06 5/6; H09 7/8; H10 11/14. No broad gate promotion.

## Active producer/owner and scope

H10k scoped improvement: exact private process-local VerifiedReplayPayload1167 owns an Arc of the independently replayed immutable candidate and the already computed proof; the existing prepared encoding plan requires this binding. Directory and SingleFile publishers check exact candidate identity and live store/WAL/ledger/retry/registry epoch before reusing validated proof, rather than repeating physical validation, causal coverage or image commitment under the publication lock. Existing ordinary/unprepared paths retain original checks. No on-disk change, no second persistent owner. Independent source/Physical/causal checks and staged file/section validation are retained. A codec-only test fixture cannot supply publication authority. No broad H10k promotion.

The independently replayed candidate matches the source's exact physical and causal image, context, state, seam and ledger. `prepare_publication_h0009` still validates the source and physical image outside the writer lock. Witness construction is private to the verified replay path. Head/source/physical/causal identity checked at publication; equal-content detached candidate objects rejected. Live semantic registry check uses the existing immutable validation epoch (a new separately constructed equal registry may conservatively reject). Candidate and plan are process-local; the canonical durable format and cold authority checks do not change. Prepared metadata encoding retains its existing immutable record; no new persisted historical payload. This is not universal proof of constant lock work.

Measured counters cover the store `publish_verified_replay_cut` scope, NOT initial runtime capture, writer lock acquisition or the entire locked phase. `physical_digest_passes1167` counts calls (not bytes actually hashed; native physical digest can use commitments). `replay_image_payload_bytes1167` counts bytes visited by replay image commitment. The unchanged pre-edit code performed repeat physical validation, causal coverage validation and target image commitment on the prepared path; no controlled before/after timing experiment. The N4096 test measures total forced verified cut call including off-lock work, test fixture binding checks and IO, not a pause guarantee. Runtime N4096: two initial Bag relations of 4096 rows, one source insertion, final 8,390,656 logical occurrences and all 8193 exact stable handles/row values, cold open and empty retained WAL after cut and compaction. No materialized Join enumeration.

## Open H10k/m/n and other criteria

Initial `checkpoint_rowless_inner697` still emits Physical frames, re-bases Carrier lineage, builds artifact recipes/cores and causal output under the writer guard. Stage validation still visits every staged directory file or section table; residual semantic/spec/recipe/core comparison, COW release/deallocation, namespace checks, sync/OS assumptions and progress during continuing writer commits remain. Full CPH1 payload not changed. I-group, mixed/object/inverse, arbitrary rewrite and integrated crash matrix open. Full workspace test suite and SQLite benchmark not run. Allocator-aware plan counters retained, no new comprehensive allocator/RSS measurement. V1 first large filter matched zero tests because source was appended after the build started; V2 includes actual N4096 test. V1/V2 production equivalent. Initial all-target check failed because the pre-existing serializer parity fixture used the old constructor; V3 adds a test-only unbound encoding constructor, rejects it as a publication witness, and preserves the same verified production path. Codec test: exit 0. Scope of regression exits is recorded below.

## ZDM map, unchanged original diagnostic checklist

## Diagnostic scenarios (not a new normative gate)
[x] Old immutable snapshot reads
[x] Concurrent source writes during target preparation
[x] Exact RowLocal causal catch-up (including chained nonmonotone scope, three profiles)
[x] Atomic Physical/B1 publication
[x] Positive-credit admission (scalar nonlinear incl fixed-width + Text Query, grouped Count/Join; no materializations)
[x] Exhausted credit parks FIFO writer without losing ticket (ordinary and exact coordinate fanout + Text byte fanout, nonlinear native chunk span)
[x] 1/4/16 writers (prior nonlinear + public integration)
[x] Concurrent migrations (prior verified scope; nonlinear-specific full race still open)
[x] Idempotent txid
[x] Stable-handle lineage / ABA
[x] Cold reopen three storage profiles
[x] Relation-only incremental model rules
[x] Incremental Γ I64 AntiJoin/Count
[ ] Arbitrary Query rewrite (factorized global/keyed Count/Join, Bag Project absorption, restricted source-derived variable-value graph lease (Text, HistoricalEntityId, nested Seq verified), chained nonmonotone unary/RowLocal; live refs/recursive types, general compound and other huge intermediate classes remain; typed scalar historical postings checked on nested Seq Union)
[ ] Mixed/object/inverse/group commit under rolling positive-credit lease
[ ] Complete crash recertification of new lease (selective parked matrix see CONT1108 actual report; rolling-refund crash matrix 18/18 (new); whole-chain/uncertain source COMMIT remain)
[ ] Proven bounded writer pause (exact staged-prefix debt, net placement windows and measured closure/holder times, native residual pack/encoder ceilings plus pre-PREPARE unique nonlinear target page span; initial encrypted stage parks writer 4.845s in hostile debug fixture; not universal bound)
13/17 diagnostic; PASS653 6/7 unchanged.


Working dependency map: Q general composition -> #14; I mixed/object/inverse + native group prefix commit -> #15; Q/I/H combined recertification -> #16; H10k/m/n + I-credit -> #17. Current branch H10k (H06f from CONT1164–1166 remains open, not the sole ZDM blocker). First next cutover: I-group (ZDM #15), native streaming atomic group COMMIT with exact prefix credit, atomic durable commit/abort, rejection and uncertainty, original formation and recovery. Follow with Q general typed relational Set/Group/Aggregate/hidden-key and crossing composition (#14), mixed/object/cascade/inverse and general prefixes/epochs (#15), combined crash recertification (#16) and H10k/m/n + I-credit (#17). Alternate actual blocker closure; do not endlessly expand scoped H06f or H10 microcases. H06f remains partial; full CPH1 must remain unless a replacement supports all non-Query replay obligations. H05/H08/H09 residuals remain binding.

## Exact completed exits
- build1: exit 0
- build2: exit 0
- build3: exit 0
- check1: exit 0
- checkall: exit 101 — error[E0061]: this function takes 2 arguments but 1 argument was supplied
- checkall3: exit 0
- v1-cont1163_: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 7.41s
- v1-cont1164_: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1550 filtered out; finished in 19.62s
- v1-cont1165_: exit 0 — test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1543 filtered out; finished in 26.38s
- v1-cont1166_product_recut: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1550 filtered out; finished in 29.57s
- v1-cont1167_verified_replay_large_publish: exit 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1555 filtered out; finished in 0.00s
- v1-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1545 filtered out; finished in 28.31s
- v1-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1527 filtered out; finished in 37.55s
- v1-parallel_history_h0001_directory_replay_cut: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1554 filtered out; finished in 0.57s
- v2-cont1126_large_active_join: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1555 filtered out; finished in 1.84s
- v2-cont1167_verified_replay_large_publish: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1555 filtered out; finished in 6.06s
- v2-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1528 filtered out; finished in 36.81s
- v3-codec: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 717 filtered out; finished in 0.19s
- v3-cont1167_verified_replay_large_publish: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1555 filtered out; finished in 6.20s
- v3-parallel_history_h0001_: exit 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 0.97s
- v3-parallel_history_h0005_: exit 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1553 filtered out; finished in 1.20s

Only completed nonempty filters count. V1 `cont1167_verified_replay_large_publish` is explicitly not a pass. Historical regression V1/V2 28/28 each; V3 targeted regression. Older crash worker tests that return without environment are not individual crash cases. See matrix outputs in current and inherited evidence.

## Final N4096 evidence
```text
test tests::cont1167_verified_replay_large_publish ... H0005_REPLAY_WORK ReplayCutWorkH0005 { archived_commits: 0, active_commits: 1, archive_frame_bytes_hashed: 0, active_wal_region_bytes: 549, native_replay_passes: 1, wal_read_bytes_h0006: 1647, wal_read_calls_h0006: 4, single_file_section_read_bytes_h0006: 0, single_file_section_read_calls_h0006: 0, retry_entries_examined_h0008: 1, retry_effects_sealed_h0008: 1, metadata_logical_bytes_h0009: 760422, metadata_plan_owned_bytes_h0009: 853, metadata_plan_segments_h0009: 7, single_file_checkpoint_preflight_bytes_h0009: 0, directory_staged_files_h0010: 18, single_file_staged_bytes_h0011: 0, single_file_reused_stage_h0012: false, scratch_before_h0012: ReplayCutScratchDebtH0012 { active_reservations: 0, active_reserved_bytes: 0, reusable_tail_bytes: 0 }, scratch_after_h0012: ReplayCutScratchDebtH0012 { active_reservations: 0, active_reserved_bytes: 0, reusable_tail_bytes: 0 } }
CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 0, write_successes: 0, write_requested_bytes: 0, write_completed_bytes: 0, sync_all_calls: 1, sync_all_successes: 1, sync_all_elapsed_ns: 254003, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 18, staged_table_validation_bytes_h0012: 0, staged_section_validations_h0012: 0, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
CONT1167_N4096 mode=0 mass=8390656 cut_ms=676.409 exact_B1=8193 PASS
H0005_REPLAY_WORK ReplayCutWorkH0005 { archived_commits: 0, active_commits: 1, archive_frame_bytes_hashed: 0, active_wal_region_bytes: 549, native_replay_passes: 1, wal_read_bytes_h0006: 1647, wal_read_calls_h0006: 4, single_file_section_read_bytes_h0006: 1064908, single_file_section_read_calls_h0006: 29, retry_entries_examined_h0008: 1, retry_effects_sealed_h0008: 1, metadata_logical_bytes_h0009: 760422, metadata_plan_owned_bytes_h0009: 853, metadata_plan_segments_h0009: 7, single_file_checkpoint_preflight_bytes_h0009: 344430, directory_staged_files_h0010: 0, single_file_staged_bytes_h0011: 1122304, single_file_reused_stage_h0012: false, scratch_before_h0012: ReplayCutScratchDebtH0012 { active_reservations: 0, active_reserved_bytes: 0, reusable_tail_bytes: 0 }, scratch_after_h0012: ReplayCutScratchDebtH0012 { active_reservations: 1, active_reserved_bytes: 1125798, reusable_tail_bytes: 0 } }
CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 636351, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
CONT1167_N4096 mode=1 mass=8390656 cut_ms=627.638 exact_B1=8193 PASS
H0005_REPLAY_WORK ReplayCutWorkH0005 { archived_commits: 0, active_commits: 1, archive_frame_bytes_hashed: 0, active_wal_region_bytes: 617, native_replay_passes: 1, wal_read_bytes_h0006: 1851, wal_read_calls_h0006: 4, single_file_section_read_bytes_h0006: 1065626, single_file_section_read_calls_h0006: 32, retry_entries_examined_h0008: 1, retry_effects_sealed_h0008: 1, metadata_logical_bytes_h0009: 760422, metadata_plan_owned_bytes_h0009: 853, metadata_plan_segments_h0009: 7, single_file_checkpoint_preflight_bytes_h0009: 344430, directory_staged_files_h0010: 0, single_file_staged_bytes_h0011: 1122304, single_file_reused_stage_h0012: false, scratch_before_h0012: ReplayCutScratchDebtH0012 { active_reservations: 0, active_reserved_bytes: 0, reusable_tail_bytes: 0 }, scratch_after_h0012: ReplayCutScratchDebtH0012 { active_reservations: 1, active_reserved_bytes: 1125696, reusable_tail_bytes: 0 } }
CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 849403, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
CONT1167_N4096 mode=2 mass=8390656 cut_ms=950.789 exact_B1=8193 PASS
```

## Locked publication counter census
- v1-parallel_history_: 149 logged successful publisher invocations; each asserted one exact witness check and zero physical digest/causal validation/replay image commitment calls and zero replay image payload bytes. Not a count of independent test cases.
- v2-parallel_history_: 149 logged successful publisher invocations; each asserted one exact witness check and zero physical digest/causal validation/replay image commitment calls and zero replay image payload bytes. Not a count of independent test cases.
- v3-parallel_history_h0001_: 6 logged successful publisher invocations; each asserted one exact witness check and zero physical digest/causal validation/replay image commitment calls and zero replay image payload bytes. Not a count of independent test cases.
- v3-parallel_history_h0005_: 6 logged successful publisher invocations; each asserted one exact witness check and zero physical digest/causal validation/replay image commitment calls and zero replay image payload bytes. Not a count of independent test cases.
- v3-cont1167_verified_replay_large_publish: 3 logged successful publisher invocations; each asserted one exact witness check and zero physical digest/causal validation/replay image commitment calls and zero replay image payload bytes. Not a count of independent test cases.

## Changed source paths
- crates/kernel-durability/src/descriptor/causal_checkpoint416.rs
- crates/kernel-durability/src/store/checkpoint_publication.rs
- crates/kernel-durability/src/store/metadata_storage.rs
- crates/kernel-durability/src/store/prepared_metadata_h0009.rs
- crates/kernel-durability/src/store/publication_io_h0009.rs
- crates/kernel-durability/src/store/replay_cut_h0001.rs
- crates/kernel-durability/src/store/single_file_backend.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/direct_join1126.rs
