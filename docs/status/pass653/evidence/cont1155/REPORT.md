# CONT1155 — I/H Closure: Scratch Admission and Head Observation Crash/Retry
Canonical V4; Rust 1.100.0 offline locked. Initial inspection approximately 2026-11-29T20:23:24+00:00; recorded edit start 2026-11-29T20:28:27+00:00; package start 2026-11-29T20:42:09.348860+00:00 (1125s from initial inspection; 822s from recorded edits). PASS653 6/7, ZDM 13/17, I local 11/13, H 5/10 unchanged. H10 scoped detail advances 10/14 -> 11/14 (H10l).

## H10l — active scratch debt admission and maintenance
The existing CFNA reservation ledger is the only scratch owner. Fresh nonempty checkpoint stage reservation checks current generation count (<64) and prior reserved bytes (<=256 MiB), plus checked addition. Reject before append; zero-length internal stages do not consume this budget. Exact reusable tail bypasses fresh reservation. The 256 MiB is a prior-debt threshold, not the total cap: one legal new stage can exceed it, up to the existing MAX_CHECKPOINT_STAGE_H0011 (16 TiB + 4096). These are engineering defaults, not configured user requirements; no extra owner or on-disk format change. Existing over-budget journals under the former behavior are not promised readable; no compatibility shim. Native journal replay uses the same admission contract. H10m progress under continuous competing writers, H10k residual writer validation/capture/reclamation, H10n end-to-end work bound remain open.
- Lower WAL oracle 4/4 (both SingleFile profiles, byte and count debt): exact tail reuse at exhaustion, no new WAL append on rejection, cold reopen preserves debt. Byte threshold cases record 268443403 / 268443369 bytes. Count cases reach 64 reservations.
- End-to-end native proof-bearing replay cut 2/2 profiles: 64 actual losing stage attempts, each interleaved with legal finite writer, exact coordinate oracle. Reject fresh attempt with unchanged WAL, cold reopen preserves debt, ordinary writer remains available. Checkpoint rotation + compaction permit new certified release. 66 committed intents independently replay/verify, exact retries. Plain: 2091376 reserved bytes, file 2208263 -> 114752 bytes; encrypted: 2084848 reserved bytes, file 2208331 -> 114752 bytes. This is a bounded small fixture, not N4096 or proof of wall-clock pause. V4 complete combined two-profile test 9.28s.
- CONT723 mode16 old test corrected to already-active CONT1042 Forget contract (forward replay witness retained; no permanent inverse preimage). Missing RowLocal witness still rejected and UntilRevision/Epoch remain negative. No change to production Forget behavior. V4 CONT723 and CONT1042 selected regression (CONT1042 V2 only) pass. Prior suite baseline red is not hidden by disabling a test.

## I — head observation crash/retry certification
Existing production retry and admission are reused, not changed for this matrix. One common crash/retry oracle reuses the I0019 quotient/composite fixtures. Independent original fixture rebuild supplies original scalar/joint/relational guard, source revision, raw values and expected B1 handles. Child crashes via real SIGKILL before PREPARE, after PREPARE, after COMMIT while Building/Staged. Cold recovery checks old/new state, exact retry through public guarded commit, original scalar/joint/query receipt and independently restored capsule, B1 order of unchanged handles, exactly one matching causal effect, duplicate AlreadyCommitted, changed digest conflict and second cold reopen. No proof of resurrection of process-local lease or arbitrary original stale formation. Field transformation parity follows original I0019 nonrecursive fixtures; both transformed and identity for recursive equality. Each case one SIGKILL.
- ExactF64Sum 54/54 (3 forms × 3 storage × 2 lease × 3 boundaries).
- Other nonproduct 162/162 (9 shapes × 3 storage × 2 lease × 3 boundaries).
- Composite and recursive equality 198/198 (7 nonrecursive shapes with existing parity + 2 recursive shapes with both transformations × 3 storage × 2 lease × 3 boundaries).
- Total 414/414 on V4. I0019 regressions 8 PASS / 2 ignored; recursive prefix matrix 36/36. Original stale guarded/mixed/cascade retry, proof-owner admission, recursive key ordering/deep prefixes, full group/signed/epoch/credit matrices remain open. No I coarse or local promotion.

