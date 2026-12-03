# CONT1149 — I0019 integration, historical formation, non-product exact sum

Canonical V5. Rust 1.100.0 offline locked. UTC start 2026-11-29T18:01:30+00:00 (session start, approximate), packaging 2026-11-29T18:20:51.012911+00:00, elapsed 1161s. PASS653 6/7; ZDM 13/17. I local 11/13, coarse 9/10, strict 2/10; H 5/10, H06 4/6, H06e 7/9 scoped, H09 7/8, H10 10/14. No gate promotion.

## I0019 integration
Applied the sequential I0019 CUTOVER delta from the already integrated I0018 preimage, not cumulative OWNED/GLUE. SHA-256 of CUTOVER `5a25ced69af27974e4594c7dfe03080db3b96d67929de52d210e26cc1227f533`. Exact old admission blob f1fdbf7a3528c0be8024d27521b74ac90a5e470d, exact I0019 postimage a99751873aa825b23d1af93dbb235f637da96b66. Resolved overlap with MAIN `MigrationCompositeShape1148` by one `MigrationObservationShapeI0019` descriptor (scan multiplicities, widths, operator nodes, origin bindings after Project/Union/Difference, predicate/storage/Distinct/AntiJoin/Group keys, constants). Uses actual measured formation/HEAD/prefix/history payload/key visits and existing FIFO credit, with saturating rejection. I0019 supports Product/Sum/Option/Seq/Set/Bag/Map nonrecursive and nested live refs, Union, Difference, Distinct, repeated Scan, non-product AntiJoin, TopKWithTies, Count. No duplicate shape path, no compatibility shim, no second canonical row owner, no SQL. Original I0019 report and full evidence retained separately. V1 workspace all-target check PASS, 4 I0019 tests PASS/2 ignored, old ordered composite PASS, 4 previous ingress tests PASS/3 ignored. I0019 source agent's own report covers 108 live cases (42 structural,54 nonproduct,12 nested refs) and 3 exhaustion; final combined test below reruns I0019 and extensions. 

## Historical original formation Γ
`certify_retained_formation_observations627` authenticates actual committed formation in epoch exact lineage, unique original observation and query, checked virtual prefix, original transition epoch (if present), routes and complete backreferences. `certify_retained_epoch_members626` no longer confuses virtual capsule coordinate with committed WAL boundary. Independent archived CPH1 replay still mandatory. V2 passed 36 SIGKILL but independent CPH1 failed after first formation test: cold backward Forest skipped revisions whose mutation set was irrelevant. V3 uses `rewind_certified_unaffected_epoch594` and `rewind_certified_source_epoch_with_stats1149` to move all formation anchors; relevant prefix deltas are combined per relation; irrelevant prefix advances virtual world via existing `advance_certified_unaffected_epoch596`. V3 12/12 source-issued historical formation, proof equality after cold reopen, independent CPH1 reconstruction; 15 regressions including cont626–628, cont594–597, p488, cont730, cont732. All verified again in final I0019/Gamma tests. Final V5 changes the observed float relation (insert group 9, value +4); valid filtered/global-empty/grouped sum remains unchanged, while stale unrestricted sum is rejected. Historical proof derives root revision from the last relevant prefix segment; trailing unrelated segments advance the virtual world without changing the root anchor.

## ExactF64Sum and credit
Non-product Group may use finite `ExactF64Sum`; product proof and recursive type guards remain. In units of 2^-1074, max finite magnitude <2^2098. Sum of at most N non-product inputs uses at most 2098+ceil(log2(N+1)) bits; scope N is the conservative aggregate scan occurrence extent incl repeated Scan, empty global identity, prefix and history. Added per accumulator visit logical work `32 * limbs` and byte envelope `8 * 8 * limbs`, including replay rounds, comparison count and sum-node multiplicity, checked/saturating; these constants are conservative engineering charges, not a formal universal CPU/allocator or writer-pause bound. Existing exact accumulator and admission/canonical continuation used; nonfinite input behavior unchanged. Global cancellation (1e16+1-1e16), empty zero, grouped nearest-even 1+2^-53, independent literal expected bits, 18 live cases across 3 profiles / both lease phases; 3 positive-credit exhaustion cases over 512 finite terms, parked FIFO ticket, unchanged pre-cut head/credits, retry with same txid after migration, cold reopen. Final V5 changes the observed float relation (insert group 9, value +4); valid filtered/global-empty/grouped sum remains unchanged, while stale unrestricted sum is rejected. Historical proof derives root revision from the last relevant prefix segment; trailing unrelated segments advance the virtual world without changing the root anchor.

