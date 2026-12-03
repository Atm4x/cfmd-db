# CONT1236 — integrated source and migration crash recertification

Input canonical CONT1235 B; 5248 SHA-256 entries verified before first edit and again after the working container restarted. Rust 1.100.0 offline locked, full check -j2 / scoped test build -j1, cgroup 4 GiB, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. First observed UTC 2026-12-02T00:52:15Z. Candidate-specific results below. No new persistent owner, format, legacy/fallback path or raised cap.

## Required cut

The new Linux subprocess fixture reuses the actual CONT1214 mixed model/Bag context, Query Filter and Union rewrites and dependent Join/Count materialization, CONT1219 guarded group issuer, the canonical publication and existing killpoint hooks. Checks are not simulated crash states: the parent waits for a persisted fault marker, SIGKILLs the worker, reopens the actual store, reissues the exact group/migration, checks transaction identity, exact observation/complement/prerequisites, physical images, independent semantic oracle, checkpoint/compaction and cold reopen. Injected uncertain source COMMIT writes the durable group but loses ACK; worker checks error and serving-root fence before exiting. Three physical profiles, both Building and Staged, source group includes a model-only, relation-only and guarded mixed member. Negative guard rejection, credit/graph/debt rollback, retry without new charge and changed observation rejection are checked. Recovery sees all or none of the group; process-local lease is not reconstructed or mistaken for a refund.

A: full check exit 0 (51.33s), scoped test executable build exit 0 (2m24.83s, max RSS 3,193,224 KiB). Source group matrix exit 0, 30/30 PASS (5.50s). Migration matrix exit 101 (first Directory/Building extent_reserved did not reach hook): `PrepareDurability(Protocol { offset: 0, reason: "private migration revoked before synchronized target prefix" })`. Full A logs and temporary binary lost when the container restarted at ~01:04 UTC; these exact exit/result lines were observed before restart, not reconstructed as new test results. A was not accepted as a production candidate.

Root cause: read-only Watch cursor certification, coverage floor, paged original-source Watch, and causal receipt projection used the unsupported admission mode. The generic turn revokes a Building lease or closes a Staged one even though these operations never modify source authority. B switches these four reads to the existing audited compatible `lock_supported1098()` lane; store mutex, FIFO ticket, pinned-root check, lineage/proof validation and all write admission remain unchanged. No second lock/reader owner. The entire lineage certification and causal history projection can still be expensive under the store lock: NOT a universal writer-pause or scratch proof. B adds a second model source COMMIT after the first staged candidate so refund is real (the first attempt has no charged synchronized prefix to retire), triggers migration extent/publish on attempt 2 and refund on attempt 1. Watch/history is read live and credit checked before/after, exact effect list persisted as independent test evidence and compared against cold authority. The additional commit changes field 3 -> 4 without a Query row change. Original shared group oracle is parameterized only for this extra source revision, previous assertions unchanged.

## Remaining limits

#14 resource contract unchanged from CONT1235: aggregate source-aware preallocation for canonical keys, coefficient maps, limb products, recursive/cold scratch and Global, including resident variable-size values. No additional isolated Rank refinement. #17 group private preparation/replay and residual encoding still require a bounded actual writer turn. Live Watch certification and whole causal history projection use the same FIFO/store lock, their worst-case work remains part of that contract. Integrated fixture is small: no extent_partial, separate stage_failure/parking or huge factorized Query path in this test. Original acceptance still controls gate promotion; no new speculative grammar or cross product. Full workspace suite and N4096 SQLite comparison not performed.

## B and C acceptance

B reproduced the source matrix 30/30 and passed the first five Directory/Building migration boundaries, including genuine prefix refund, but the after_prepare case failed on cold retry with `transaction retry key already belongs to prepared descriptor` (exit 101). Five earlier integration filters passed. The failure is a real missing lifecycle transition: native staged migration did not retire its own uncommitted recovered PREPARE.

C introduces the exact `retire_matching_recovered_migration1236` operation using existing `retire_recovered_prepare633` durable ABORT before pinning the new migration binding. Requires current source, exact adjacent target, same transaction epoch/key, exact program and complement, local non-group/non-adopted SchemaMigration descriptor and matching nonincremental physical transition. Existing recovered_abort_token requires one recovered alias, rejects live PREPARE, and existing ABORT rejects committed transaction. No arbitrary cancellation, no recovered commit token reused, no new protocol or publication owner. Freshly source-certified staged descriptor and original guards remain mandatory. Negative retry with changed complement on all six after_prepare cases rejects before abort and preserves original history; exact retry subsequently succeeds.

