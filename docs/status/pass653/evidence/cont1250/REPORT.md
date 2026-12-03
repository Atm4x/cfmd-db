# CONT1250 — Building covered-capture reconciliation

Candidate A; input CONT1249 C. UTC start observed 2026-12-02T18:56:07+00:00, evidence cutoff 2026-12-02T19:16:31.813947+00:00, elapsed 20m 24s before packaging. PASS653 6/7; ZDM 15/17; I strict 2/10; H scoped 5/10. No gate promotion.

## Production change

- `direct_relation_root.rs`: exact shallow capture peak recorded at the common graph preview entrance immediately after source capture, before forest allocation. Building replay exchanges this exact record reservation for the actual covered preview peak using the existing outstanding suffix owner; subtracts unprocessed tail capture from the remaining 16 MiB ceiling before allocation. Canonical record identity and capture byte equality checked.
- `admission1090.rs`: existing NonlinearAdmission and LeaseRecordCharge carry cumulative Building shallow capture (and during reconciliation, actual processed prefix peak plus unprocessed capture). Checked aggregate cap admission for ordinary and atomic group records; accepted charge only after existing durable publication. Group stamp includes reconciled covered amount to prevent stale same-HEAD group admission. Uses existing unstaged revoke/retired owner, no new publisher or fallback.
- `rowless_runtime371.rs`: activation moved to immediately after issue_verified_migration_images/Physical/B1 placement, before semantic checkpoint and materialization construction. Under the existing turn validates HEAD, exact contiguous charge identities, checked aggregate prefix/tail reservations. Off-turn replay reserves tail before each preview, charges actual covered peak; rechecks against new committed tail on reacquisition. At exact HEAD moves replay to existing exact owner, clears Building debt; no double debit. Budget or physical debt exhaustion revokes only private unstaged migration, using existing public retry path. Source COMMIT remains authoritative.
- `test_parts/segment_07.rs`: three-profile ordinary update + three-member group exact retry/rejected group/reconcile/pinned source/final order/cold compaction oracle; three-profile physical debt rejection after acknowledged Building source write, with same-tx restart/retry/cold compaction. Test-only arithmetic cap/overflow/exchange oracle in admission1090.

## Admission scope and limitations

Let C=16 MiB, P=sum of covered peaks already replayed, T=sum exact shallow capture of remaining admitted records. At each reconciliation pin require checked P+T<=C. For next record capture c, admit actual peak p<=C-P-(T-c); advance P'=P+p, T'=T-c. By induction the covered sum remains within C for this pinned batch. New committed tail may arrive while private replay runs: recheck on reacquisition, revoke if P+new T>C. Existing exact replay owner enforces the same sum thereafter and refunds the synchronized prefix. Arithmetic oracle tests exact ceiling, one-over, overflow and impossible exchange; real successful four-record exchange has capture 4096 B and covered replay sum 127504 B in every profile (~31.13x). This is concrete evidence that shallow capture is not an upper bound for affected graph allocations. Not a proof that every accepted Building source can be carried to the same migration without revocation; no source-derived total graph/coefficients/affected-work bound, no starvation proof, no total heap or combined concurrent preview/resident-anchor/output/deallocation bound. Source edits may consume headroom before rebase; exact budget failure causes migration restart, not source rollback. Existing physical/wire/coordinate/work limits unchanged. Recovery still independent and measurement-only: no cold-only hard rejection; hot-to-cold implication remains open. New physical-revoke oracle tests physical debt, not real 16 MiB covered byte exhaustion; the latter's boundary test is arithmetic only. No #17 promotion; existing record roster and watch reads remain inside initial turn. Parallel test processes used for the expensive new physical oracle and existing regression stream, each with --test-threads=1 and 4 GiB shared cgroup; compilation -j1. No throughput/holder-bound inference from timings.

## Validation

Input SHA-256 verified all 5276 entries. Rust 1.100.0 offline locked, check -j2 (kernel-plan + cfmd-runtime --tests, allocation-probe) final exit 0, 41.01s. Test build -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, exit 0, 2m21.87s, max RSS 3,039,920 KiB. 413 registered tests in scoped executable. Temporary test registration changes restored byte-for-byte; full original harness type-checked first. Four original changed files; all 5272 other original entries unchanged. Query/semantics/persistent/aggregate source unchanged; their full unit suites were NOT rerun in this cycle. No claim of whole-workspace test suite.

### Exact executed filters (11 completed passing)

