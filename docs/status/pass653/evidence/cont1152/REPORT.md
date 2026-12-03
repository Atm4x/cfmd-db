# CONT1152 — Native Recovered PREPARE Retry
Canonical V4; production V3–V4 identical. Rust 1.100.0 offline locked. Initial source inspection ~2026-11-29T19:11:24+00:00, edit execution started 2026-11-29T19:17:08+00:00, packaging 2026-11-29T19:30:49.195668+00:00 (1165s including inspection, 821s from first edits). PASS653 6/7, ZDM 13/17, I local 11/13, H 5/10 unchanged.

## Changes
- `kernel-durability/store/transition.rs`: the native publication path can retire one exact recovered singleton PREPARE with existing durable ABORT and append replacement PREPARE in the same WAL. Current epoch, retry key, head and target, original transaction intent, realized Carrier/model effect, full incremental physical receipt and adoption identity must agree. Source/target revision and physical proofs are not substituted by a digest. Normal identity, bound-intent and revision advancement checks remain; semantic validation and lease admission callback occur before ABORT. A live/ambiguous PREPARE remains fenced by `recovered_abort_token`. Generic `RevisionDurability` prepare retains original conflict semantics. Native scope is local RelationData/MixedRevision including source-issued cascade, sparse incremental image without query/row-local migration image; schema migration and remote adoption are not expanded. No new persistent owner, protocol version, full Revision fallback or lowered credit ceiling.
- `kernel-plan/admission1090.rs`: same source-native admission path used with or without active lease; no duplicated retry publisher. Existing charge installation occurs only after successful prepare; credit consumption still uses COMMIT path. Building/Staged migration fixtures originate the crashed transaction; recovery does not reconstruct an active process-local lease.
- `rowless_durable370.rs` changes only test fault opt-in for relation-only publishing. `parallel_ingress_i0001.rs` now requires exact retry instead of accepting BLOCKED at after_prepare, checks field and duplicate Bag publication, raw B1 identity, materialization oracle, foreign and changed intent rejection, and second cold open. 18 scenarios each field-only, mixed Bag and relation-only Bag, plus one additional SIGKILL at replacement PREPARE in every after_prepare case (18 total). `parallel_ingress_i0009.rs` removes accepted cascade BLOCKED outcome: 18 exact cascade retries with preserved physical rows/semantic state and cold idempotence.
- Lower three-profile store oracle verifies live PREPARE cannot be retired, generic API remains fail closed, changed physical proof/foreign retry and rejected admission leave exact WAL LSN unchanged, old token cannot commit, new PREPARE LSN differs, and cold WAL has exactly one committed effect with equal intent/change/physical receipt and no unresolved PREPARE. Existing protocol permits reusing an ID that was never committed; token fencing is LSN+CRC+commit-capability, not global allocation uniqueness for aborted effect IDs. No claim of a new effect ID on every retry.

## Verification and scope
V4: 72 primary process-kill/retry cases and 18 replacement PREPARE process-kill cases (90 total boundaries). All three backends Directory, SingleFile plain, SingleFile AES and both originating lease phases. V4 lower oracle 3/3 plus CONT631–633 12/12 tests. Historical H V4 28/28 tests including 137 scoped killpoint rows. Historical mixed/query regression V3 (production identical to V4), actual CONT630 migration crash matrix, ingress I0019 8 tests + 2 baseline-negative ignored. V2 initial scoped regressions recorded separately; not counted as V4 tests. Full workspace test suite not run. Workspace all-target checks completed V3 and V4. No SQLite N4096 comparison or new performance benchmark.

V1 initial after_prepare retry rejected valid source-issued receipt-bearing descriptor; V2 fixed exact full physical receipt scope. V3 first lower oracle incorrectly demanded distinct ID for an uncommitted/aborted causal effect; it failed, V4 instead tests the existing exact token law and independently counts committed effects. V3–V4 production identical. A preliminary filter matching only CONT630 worker was a no-op and is excluded; actual parent migration crash test rerun. No tests or guards weakened to accept failure. Repeated replacement PREPARE failure is now tested; direct SIGKILL between durable ABORT and replacement PREPARE is not newly tested, although existing CONT633 truncation and exact abort gap tests pass.

## Remaining shared blockers
Historical destructive checkpoint remains blocked at `certify_historical_operator_classes721`, `certify_query_source_archive722`, and `validate_query_source_issuer722`: mixed guarded epochs and combined Query+field issuance require sealed independent original source authority at COMMIT, WAL codec and archive cut. No guard removed. Native B1 pins/transfer/release, selective FIFO erasure, actual original stale formation retry after process loss (not just same-head replay), streaming atomic group COMMIT, signed/remote retries, product proof owners, general crossing and relational aggregate, bounded writer pause all remain. All outstanding I/H/Q criteria carried to CONT1153.

## Exits
- build-durability-v2: 0
- build-durability-v3: 0
- build-durability-v4: 0
- build-v1: 0
- build-v2: 0
- build-v3: 0
- build-v4: 0
- check-v3: 0
- check-v4: 0
- check: 0
- v1-field: 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 0.09s
- v2-cont1152_mixed_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 0.99s
- v2-ingress_i0001_field_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 0.76s
- v2-reg-cont1150_recursive_prefix_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 2.53s
- v2-reg-cont1151_inherited_rule_codec_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 1.52s
- v2-reg-ingress_i0001_exact_head_inverses_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 1.03s
- v2-reg-ingress_i0001_field_only_and_mixed_rolling_lease: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1475 filtered out; finished in 1.05s
- v3-cont1152_mixed_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.79s
- v3-cont1152_relation_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.92s
- v3-durability-cont63: 0 — test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 703 filtered out; finished in 0.29s
- v3-durability-cont633: 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 710 filtered out; finished in 0.13s
- v3-durability-native-retry: 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 714 filtered out; finished in 0.02s
- v3-h: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1449 filtered out; finished in 36.46s
- v3-ingress_i0001_field_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.91s
- v3-ingress_i0009_literal_cascade_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 1.75s
- v3-reg-cont627_retained_formation_guards: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.25s
- v3-reg-cont630_native_migration_crash: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.00s
- v3-reg-cont692_source_issued_relation_observation: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.19s
- v3-reg-cont694_mixed_field_and_observation: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.15s
- v3-reg-cont695_mixed_owned_graph_observation: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.16s
- v3-reg-cont696_transitive_owned_cascade: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.46s
- v3-reg-cont722_query_union_historical: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.39s
- v3-reg-ingress-i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1467 filtered out; finished in 30.28s
- v3-reg-migration-crash-actual: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.24s
- v4-cont1152_mixed_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 0.86s
- v4-cont1152_relation_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 1.06s
- v4-durability-cont1152_exact_native_retry_fences_and_causal_identity: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 714 filtered out; finished in 0.03s
- v4-durability-cont63: 0 — test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 703 filtered out; finished in 0.27s
- v4-h: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1450 filtered out; finished in 36.37s
- v4-ingress_i0001_field_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 1.02s
- v4-ingress_i0009_literal_cascade_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 1.79s
