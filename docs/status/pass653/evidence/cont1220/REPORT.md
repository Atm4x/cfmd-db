# CONT1220 — projected Anti support and exact FIFO debt

Canonical input CONT1219 B; final candidate D (final source includes both demand cuts and physical acceptance). First observed UTC 2026-12-01T17:24:21+00:00, evidence cutoff 2026-12-01T17:43:00.967506+00:00, elapsed 0:18:39.967506. Packaging excluded. All 5215 input manifest entries verified before editing. Rust 1.100.0 offline locked, check -j2, test -j1, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0; 4 GiB cgroup. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Required #14 cutover

AntiJoin single-consumer right demand compiles an eligible join tree directly into existing projected quotient messages on the exact right typed key, instead of materializing intermediate occurrences. The support request propagates across Bag Union and cardinality-preserving Bag project/pass. The private key projection is not a new public Query operator. Union support uses exact canonical key equality; the Anti blocker retains the original ordered left occurrences. Existing normal right owners are retained for shapes outside this cut. Shared boundaries are not rewritten when the right node has multiple users. Independently fresh cold contraction supports the same demand, including canonical certificate evaluation.

Bag Difference cannot use quotient: FIFO cancellation depends on exact right mass for each canonical full-row key. An eligible single-consumer right join tree now exports changed debt keys rather than expanded right occurrences. Existing projected message owner retains ExactNatural class masses; no i64 Count result, no duplicate right-row authority. The blocker obtains debt using allocation-free monotone seek into the exact closed root, and narrows only at the finite left cutoff (usize::MAX suffices for larger debt). Signed changes read pinned old/new debt states and charge touched keys. The ordinary blocker uses the same cutoff logic. Independently fresh cold evaluation contracts exact natural masses and subtracts one per left occurrence in FIFO order. Zero-column rows and case-folded canonical keys tested. No new SQL route, alternate executor, relaxed guard, raised factor limit, old reader or duplicate physical owner.

The debt output is not general left-demand intersection: it can still build all projected right classes; excessive projected support can legitimately exceed current budgets. Direct eligible right join trees only (including previously absorbed filters/projects); arbitrary composed right Union/Difference/Anti/Rank and shared forest not covered by this debt cut. Anti support propagation covers Bag Union but not arbitrary right structural expressions. Existing ordinary occurrence paths remain for unsupported shapes. This is not a universal nonmaterialization claim. Operation-local BTreeMap and ExactNatural allocations include Global; cumulative scratch and end-to-end touched-work bound remain open. No #15 production change.

## Independent finite and N4096 evidence

- Anti/Union: 2016 finite/signed comparisons, exact ordered raw left output and independent cold result; canonical certificate output checked against its own ordered canonical left input. N4096 three aliases, 68,719,476,736 logical combinations; bootstrap work 57,426; remove nonlast gate 23 work/no change; remove last union witness 21 work/resurrect two duplicates; pinned old state unchanged.
- FIFO debt: 1344 finite/signed comparisons including zero-column rows, mixed edits and duplicate FIFO order. N4096 six aliases, exact right mass 2^72=4,722,366,482,869,645,213,696; two graphs bootstrap work 221,599; edit work [98,98,14,102] total across both outputs. Independent cold output and pinned old root checked.
- Physical test: actual MigrationRelationRewrite::Query for Anti (right Bag Union of huge gated tree and other witness) and Difference (projected huge gated tree), N4096, main mass 4095^6=4,715,453,174,592,516,890,625. Two edits and three rolling attempts per profile. Pinned old source, exact target on each attempt, cold reopen, checkpoint, compaction and second cold reopen. Logical work counters are not instruction, heap or end-to-end time bounds.

## Source files

- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- `crates/kernel-query/src/differential_program/tree_group1216.rs`
- `crates/kernel-query/src/parts/relational_tests.rs`
- `crates/kernel-query/src/rel_eval.rs`
- `crates/kernel-query/src/rel_eval_group1216.rs`

## Build and verification scope

Full kernel-plan --tests check of Anti-only A and final D (all new tests present); scoped final lib test build removes only unrelated #[test] registrations temporarily, retains helpers and selected acceptance assertions. Original complete test_parts restored and compared byte-for-byte (empty diff). Full kernel-query test binary used, no full workspace suite. All intermediate failures retained below.
- A Anti-only full check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 48.46s
- A new test compile: exit 101 — error[E0277]: the trait bound `kernel_model::Value: std::cmp::Ord` is not satisfied
- B new test oracle: exit 101 — Finished `test` profile [unoptimized] target(s) in 24.94s; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 412 filtered out; finished in 0.04s
- C intermediate debt check: exit 101 — error[E0277]: a value of type `Vec<(usize, CanonicalEqKey), NativeAllocation>` cannot be built from an iterator over elements of type `(usize, CanonicalEqKey)`
- D final local oracle: exit 0 — Finished `test` profile [unoptimized] target(s) in 26.60s; CONT1220_ANTI_SUPPORT finite_signed=2016 logical_mass=68719476736 bootstrap=57426 nonlast_gate_remove=23 last_union_witness_remove=21 PASS; CONT1220_PROJECTED_DEBT finite_signed=1344 logical_mass=4722366482869645213696 bootstrap=221599 edits=[98, 98, 14, 102] PASS; test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 29.91s
- D full kernel-query suite: exit 0 — test result: ok. 393 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 45.31s
- D full harness check: exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 50.61s
- D scoped test build: exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 54s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:54.95; Maximum resident set size (kbytes): 3015148

