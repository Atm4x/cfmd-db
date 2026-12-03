# CONT1153 — Atomic Native REPREPARE
Canonical V3. Production V1–V3 identical; V2/V3 add tests and correct a noncanonical test fixture. Rust 1.100.0 offline locked. Initial inspection approximately 2026-11-29T19:34:02+00:00, edits started 2026-11-29T19:38:15+00:00, packaging 2026-11-29T19:53:23.355570+00:00 (1161s including inspection, 908s since recorded edit start). PASS653 6/7, ZDM 13/17, I 11/13, H 5/10 unchanged.

## Changes
- `descriptor/revision.rs`: shared exact native singleton replacement predicate for the supported local source-issued RelationData and MixedRevision Carrier descriptors; no query image, row-local migration preimages, or remote adoption. Compare complete intent, change, incremental physical proof, idempotency epoch, transaction and revision endpoints; only causal effect ID can change. The original scope and all semantic/credit admission remain.
- `native_causal_journal.rs`: CFNA header version 9 and encrypted AAD domain v9. Version 8 files/archives are not supported by this binary. No compatibility reader or shim. `REPREPARE` (kind 11) stores 70-byte body: exact old target and 46-byte PREPARE token reference plus new local causal effect ID (16 bytes), 79-byte plaintext record with ordinal; 115-byte plain physical frame including length and SHA-256 root, excluding encryption overhead. Complete exact old token must exist in the same causal state, bind the current head and unique retry key/target, and be uncommitted/unsealed. Complete new record atomically replaces old LSN and preserves descriptor; if local effect ID unchanged, reuse Arc and checksum; otherwise canonical descriptor CRC reissued. No repeated payload on disk. No new persistent relation owner. Failed append poisons writer and recovery determines complete prefix. Volatile journal shares the operation. Old explicit ABORT and inverse retirement paths remain unchanged.
- `store/transition.rs` and `wal/runtime.rs`: existing native publisher performs validation and admission before single REPREPARE append, then publishes recovered-ledger replacement and freshness. No durable ABORT followed by a separate PREPARE in automatic retry. Generic/live/foreign/changed descriptor authority still rejected. Local effect ID may be reused if never committed; exact LSN/CRC fences old token.
- `parallel_ingress_i0001.rs` and `parallel_ingress_i0009.rs`: real process termination after initial PREPARE and again at each of four replacement boundaries (before_write, torn_body, torn_root, after_sync). 3 storage profiles x 2 originating lease phases x 4 transaction shapes x 4 boundaries = 96 scenarios, 192 process kills, plus 90 previous retry regression boundaries. Verify unchanged state after incomplete or uncommitted replacement, exact retry, independent raw B1/semantic/materialization oracle, committed once and second cold reopen. Existing field/mixed/relation cases additionally reject changed intent and foreign transaction. Originating process-local lease is not resurrected after recovery.
- Lower fence oracle: one new LSN, invalid old token, no mutation on rejected admission, exactly one committed causal effect after cold reopen. Additional journal oracle flips each of 54 bytes in the old-token/target portion across all three profiles (162 rejected mutations), invalid record lengths/effect IDs, and repeated stale tokens. Full carry and seed-dependent suffix carry with two REPREPARE records (changed then reused effect ID) into new generation verify six independent cold endpoints, same causal effect and no unresolved PREPARE.

## Verification
- V3 workspace all-targets check, offline locked: PASS. Final test binaries rebuilt.
- V3 new atomic retry: 72 ordinary + 24 cascade scenarios PASS. Lower store fence 3 profiles PASS; carry 6/6 PASS. Previous four CONT1152 retry suites PASS, original 90 boundaries. H runtime 28/28 PASS; H SIGKILL rows from its previous matrix rerun. CONT1150 5 tests, CONT1151 3 tests, I0019 8 tests PASS, two baseline-negative ignored. Selected historical CONT626/627/628/680/692/721/722/723: 17 tests PASS. Full kernel-plan suite not run. V1 native journal tests 25 PASS/1 ignored; CONT631–633 12 PASS, lower H suite 11 PASS, streaming freshness 1 PASS. V1–V3 production identical.
- Full kernel-durability V3 exit 124: No completed parent suite result; partial log only.. The CONT723 mode-16 forever witness test reproduces an existing failure on saved CONT1152 V4 binary (exit 101, `retention-scoped source raw cannot be embedded in mode 16`). No change/waiver to that test. See raw evidence for full suite status; do not claim entire workspace green.
- Initial workspace check timed out before completion, repeated successfully. V2 new carry fixture initially retained redundant realized row mutations despite Carrier ownership; decoder canonicalizes these away. V3 clears that redundant fixture projection, not a change to production decoder or assertion. No tests weakened for an actual product failure. No new SQLite N4096 benchmark; no claim of bounded writer pause or universal retry cost. If replacement effect ID changes, canonical descriptor re-encoding still costs descriptor size.

