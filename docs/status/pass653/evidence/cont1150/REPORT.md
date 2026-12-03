# CONT1150 — Recursive observation authority

Canonical V5 recertified. Rust 1.100.0 offline locked. UTC start 2026-11-29T18:26:29+00:00, packaging 2026-11-29T18:45:14.692354+00:00, elapsed 1126s. PASS653 6/7, ZDM 13/17, I local 11/13, H 5/10; no gate promotion. Main integrated I/H/Q source continued without reapplying patches.

## Production changes
- `kernel-semantics/src/equivalence.rs`: `CanonicalEquivalenceTraversal1150` and `canonical_equivalence_key_with_work1150`; same canonical domain and key authority, const-generic metering. Count domain visits, key dispatches, lexical binder lookup visits; ordinary unmetered path has no new owner. Finite guarded types only. Counts are logical resource charges, not measured heap allocations or a universal CPU bound.
- `kernel-plan/src/runtime_impl/durable/admission1090.rs`: `ObservationTypeWork1150` validates lexical nearest-binder and constructor guardedness using allocator-aware binder stack, rejecting free/unguarded Var. Charge real recursive canonical visits and actual payload/key estimates for scan origins, predicate constants and prefix class frames, including unrelated prefix rows; preserve credit limits. Recursive payload with ordering boundary still rejected, product proof owners still rejected. Scalar-key ordering experiment was not promoted, and production change reverted.
- `kernel-plan/src/test_parts/parallel_ingress_i0019.rs`: guarded recursive product and nested shadowing binder cases with folded text and independent formation proof, deep canonical key comparison, 48-node recursive payload exhaustion, recursive live entity prefix Scan/Distinct and durable crash oracle. Raw B1, receipts, cold replay, exact state and lease credits checked under scoped existing contracts. No original stale-intent resend after process loss certified.

## Completed scenarios
- 24/24 live recursive observations and historical content formation/reopen (3 profiles × 2 phases × 2 rewrite forms × 2 type shapes).
- 3/3 positive-credit exhaustion scenarios; 48-node values with 512-byte text, Staged ticket parking, unchanged pre-cut authority and retry after migration.
- Deep nested-binder equality oracle: dispatch=24, both local and outer lexical references; unbound/unguarded/shadowed binder lexical tests.
- 12/12 recursive live-reference prefix live scenarios, 36/36 real SIGKILL (3 profiles × 2 phases × Scan/Distinct × 3 publication boundaries). One-node recursive value (Var terminates via None), not an unbounded-depth crash certificate. Earlier two-node fixture exceeds current work-credit; Building revocation observed and Staged callback stalled waiting for cutover. Do not promote that matrix. No budget relaxation; separate deep equality and exhaustion cases.
- Old I0019 8 PASS, 2 baseline-negative ignored. Historical Γ regressions 15 PASS. H final suite: 0; 137 crash markers (only count full suite if exit 0). Workspace all targets: 0. Semantics lib suite: 0.

## Historical Γ remains open
Two lower durability gates still block destructive cut: `certify_historical_operator_classes721` mixed ordinary guarded observations; `certify_query_source_archive722` combined field/query rewrite. Historical independent formation proof is not permission to prune WAL. No guard removal. Existing H native B1 pin/transfer/release, selective erasure, group COMMIT and writer-pause remain open. Recursive ordering, deeper nonlinear prefixes under credit, product proof owners, exact original stale retry, arbitrary Q crossings and relational operators remain. No new SQLite N4096/allocator census or full workspace test suite; no universal work bound.

## Completed exit ledger (including failed/aborted experiments)
| Run | Exit | Last result |
|---|---:|---|
| build-v1 | 0 |  |
| build-v2 | 0 |  |
| build-v3 | 0 |  |
| build-v4 | 0 |  |
| build-v5-local | 143 |  |
| build-v5 | 0 |  |
| build | 143 |  |
| check | 0 |  |
| final-build | 0 |  |
| final-gamma | 0 | test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 1458 filtered out; finished in 3.50s |
| final-h | 0 | test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1445 filtered out; finished in 40.21s |
| final-recursive | 0 | test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1468 filtered out; finished in 17.79s |
| final-semantics | 0 | test result: ok. 106 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.74s |
| final-workspace | 0 |  |
| recursive-v1 | 143 |  |
| v1-recursive | 143 |  |
| v2-recursive | 124 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1468 filtered out; finished in 5.98s |
| v2-regression | 0 | test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1459 filtered out; finished in 17.06s |
| v3-recursive | 0 | test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1468 filtered out; finished in 7.58s |
| v4-local-composite | 0 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1472 filtered out; finished in 6.18s |
| v4-local-prefix | 101 | test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1471 filtered out; finished in 31.22s |
| v5-full-local | 0 | test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1468 filtered out; finished in 12.06s |
| v5-prefix | 0 | test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1471 filtered out; finished in 7.18s |
| v5-reg-local | 0 | test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1463 filtered out; finished in 26.15s |
| v5-workspace-local | 0 |  |

V1/V4 larger live fixture did not complete within the scoped credit; V5 one-node recursive prefix only. Duplicate build attempts terminated; failed/incomplete exits retained. No evidence promoted based on incomplete logs.