Intermediate failure details: A new test attempted to use Value as Ord (E0277); fixed by extracting typed i64. B new certificate oracle incorrectly assumed ordinary first-occurrence order for distinct canonical keys. Existing distinct_rows_with_canonical_keys sorts canonical keys whereas ordinary distinct_rows preserves first occurrence; corrected certificate expectation to filter the independently obtained left certificate in its existing order. Ordinary raw-order oracle remains unchanged. This preexisting ordering distinction is not repaired or certified equivalent by this cut. C attempted collect into allocator-aware Vec lacking FromIterator (E0277), replaced with allocation-free exact monotone seek. Final local and full suite exits above.

## Exact integration test ledger — D

- cont1136_rank_crash_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 20.66s; WALL=20.66 CPU=19.85 RSS=66232
  - CONT1137_RANK_CRASH kind=0 mode=0 point=extent_reserved PASS
  - CONT1137_RANK_CRASH kind=0 mode=0 point=extent_staged PASS
  - CONT1137_RANK_CRASH kind=0 mode=0 point=before_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=0 point=after_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=0 point=after_commit PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=extent_reserved PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=extent_staged PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=before_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=after_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=1 point=after_commit PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=extent_reserved PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=extent_staged PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=before_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=after_prepare PASS
  - CONT1137_RANK_CRASH kind=0 mode=2 point=after_commit PASS
- cont1171_reduction_migration_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 75.52s; WALL=75.52 CPU=74.35 RSS=79772
  - CONT1171_REDUCTION mode=0 roots=32 attempts=3 PASS
  - CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS
  - CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS
- cont1172_compound_rank_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 20.26s; WALL=20.26 CPU=20.00 RSS=103600
  - CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=812.892 commit_ms=3460.340 native_requested=19072144 PASS
- cont1179_shared_rank_runtime_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 11.62s; WALL=11.62 CPU=11.40 RSS=105376
  - CONT1180_PHASE build 0.000s
  - CONT1180_PHASE initial_stats 1.021s
  - CONT1180_PHASE initial_group 1.029s
  - CONT1180_PHASE create 1.029s
  - CONT1180_PHASE checkpoint 1.257s
  - CONT1180_PHASE authority 1.824s
  - CONT1180_PHASE issue 1.880s
  - CONT1180_PHASE commit 3.410s
  - CONT1180_PHASE signed_mass 4.720s
  - CONT1180_PHASE range_address 4.720s
  - CONT1180_PHASE pinned_stats 4.752s
  - CONT1180_PHASE current_stats 4.758s
  - CONT1180_PHASE cold_open 4.775s
  - CONT1180_PHASE cold_verify 8.309s
  - CONT1180_PHASE cold_checkpoint 8.321s
  - CONT1180_PHASE compact 9.614s
  - CONT1180_PHASE reopen 9.623s
  - CONT1180_PHASE reopen_verify 11.569s
  - CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=1020.799 commit_ms=1310.053 native_requested=25346488 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- cont1213_exact_group_retry_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 0.16s; WALL=0.16 CPU=0.09 RSS=61524
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 0, write_successes: 0, write_requested_bytes: 0, write_completed_bytes: 0, sync_all_calls: 1, sync_all_successes: 1, sync_all_elapsed_ns: 222169, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 17, staged_table_validation_bytes_h0012: 0, staged_section_validations_h0012: 0, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 866542, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
  - CONT1167_PUBLISH ReplayCutPublicationIoH0009 { write_calls: 3, write_successes: 3, write_requested_bytes: 8256, write_completed_bytes: 8256, sync_all_calls: 4, sync_all_successes: 4, sync_all_elapsed_ns: 2517379, sync_data_calls: 0, sync_data_successes: 0, sync_data_elapsed_ns: 0, metadata_pages_written: 0, metadata_pages_linked: 0, metadata_bytes_linked: 0, metadata_page_hash_bytes: 0, checkpoint_chunks_written: 0, manifest_hash_read_calls: 0, manifest_hash_read_bytes: 0, single_file_generation_bytes: 0, single_file_stored_section_bytes: 0, staged_file_validations_h0012: 0, staged_table_validation_bytes_h0012: 320, staged_section_validations_h0012: 3, physical_digest_passes1167: 0, causal_validation_passes1167: 0, replay_image_commitment_passes1167: 0, replay_image_payload_bytes1167: 0, verified_payload_checks1167: 1 }
  - CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