Final C: both integrated filters completed (30+42=72 scenarios), five earlier regression filters also exit 0. #16 original scoped functional diagnostic CLOSED on C (whole-chain and uncertainty remaining from CONT1113/CONT1108); final integrated matrix must be rerun after remaining #14/#17 production changes. No claim for all possible Query or crash schedules, or all H/I. Existing isolated prior partial extent, parked and stage failure evidence is not a new C run. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. #14 and #17 remain mandatory open.

Evidence cutoff UTC 2026-12-02T01:16:02.791460+00:00, elapsed 0:23:47.791460 (includes container restart and necessary third candidate; packaging excluded).

## Exact executable ledger

### Candidate B
- check: exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 56.78s
- build: exit 0; Finished `test` profile [unoptimized] target(s) in 2m 16s; Elapsed (wall clock) time (h:mm:ss or m:ss): 2:16.13; Maximum resident set size (kbytes): 3226892; Exit status: 0
- cont1214_mixed_group_lease_matrix: exit 0; CONT1214_MIXED_GROUP mode=0 lease=Some(false) PASS
  CONT1214_MIXED_GROUP mode=0 lease=Some(true) PASS
  CONT1214_MIXED_GROUP mode=1 lease=Some(false) PASS
  CONT1214_MIXED_GROUP mode=1 lease=Some(true) PASS
  CONT1214_MIXED_GROUP mode=2 lease=Some(false) PASS
  CONT1214_MIXED_GROUP mode=2 lease=Some(true) PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.45s
- cont1219_guarded_crash_matrix: exit 0; CONT1219_GUARDED_CRASH mode=0 point=before_write committed=false PASS
  CONT1219_GUARDED_CRASH mode=0 point=torn_body committed=false PASS
  CONT1219_GUARDED_CRASH mode=0 point=torn_root committed=false PASS
  CONT1219_GUARDED_CRASH mode=0 point=after_sync committed=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.01s
  CONT1219_GUARDED_CRASH mode=0 point=uncertain committed=true PASS
  CONT1219_GUARDED_CRASH mode=1 point=before_write committed=false PASS
  CONT1219_GUARDED_CRASH mode=1 point=torn_body committed=false PASS
  CONT1219_GUARDED_CRASH mode=1 point=torn_root committed=false PASS
  CONT1219_GUARDED_CRASH mode=1 point=after_sync committed=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.01s
  CONT1219_GUARDED_CRASH mode=1 point=uncertain committed=true PASS
  CONT1219_GUARDED_CRASH mode=2 point=before_write committed=false PASS
  CONT1219_GUARDED_CRASH mode=2 point=torn_body committed=false PASS
  CONT1219_GUARDED_CRASH mode=2 point=torn_root committed=false PASS
  CONT1219_GUARDED_CRASH mode=2 point=after_sync committed=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.01s
  CONT1219_GUARDED_CRASH mode=2 point=uncertain committed=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.68s
- cont1219_guarded_group_lease_matrix: exit 0; CONT1219_GUARDED_GROUP 0 Some(false) prefixed=false PASS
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
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 2.54s
- cont1224_epoch_group_field_lease_acceptance: exit 0; CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 1.55s
- cont1227_stale_prefix_lease_matrix: exit 0; CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=false stale=1 PASS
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
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 6.59s
- cont1236_integrated_migration_crash_matrix: exit 101; CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_reserved committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_staged committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=before_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  called `Result::unwrap()` on an `Err` value: PrepareDurability(Protocol { offset: 0, reason: "transaction retry key already belongs to prepared descriptor" })
  test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 621 filtered out; finished in 1.69s
- cont1236_integrated_source_crash_matrix: exit 0; CONT1236_INTEGRATED mode=0 staged=false source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=false source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=0 staged=false source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=true source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=true source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=0 staged=true source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=false source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=false source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=1 staged=false source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=true source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=true source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=1 staged=true source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=false source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=false source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=2 staged=false source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=true source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=true source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=2 staged=true source=true point=uncertain committed=true migrated=false PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 6.92s

### Candidate C
- check: exit 0; Finished `dev` profile [unoptimized + debuginfo] target(s) in 51.38s
- build: exit 0; Finished `test` profile [unoptimized] target(s) in 1m 47s; Elapsed (wall clock) time (h:mm:ss or m:ss): 1:48.03; Maximum resident set size (kbytes): 3219468; Exit status: 0
- cont1214_mixed_group_lease_matrix: exit 0; CONT1214_MIXED_GROUP mode=0 lease=Some(false) PASS
  CONT1214_MIXED_GROUP mode=0 lease=Some(true) PASS
  CONT1214_MIXED_GROUP mode=1 lease=Some(false) PASS
  CONT1214_MIXED_GROUP mode=1 lease=Some(true) PASS
  CONT1214_MIXED_GROUP mode=2 lease=Some(false) PASS
  CONT1214_MIXED_GROUP mode=2 lease=Some(true) PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.22s