## Nested reference crash matrix
36 actual SIGKILL (3 profiles × 2 lease phases × Scan/Distinct × before PREPARE/after PREPARE/after COMMIT). Independent raw rows and preexisting B1 slots/generations, entity fields, typed extents, incident relation, both materializations, committed vs absent receipt, observed revision and virtual capsule revision/query, second cold reopen. No original stale-intent resend after process loss certified; no substitution of HEAD. Hot and post-reopen idempotent retry with original in-process formation is covered by existing live fixtures. No full crash matrix for exact sum or all new structural/nonproduct operators yet.

## Final tests
| Verification | Result |
|---|---|
| V5 test build | PASS |
| V5 I0019 scoped suite | 8 PASS, 2 ignored baseline-only |
| Historical prefix proof | 12/12 |
| Nested ref SIGKILL | 36/36 |
| Exact sum live | 18/18 |
| Exact sum exhaustion | 3/3 |
| Historical Γ regression | 15 PASS |
| V5 CONT1148 ordered capsule / ingress I0013 | 1 PASS / 4 PASS, 3 baseline-only ignored |
| Final H runtime | 28 PASS, 137 real SIGKILL markers |
| Final workspace all-target | PASS |

All live historical checkpoints in I remain fail-closed (`historical checkpoint requires exact occurrence Γ beyond migration-only history`). Source historical content proof is not permission to destructively prune; lower durability admission must consume independently sealed exact guarded mixed/archival authority. Do not remove operator guard or revive full model fallback. No new H B1 pin/transfer/release implementation, Q product owner, arbitrary recursive capsule or full writer-pause proof. No full workspace test suite, no N4096/SQLite benchmark this cycle. No new allocator census; exact sum uses existing accumulator, cost envelope is admission resource accounting, not measured alloc timing.

## Completed exits (including failures)
| Run | Exit | Last test result |
|---|---:|---|
| build-v1 | 0 |  |
| build-v2 | 0 |  |
| build-v2.failed | 101 |  |
| build-v3 | 0 |  |
| build-v4 | 0 |  |
| build-v5 | 0 |  |
| check | 0 |  |
| v1-i19 | 0 | test result: ok. 4 passed; 0 failed; 2 ignored; 0 measured; 1459 filtered out; finished in 18.84s |
| v1-ingress-reg | 0 | test result: ok. 4 passed; 0 failed; 3 ignored; 0 measured; 1458 filtered out; finished in 15.82s |
| v1-old-ordered | 0 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1464 filtered out; finished in 2.86s |
| v2-crash | 0 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1465 filtered out; finished in 2.47s |
| v2-prefix | 101 | test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1465 filtered out; finished in 0.10s |
| v3-gamma | 0 | test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 1451 filtered out; finished in 3.19s |
| v3-prefix | 0 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1465 filtered out; finished in 4.04s |
| v4-gamma | 0 | test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 1453 filtered out; finished in 2.74s |
| v4-i19 | 0 | test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1458 filtered out; finished in 27.74s |
| v4-sum | 0 | test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1466 filtered out; finished in 4.47s |
| v5-gamma | 0 | test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 1453 filtered out; finished in 3.70s |
| v5-h-suite | 0 | test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1440 filtered out; finished in 37.80s |
| v5-i19 | 0 | test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1458 filtered out; finished in 30.59s |
| v5-ingress-reg | 0 | test result: ok. 4 passed; 0 failed; 3 ignored; 0 measured; 1461 filtered out; finished in 14.94s |
| v5-old-ordered | 0 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1467 filtered out; finished in 2.55s |
| v5-workspace | 0 |  |

V2 first compile failed on test-only durable receipt field (`obs.capsule` vs `obs.query`); corrected. V2 prefix historical proof passed source-issued checks then failed cold CPH1 index rebuild, fixed V3. Logs retained.