- cont1216_tree_group_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 33.40s; WALL=33.40 CPU=33.04 RSS=104252
  - CONT1216_TREE_GROUP_EDIT mode=0 attempt=0 coordinates=49 bytes=3828 work=281
  - CONT1216_TREE_GROUP_EDIT mode=0 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=0 n=4096 mass=34334580735 groups=8 attempts=3 ms=13291.935 PASS
  - CONT1216_TREE_GROUP_EDIT mode=1 attempt=0 coordinates=49 bytes=3828 work=281
  - CONT1216_TREE_GROUP_EDIT mode=1 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=1 n=4096 mass=34334580735 groups=8 attempts=3 ms=7645.539 PASS
  - CONT1216_TREE_GROUP_EDIT mode=2 attempt=0 coordinates=49 bytes=3828 work=281
  - CONT1216_TREE_GROUP_EDIT mode=2 attempt=1 coordinates=54 bytes=4456 work=328
  - CONT1216_TREE_GROUP_ROLLING mode=2 n=4096 mass=34334580735 groups=8 attempts=3 ms=9657.557 PASS
- cont1217_tree_quotient_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 38.89s; WALL=38.89 CPU=38.46 RSS=119012
  - CONT1217_TREE_QUOTIENT_EDIT mode=0 attempt=0 coordinates=1 bytes=372 work=123
  - CONT1217_TREE_QUOTIENT_EDIT mode=0 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=0 n=4096 mass=34334580735 groups=8 attempts=3 ms=14871.805 PASS
  - CONT1217_TREE_QUOTIENT_EDIT mode=1 attempt=0 coordinates=1 bytes=372 work=123
  - CONT1217_TREE_QUOTIENT_EDIT mode=1 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=1 n=4096 mass=34334580735 groups=8 attempts=3 ms=9628.503 PASS
  - CONT1217_TREE_QUOTIENT_EDIT mode=2 attempt=0 coordinates=1 bytes=372 work=123
  - CONT1217_TREE_QUOTIENT_EDIT mode=2 attempt=1 coordinates=38 bytes=2922 work=248
  - CONT1217_TREE_QUOTIENT_ROLLING mode=2 n=4096 mass=34334580735 groups=8 attempts=3 ms=11679.545 PASS
- cont1218_conditioned_tree_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 34.32s; WALL=34.32 CPU=33.90 RSS=118132
  - CONT1218_CONDITIONED_TREE_EDIT mode=0 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=0 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=13854.151 PASS
  - CONT1218_CONDITIONED_TREE_EDIT mode=1 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=1 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=7594.003 PASS
  - CONT1218_CONDITIONED_TREE_EDIT mode=2 attempt=0 coordinates=29 bytes=2204 work=349
  - CONT1218_CONDITIONED_TREE_EDIT mode=2 attempt=1 coordinates=54 bytes=4130 work=933
  - CONT1218_CONDITIONED_TREE_ROLLING mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=10275.772 PASS
- cont1219_guarded_group_lease_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 0.80s; WALL=0.80 CPU=0.58 RSS=62388
  - CONT1219_GUARDED_CREDIT 0 Some(false) prefixed=false (256, 4096, 8388608, 1048576) (253, 4075, 8385640, 1047594)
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
- cont1219_guarded_group_storage_matrix exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 0.31s; WALL=0.31 CPU=0.19 RSS=60208
  - CONT1219_GUARDED_GROUP 0 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 0 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 1 None prefixed=true PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=false PASS
  - CONT1219_GUARDED_GROUP 2 None prefixed=true PASS
- cont1220_blocker_tree_rolling_n4096 exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 24.09s; WALL=24.10 CPU=23.68 RSS=103492
  - CONT1220_BLOCKER_EDIT mode=0 attempt=0 coordinates=9 bytes=873 work=97
  - CONT1220_BLOCKER_EDIT mode=0 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING mode=0 n=4096 mass=4715453174592516890625 attempts=3 ms=10268.284 PASS
  - CONT1220_BLOCKER_EDIT mode=1 attempt=0 coordinates=9 bytes=873 work=97
  - CONT1220_BLOCKER_EDIT mode=1 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING mode=1 n=4096 mass=4715453174592516890625 attempts=3 ms=5361.439 PASS
  - CONT1220_BLOCKER_EDIT mode=2 attempt=0 coordinates=9 bytes=873 work=97
  - CONT1220_BLOCKER_EDIT mode=2 attempt=1 coordinates=14 bytes=1263 work=93
  - CONT1220_BLOCKER_ROLLING mode=2 n=4096 mass=4715453174592516890625 attempts=3 ms=6517.675 PASS

Cgroup memory.events at cutoff:
```
low 0
high 0
max 62769
oom 0
oom_kill 0
oom_group_kill 0
```