- cont1219_guarded_crash_matrix: exit 0; CONT1219_GUARDED_CRASH mode=0 point=before_write committed=false PASS
  CONT1219_GUARDED_CRASH mode=0 point=torn_body committed=false PASS
  CONT1219_GUARDED_CRASH mode=0 point=torn_root committed=false PASS
  CONT1219_GUARDED_CRASH mode=0 point=after_sync committed=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.01s
  CONT1219_GUARDED_CRASH mode=0 point=uncertain committed=true PASS
  CONT1219_GUARDED_CRASH mode=1 point=before_write committed=false PASS
  CONT1219_GUARDED_CRASH mode=1 point=torn_body committed=false PASS
  CONT1219_GUARDED_CRASH mode=1 point=torn_root committed=false PASS
  CONT1219_GUARDED_CRASH mode=1 point=after_sync committed=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.01s
  CONT1219_GUARDED_CRASH mode=1 point=uncertain committed=true PASS
  CONT1219_GUARDED_CRASH mode=2 point=before_write committed=false PASS
  CONT1219_GUARDED_CRASH mode=2 point=torn_body committed=false PASS
  CONT1219_GUARDED_CRASH mode=2 point=torn_root committed=false PASS
  CONT1219_GUARDED_CRASH mode=2 point=after_sync committed=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.02s
  CONT1219_GUARDED_CRASH mode=2 point=uncertain committed=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 0.63s
- cont1219_guarded_group_lease_matrix: exit 0; CONT1219_GUARDED_GROUP 0 Some(false) prefixed=false PASS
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
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 2.19s
- cont1224_epoch_group_field_lease_acceptance: exit 0; CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 1.64s
- cont1227_stale_prefix_lease_matrix: exit 0; CONT1223_REFERENCE_PREFIX mode=0 lease=Some(false) owned=false stale=1 PASS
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
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 6.20s
- cont1236_integrated_migration_crash_matrix: exit 0; CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_reserved committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_staged committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=before_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=after_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=false source=false point=after_commit committed=true migrated=true PASS
  CONT1236 GROUP mode=0 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_reserved committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_staged committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=true source=false point=before_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=true source=false point=after_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=0 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=0 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=0 staged=true source=false point=after_commit committed=true migrated=true PASS
  CONT1236 GROUP mode=1 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_reserved committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_staged committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=false source=false point=before_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=false source=false point=after_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=false source=false point=after_commit committed=true migrated=true PASS
  CONT1236 GROUP mode=1 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_reserved committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_staged committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=true source=false point=before_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=true source=false point=after_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=1 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=1 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=1 staged=true source=false point=after_commit committed=true migrated=true PASS
  CONT1236 GROUP mode=2 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_reserved committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_staged committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=false source=false point=before_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=false source=false point=after_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=false credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=false credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=false source=false point=after_commit committed=true migrated=true PASS
  CONT1236 GROUP mode=2 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_reserved committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_staged committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=true source=false point=before_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=true source=false point=after_prepare committed=true migrated=false PASS
  CONT1236 GROUP mode=2 staged=true credit=(256, 4096, 8388608, 1048576)->(253, 4073, 8385106, 1047431)
  CONT1236 WAVE2 mode=2 staged=true credit=(253, 4073, 8385106, 1047431)->(252, 4071, 8384677, 1047403)
  CONT1236_INTEGRATED mode=2 staged=true source=false point=after_commit committed=true migrated=true PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 8.46s
- cont1236_integrated_source_crash_matrix: exit 0; CONT1236_INTEGRATED mode=0 staged=false source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=false source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=0 staged=false source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=true source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=0 staged=true source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=0 staged=true source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=false source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=false source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=1 staged=false source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=true source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=1 staged=true source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=1 staged=true source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=false source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=false source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=2 staged=false source=true point=uncertain committed=true migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=true source=true point=before_write committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_body committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_root committed=false migrated=false PASS
  CONT1236_INTEGRATED mode=2 staged=true source=true point=after_sync committed=true migrated=false PASS
  CONT1236 UNCERTAIN source root fenced
  CONT1236_INTEGRATED mode=2 staged=true source=true point=uncertain committed=true migrated=false PASS
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 621 filtered out; finished in 5.66s

## Changed source files
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/cont1168_relation_group.rs
- crates/kernel-durability/src/store/transition.rs

Full kernel-plan tests typecheck before scoped registration; restored all nonselected sources byte-for-byte before packaging. No full workspace suite.