```
START cont1250_building_covered_arithmetic 2026-12-02T19:11:24Z
cont1250_building_covered_arithmetic exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 0.00s 2026-12-02T19:11:24Z
START cont1250_building_capture_exchange_matrix 2026-12-02T19:11:24Z
cont1250_building_capture_exchange_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 7.05s 2026-12-02T19:11:32Z
START cont1250_building_activation_physical_revoke 2026-12-02T19:11:32Z
cont1250_building_activation_physical_revoke exit=143  2026-12-02T19:16:12Z
DONE

START cont1236_integrated_source_crash_matrix 2026-12-02T19:13:12Z
cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 7.00s 2026-12-02T19:13:19Z
START cont1236_integrated_migration_crash_matrix 2026-12-02T19:13:19Z
cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 11.42s 2026-12-02T19:13:30Z
START cont1115_bootstrap_physical_budget_revokes 2026-12-02T19:13:30Z
cont1115_bootstrap_physical_budget_revokes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 53.25s 2026-12-02T19:14:24Z
START cont1242_unordered_tree_rolling_n4096 2026-12-02T19:14:24Z
cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 113.30s 2026-12-02T19:16:17Z
DONE

START cont1249_covered_suffix_debt_retires_exact_prefix 2026-12-02T19:15:05Z
cont1249_covered_suffix_debt_retires_exact_prefix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 0.00s 2026-12-02T19:15:05Z
START cont1243_building_capture_layout_matches_replay 2026-12-02T19:15:05Z
cont1243_building_capture_layout_matches_replay exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 0.00s 2026-12-02T19:15:05Z
START cont1241_migration_query_workspace_uses_physical_byte_ceiling 2026-12-02T19:15:05Z
cont1241_migration_query_workspace_uses_physical_byte_ceiling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 0.00s 2026-12-02T19:15:05Z
START cont1237_group_rolling_writers_matrix 2026-12-02T19:15:05Z
cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 8.16s 2026-12-02T19:15:14Z
START cont1234_payload_lease_history 2026-12-02T19:15:14Z
cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 412 filtered out; finished in 2.75s 2026-12-02T19:15:16Z
DONE
```

### Selected actual oracle output

```
CONT1115_BOOTSTRAP_PHYSICAL mode=0 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=162088598 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=0 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 chunk_bytes=9524874 exact=true writer_completed_before_stage ns=157689376 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=1 cold_source_and_same_txid_restart PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 chunk_bytes=9524874 exact=false writer_completed_before_stage ns=131244418 PASS
CONT1115_BOOTSTRAP_PHYSICAL mode=2 cold_source_and_same_txid_restart PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=46955.387 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=27049.951 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=32175.107 PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=0 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=1 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=false source=true point=uncertain committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_commit committed=true migrated=true PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=after_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_credit_refund committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=before_prepare committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_reserved committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=false point=extent_staged committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=after_sync committed=true migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=before_write committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_body committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=torn_root committed=false migrated=false PASS
CONT1236_INTEGRATED mode=2 staged=true source=true point=uncertain committed=true migrated=false PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=1 stale=0 elapsed_ms=5.861 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=16 stale=77 elapsed_ms=236.294 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=false writers=4 stale=6 elapsed_ms=33.823 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=1 stale=0 elapsed_ms=5.782 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=16 stale=84 elapsed_ms=313.435 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=0 staged=true writers=4 stale=6 elapsed_ms=27.867 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=1 stale=0 elapsed_ms=6.150 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=16 stale=63 elapsed_ms=206.997 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=false writers=4 stale=6 elapsed_ms=28.939 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=1 stale=0 elapsed_ms=5.565 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=90 elapsed_ms=461.290 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=1 staged=true writers=4 stale=6 elapsed_ms=35.033 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=5.872 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=91 elapsed_ms=281.874 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=30.146 credit=(248, 4056, 8384128, 1047568) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=6.006 credit=(254, 4086, 8387500, 1048372) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=81 elapsed_ms=313.431 credit=(224, 3936, 8370640, 1041472) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=33.737 credit=(248, 4056, 8384128, 1047568) PASS
CONT1250_ACTIVATION_REVOKE mode=0 acknowledged_source=true unstaged_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1250_ACTIVATION_REVOKE mode=1 acknowledged_source=true unstaged_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1250_BUILDING_EXCHANGE mode=0 records=4 capture=4096 actual=127504 exact_retry=true rejected_group=true cold_compact=true PASS
CONT1250_BUILDING_EXCHANGE mode=1 records=4 capture=4096 actual=127504 exact_retry=true rejected_group=true cold_compact=true PASS
CONT1250_BUILDING_EXCHANGE mode=2 records=4 capture=4096 actual=127504 exact_retry=true rejected_group=true cold_compact=true PASS
test direct_relation_root::cont1106_private_placement_tests::cont1249_covered_suffix_debt_retires_exact_prefix ... CONT1249_COVERED_SUFFIX cap=16777216 exact=true one_short=true pinned=true refund=true PASS
test runtime_impl::cont1250_building_covered_arithmetic ... CONT1250_BUILDING_COVERED cap=16777216 exact=true one_short=true checked_overflow=true exchange_exhausted=true PASS
```

Integrated crash matrix 30/30 source and 42/42 migration passed on final A. New physical activation-revoke oracle not fully completed; only printed individual profile evidence above may be claimed. Unfinished filters: cont1250_building_activation_physical_revoke. Other selected planned or full workspace regressions not shown were not run. No previous candidate results counted as current.

## Remaining mandatory ZDM

#14: full source-derived affected Query byte/work envelope before Building admission (or exact graph before granting positive admission while retaining original rolling cases); no treating logical visits/payload units as bytes, no raising cap. Eliminate avoidable resident/output/transition backing, cold general/eager/recursive scratch and comparison/validation gaps. Show hot->cold finite bound while preserving original large payload and N4096. #17 archive reads/drop pins off-turn, migration pack/authority/retry/append/sync, hostile 1/4/16 writer pause and progress. Repeat #16 integrated matrix after final changes. Only original gate closure, no speculative sub-gates.