## Remaining shared blockers
Original stale formation retry remains open: source-issued guard/physical authority before a loss of process is not recovered by a new head snapshot. A read-only sparse historical lineage is not a writable source-native formation. CONT1154 handoff records a proposed narrow exact retained-history Γ proof for ordinary unguarded relation-only, with token/head/root/lineage recheck under lock; not implemented or certified. Full guarded stale formation, before-first-PREPARE replay, native streaming atomic group COMMIT, signed/replicated retry and actual active lease restoration still open. Historical mixed Γ destructive checkpoint and combined query+field issuance (`certify_historical_operator_classes721`, `certify_query_source_archive722`) remain gated. H source-native B1 pin/transfer/release and selective FIFO erasure, I/Q product owners, Q multiple crossing/Set/Group/Aggregate, bounded writer pause all remain. All previous criteria retained in handoff.

## Exits
- baseline-cont723: 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 714 filtered out; finished in 0.04s
- build-durability-v1: 0
- build-durability-v2: 0
- build-durability-v3: 0
- build-plan-v1: 0
- build-plan-v3: 0
- check-final: 0
- check-v3: 0
- reg-dur-cont63: 0 — test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 703 filtered out; finished in 0.19s
- reg-dur-native_causal_journal__tests: 0 — test result: ok. 25 passed; 0 failed; 1 ignored; 0 measured; 689 filtered out; finished in 4.60s
- reg-dur-parallel_history_: 0 — test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 704 filtered out; finished in 1.19s
- reg-dur-single_file_external_freshness_tracks_streaming_carry_forward: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 714 filtered out; finished in 0.12s
- reg-plan-cont1150_: 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1474 filtered out; finished in 6.90s
- reg-plan-cont1151_: 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 11.19s
- reg-plan-cont1152_mixed_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 0.98s
- reg-plan-cont1152_relation_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 0.99s
- reg-plan-ingress_i0001_field_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 1.25s
- reg-plan-ingress_i0009_literal_cascade_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 1.97s
- reg-plan-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1469 filtered out; finished in 17.60s
- reg-plan-parallel_history_: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1451 filtered out; finished in 18.60s
- v1-crash: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 4.44s
- v1-lower: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 714 filtered out; finished in 0.02s
- v2-carry: 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 715 filtered out; finished in 0.01s
- v3-carry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 715 filtered out; finished in 0.03s
- v3-cascade: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 3.54s
- v3-crash: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 5.53s
- v3-durability-full: 124 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 715 filtered out; finished in 0.53s
- v3-history-cont626_: 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1479 filtered out; finished in 0.53s
- v3-history-cont627_: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 0.31s
- v3-history-cont628_: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 0.05s
- v3-history-cont680_: 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 0.60s
- v3-history-cont692_: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 0.43s
- v3-history-cont721_: 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1479 filtered out; finished in 3.16s
- v3-history-cont722_: 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1477 filtered out; finished in 3.96s
- v3-history-cont723_: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 3.53s
- v3-lower: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 715 filtered out; finished in 0.04s
- v3-reg-plan-cont1150_: 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1476 filtered out; finished in 11.25s
- v3-reg-plan-cont1151_: 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1478 filtered out; finished in 13.61s
- v3-reg-plan-cont1152_mixed_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 1.09s
- v3-reg-plan-cont1152_relation_bag_crash_retry: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 1.09s
- v3-reg-plan-ingress_i0001_field_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 1.34s
- v3-reg-plan-ingress_i0009_literal_cascade_crash_matrix: 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1480 filtered out; finished in 2.38s
- v3-reg-plan-ingress_i0019: 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1471 filtered out; finished in 18.87s
- v3-reg-plan-parallel_history_: 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1453 filtered out; finished in 32.87s
