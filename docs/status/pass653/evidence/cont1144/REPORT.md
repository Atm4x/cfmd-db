# CONT1144 — native semantic Bag classes and recursive compound quotient

Canonical V5. Rust 1.100.0, offline locked. UTC packaging 2026-11-29T16:23:40.529753+00:00. Previous canonical CONT1143 V4 source-only archive used as input. PASS653 6/7, zero downtime 13/17 unchanged.

## Implementation
- `ClassTransform1144` statically compiles identity, ASCII Text fold, Product, Sum, Option and Seq equivalences, with a refinement check at predicate compilation. Raw values remain reversible dictionary atoms. Canonical keys are private symbol values, not output representatives. Recursive types Mu/Var and unordered containers remain unsupported here.
- Structural graph shapes propagate per-column storage equivalences. SemanticKey is deterministic and gate-aware, interning only distinct source words. Root output class coordinates are separate from raw output coordinates. Rank Difference cancellation uses class keys and remaps original left physical coordinates. Local multi-column Difference with folded key and exact sibling columns on both direct input scans.
- TreeEndpoint groups and computes signed class-prefix surplus by semantic class. Birth selection emits raw payload and qualified physical occurrence handles; retirement consumes earliest historical occurrence in that class. Equal-mass representative replacement leaves FIFO history unchanged. Weighted visitor uses the raw variation boundary rather than treating a class as a uniform raw row. Raw coordinates remain the only authority for the actual row; no eager product-sized owner added.
- Checkpoint/replay continues reconstructing deterministic semantic factors and raw atom dictionary. No SQL fallback, no legacy edits, no I/H merge.

## Independent verification
New fixture walks Scan/Project/Union/Join/Filter/Difference with registry canonical equivalence keys and physical B1 handles. Compares signed prefix surplus, raw rows, qualified coordinates, weighted receipts and FIFO chronology. Tests replacement by equivalent distinct text with zero class delta. Compounds contain Product/Seq/Option/Sum and nested 128-bit historical ID. Migration duplicates left relation with changed column identities, right relation is an explicit transformed scan; two competing commits force three attempts. Crash child writes independent pre/post oracle snapshots outside runtime storage; parent SIGKILLs worker at five boundaries and compares actual recovered handles, rows, revision/schema and violation state. The oracle files are test-only, not production persistence.

## Completed measurements
before=(6148, 8388608, 344250, 8388608) after=(14346, 16777216, 458994, 16777216) births=8388608 ranges=2048
Instrumented test from v5-large.log: 9.79s, peak RSS 81404 KiB. This includes bootstrap, commit, receipt traversal, recovery, compaction; not isolated latency. Allocator domain telemetry in raw log; global HeapProbe counters are zero in this test configuration, so only domain census and RSS are reported. Raw evidence includes all completed exits, including earlier revisions.

| Test run | Exit | Evidence |
|---|---:|---|
| v2-cont1143_compound_exact_runtime | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 0.11s |
| v2-cont1143_entity_identity_and_lifecycle | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 0.07s |
| v2-cont1143_fold_crash_matrix | 0 | 15 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 23.03s |
| v2-cont1143_fold_large_runtime | 0 | 0 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 5.54s |
| v2-cont1143_fold_passthrough | 0 | 6 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 17.43s |
| v2-cont1143_fold_transformed | 0 | 6 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 17.82s |
| v2-migration | 101 | 0 marked scenario passes; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1304 filtered out; finished in 0.16s |
| v3-cont1144_compound_comparison | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1305 filtered out; finished in 0.41s |
| v3-cont1144_compound_storage | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1305 filtered out; finished in 0.28s |
| v3-cont1144_folded_storage | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1305 filtered out; finished in 0.36s |
| v3-cont1144_semantic_migration_matrix | 0 | 12 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1305 filtered out; finished in 8.54s |
| v3-large | 0 | 0 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1305 filtered out; finished in 9.92s |
| v4-crash | 0 | 15 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 5.33s |
| v5-cont1143_compound_exact_runtime | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 0.09s |
| v5-cont1143_entity_identity_and_lifecycle | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 0.06s |
| v5-cont1143_fold_crash_matrix | 0 | 15 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 22.83s |
| v5-cont1143_fold_large_runtime | 0 | 0 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 5.44s |
| v5-cont1143_fold_passthrough | 0 | 6 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 17.09s |
| v5-cont1143_fold_transformed | 0 | 6 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 17.29s |
| v5-cont1144_compound_comparison | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 0.38s |
| v5-cont1144_compound_storage | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 0.30s |
| v5-cont1144_folded_storage | 0 | 1 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 0.29s |
| v5-cont1144_semantic_crash_matrix | 0 | 15 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 5.93s |
| v5-cont1144_semantic_migration_matrix | 0 | 12 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 9.51s |
| v5-large | 0 | 0 marked scenario passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 9.79s |

## Limits and decisions
- Initial debug test compile was killed by memory limit; debug=0 and codegen-units=256 resolved it. Initial V2 migration fixture incorrectly rewrote a passthrough relation and was rejected; corrected target column identities before actual validation.
- Class rank is tested for the declared scoped query families, not arbitrary semantic equivalence. General bilateral multi-axis quotient, recursive/unordered value types, nested relational Set/Group/Aggregate, history after WAL pruning and proven bounded writer pause still open. Full workspace suite and full mixed live-entity/compound crash matrix not run. No SQLite N4096 comparison this cycle. External heaptrack/strace unavailable, rust-huge-profiler archive not located in searched Library results. No compatibility guarantee for older causal checkpoint formats. No new PASS653 or zero downtime gate claimed.