## Verification
Workspace check all targets and both test compilations pass. Historical kernel-plan filter: exit 0; test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1464 filtered out; finished in 21.73s. Full kernel-durability suite: exit 124; 413 completed PASS lines; no final suite summary; no FAIL lines observed in captured log. A timed-out/incomplete suite is not a green suite. Exact exit logs in RAW EVIDENCE; V1 empty filter cont719 not counted. No full workspace test run. No new SQLite N4096 comparison or universal allocation/latency claim.

## Closure control
`CLOSURE_TRACKER.md` is standalone and embedded in source and linked at top of NEXT_AGENT. Retains all original I local/coarse and H01–H10, H06/H09/H10 details. Priority is now I product proof owners and original stale guarded retry, H06e/f + historical mixed Γ, then H05/H09, group and final integrated H08/H10. Only Q prerequisites that directly close I/H should interrupt this queue. Preserve original acceptance and report exact evidence every CONT. Full criteria cannot be estimated by 11/13 or 5/10 counts.

## Changed source paths
- crates/kernel-durability/src/native_causal_journal.rs
- crates/kernel-durability/src/store/replay_cut_h0001.rs
- crates/kernel-durability/src/tests.rs
- crates/kernel-plan/src/test_parts/parallel_history_h0001.rs
- crates/kernel-plan/src/test_parts/parallel_ingress_i0019.rs

## Recorded exits
- build-durability-v4: 0
- build-durability: 0
- build-plan-v3: 0
- build-plan-v4: 0
- build-plan: 0
- check-v4: 0
- v1-cont1155_checkpoint_scratch_budget_cold_and_tail: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.13s
- v1-cont719: 0 — test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 717 filtered out; finished in 0.00s
- v1-cont723_joint_query_rowlocal: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.00s
- v1-cont958_atomic_native_group: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.00s
- v1-cont964_volatile_atomic_group: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.00s
- v1-parallel_history_h0012_orphan_reservation: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.01s
- v2-cont1042_forgotten_inverse_complement: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1487 filtered out; finished in 0.15s
- v2-cont1155_replay_scratch_budget_rotation_maintenance: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1487 filtered out; finished in 10.38s
- v2-parallel_history_h0011_single_file_staged_extent_conflicts: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1487 filtered out; finished in 0.22s
- v3-cont1155_exact_sum_crash_retry_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1489 filtered out; finished in 3.58s
- v3-cont1155_replay_scratch_budget_rotation_maintenance: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1489 filtered out; finished in 9.76s
- v3-ingress_i0019_exact_sum_rolling_lease1149: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1489 filtered out; finished in 3.90s
- v3-ingress_i0019_quotient_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1489 filtered out; finished in 8.74s
- v4-cont1150_recursive_prefix_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1491 filtered out; finished in 2.64s
- v4-cont1155_checkpoint_scratch_budget_cold_and_tail: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.13s
- v4-cont1155_composite_crash_retry_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1491 filtered out; finished in 13.67s
- v4-cont1155_exact_sum_crash_retry_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1491 filtered out; finished in 3.56s
- v4-cont1155_nonproduct_crash_retry_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1491 filtered out; finished in 9.68s
- v4-cont1155_replay_scratch_budget_rotation_maintenance: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1491 filtered out; finished in 9.28s
- v4-cont723_joint_query_rowlocal: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.00s
- v4-cont958_atomic_native_group: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.00s
- v4-cont964_volatile_atomic_group: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.00s
- v4-durability-suite: 124
- v4-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1482 filtered out; finished in 12.21s
- v4-parallel_history_: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1464 filtered out; finished in 21.73s
- v4-parallel_history_h0012_orphan_reservation: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.01s
