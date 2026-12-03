# CONT1148 — merged ingress/history and common-projection crossing fusion

Canonical V4. Rust 1.100.0 offline locked. UTC start 2026-11-29T17:40:05Z, packaging 2026-11-29T17:59:20.706473+00:00, elapsed 1156s. PASS653 6/7; zero downtime migration 13/17. I coarse 9/10, strict 2/10, local 11/13; H 5/10 scoped, H06 4/6, H06e 7/9 scoped, H09 7/8, H10 10/14. These are fixed acceptance counters, not estimated remaining effort. No gate promotion.

## Integration
Input canonical CONT1147 V4. Applied only final cumulative I0018/H0018 OWNED and GLUE, once; no sequential CUTOVER reapplication. 84 imported source paths (54 existing, 30 new), exact existing-path change set checked against original MAIN manifest before additional changes. Shared registration hunk resolved by appending all missing test includes; both rowless GLUE hunks applied. No Legacy/Obsolete/vendor edits, SQL fallback, compatibility shim or cumulative MAIN patch. Original role checklists, contracts, reports, next agents and H detail tracker preserved in cont1148 evidence. Original full evidence archives retained separately in RAW EVIDENCE for audit, not inside source ZIP.

| Patch | Paths | SHA256 |
|---|---:|---|
| I0018 OWNED | 34 | `ff4924175942e239cf3d3f6759264425115d9645ad069c9df4de93479eb9ccb1` |
| I0018 GLUE | 2 | `01f83a3d5d4788870d18bf3636c02a6fc14d606d893a7d0ab45903908a81b8b4` |
| H0018 OWNED | 48 | `8952620260cd89eb4f522258f010d911fce984d1bf0c12806174e2eb5366a365` |
| H0018 GLUE | 2 | `453c658ff9f9c6902e69478458ec592ef09a812a73fd46dd91c4ec2cb3fb9d4f` |

V1 workspace all targets and plan test build succeeded. I suite 64 pass/26 ignored (baseline-negative tests). H runtime V1 4 pass/24 fail due to stale CFJP1131 in production archive/replay-cut/release dispatch and test assertions; H0018 local storage pin suite passed 3 tests/42 SIGKILL. Corrected current CFJP1136 checks using `DurableCausalOutputImage416::is_key_product1136` and shared `KEY_PRODUCT_MAGIC` constant across actual encoder/validator, retention-partition, retention-cut, causal ledger and rowless owner/dispatch. Tests now verify actual current format, not legacy. Did not revive old wire format or weaken independent physical proof. V2 full H runtime 28/28, V4 repeated 28/28 and 137 crash markers. V4 H0018 durability 3/3, 42 markers. H08 remains partial, because these scoped tests are not whole lifecycle or power-loss recertification. I0018 full scoped runtime 5/5 tests (54 kill cases and 20 live cases), V4 full I suite 64 pass/26 ignored; no original stale retry after process loss certified. Historical checkpoint still blocked, as expected in I tests.

## Q — common-projection sparse crossing fusion
`StructuralDifference1136::bilateral_partitions1148` returns local factors and a vector of mixed factors. All crossing factors must have identical sorted distinct left-column origins on each axis. First-axis local factors are admitted only if determined by common x. Existing equality-closure, connected active predicate and direct scan constraints remain. `BilateralOverlap1147::new`: project existing right classes onto left alphabets, reject unequal values for repeated projected origins, sort/reduce point counts, intersect positive supports with checked multiplication, multiply first-axis local counts only for existing support, then build one disjoint dyadic complement. No Cartesian pair loop and no additional output-sized owner. Complexity for this construction is sort cost over realized right projections plus linear merge passes over support, local-factor lookup passes, and O((|X|+P)log |Y|) zero-cover geometry (P final positive points); threshold factor may still enumerate distinct frequency/rank signatures and prepared contraction may be expensive on general graphs. General nonaligned multiple-crossing partitions remain fail-closed, including four-cycle. B1/FIFO cancellation and raw representatives unchanged.

Fusion fixture includes two crossing factors on the same projection (distinct roles of one relation, second filter k=1), optional local x factor, nonuniform duplicates and absent points. Independent finite B1/row/FIFO and weighted receipt oracle; finite writes and hidden retries, 3 profiles x 2 materializations, cold reopen/compaction, 15 actual SIGKILL comparisons before/after cutover. N4096 diagonal case checks mass/stats through recovery and compaction, not full product enumeration or incremental large crossing. V2 production Q verified regressions CONT1145-1147; V3 added crash and large test only. V4 Q code identical to V2/V3, H unchanged from V2, I capsule extension below.

## I — ordered composite capsule (partial)
`migration_composite_shape1148` keeps the scalar path intact. Admits one Scan of ordered acyclic types Product/Sum/Option/Seq with scalar leaves other than live references, EqConst/EqColumns/Project/PromoteToBag, no nonempty prefix. Retains producer-proof guard. Tracks origin columns after projection, storage/predicate equivalences and constants. Pinned formation, HEAD and history rows measured using `checkpoint_value_encoded_len`, `semantic_value_work_estimate`, `canonical_eq_key_work_estimate` for storage and predicate keys (and predicate constants). Existing payload/extent/history/capsule comparison envelope and saturating rejection arithmetic reused. This is deterministic admission accounting, not exact CPU-cycle bound; repeated canonical domain validation, metadata allocations/registry work and all variable-width or nonlinear complexity not universally bounded. No new canonical payload owner. Fixture Product containing Seq<Option<Text>> and Sum<Text>, ASCII fold, duplicate projected column, HEAD and stale guard, unrelated suffix, conflict and ABA, no credit loss on rejection or hot/cold retry; both lease phases, 3 profiles, identity/transformed field (12 live cases). All recover via cold reopen; historical checkpoint remains blocked. No new capsule-specific crash or exhaustion matrix; Set/Bag/Map, recursive types, nested live IDs, order predicates, composite prefix and general multi-root/group proof remain out of scope. Original scalar prefixes retain existing checks.

## Stress (N4096)

v3-fusion-large:
```text
CONT1147_OVERLAP_LARGE_BUILD fusion=true n=4096 stats=(139272, 16773120, 1519728, 16773120) elapsed_ns=2624631869
CONT1147_OVERLAP_LARGE fusion=true n=4096 stats=(139272, 16773120, 1519728, 16773120) PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:26.32
	Maximum resident set size (kbytes): 336292
```

v4-fusion:
```text
CONT1147_OVERLAP_LARGE fusion=true n=4096 stats=(139272, 16773120, 1519728, 16773120) PASS
	Elapsed (wall clock) time (h:mm:ss or m:ss): 2:01.61
	Maximum resident set size (kbytes): 339904
```
V3 isolated fusion stress used allocation instrumentation (`CFMD_ALLOC_PHASES=1`), full runtime including recovery and compaction. V4 suite duration is not isolated stress latency. No external heaptrack/strace installed here, no SQLite comparison, no full workspace test suite. No universal performance guarantee.

## Completed exits (all, including unsuccessful exploratory checks)
| Run | Exit | Last test summary |
|---|---:|---|
| build-plan | 0 |  |
| build-v2 | 0 |  |
| build-v3 | 0 |  |
| build-v4 | 0 |  |
| check | 0 |  |
| compound-check | 0 |  |
| fusion-check | 0 |  |
| h0018-durability | 0 | test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 709 filtered out; finished in 1.25s |
| merged-h-suite | 101 | test result: FAILED. 4 passed; 24 failed; 0 ignored; 0 measured; 1426 filtered out; finished in 2.41s |
| merged-i-all | 0 | test result: ok. 64 passed; 0 failed; 26 ignored; 0 measured; 1364 filtered out; finished in 199.60s |
| merged-i0018 | 0 | test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1449 filtered out; finished in 11.47s |
| merged-main-aligned | 0 | test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1448 filtered out; finished in 81.08s |
| merged-main-first-witness | 0 | test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1448 filtered out; finished in 11.05s |
| merged-main-overlap | 0 | test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1449 filtered out; finished in 77.85s |
| v2-fusion | 0 | test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1454 filtered out; finished in 22.55s |
| v2-h-suite | 0 | test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1428 filtered out; finished in 36.11s |
| v2-i0018 | 0 | test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1451 filtered out; finished in 10.18s |
| v2-main-aligned | 0 | test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1450 filtered out; finished in 75.97s |
| v2-main-overlap | 0 | test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1451 filtered out; finished in 68.81s |
| v2-main-witness | 0 | test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1450 filtered out; finished in 10.80s |
| v3-empty-filter-crash | 0 | test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1456 filtered out; finished in 0.00s |
| v3-empty-filter-large | 0 | test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1456 filtered out; finished in 0.00s |
| v3-fusion-crash | 0 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1456 filtered out; finished in 69.66s |
| v3-fusion-large | 0 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1456 filtered out; finished in 26.32s |
| v3-i-all | 0 | test result: ok. 64 passed; 0 failed; 26 ignored; 0 measured; 1366 filtered out; finished in 200.45s |
| v4-compound | 0 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1457 filtered out; finished in 3.93s |
| v4-fusion | 0 | test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1454 filtered out; finished in 121.61s |
| v4-h-suite | 0 | test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1430 filtered out; finished in 41.80s |
| v4-h0018-durability | 0 | test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 709 filtered out; finished in 1.67s |
| v4-i-all | 0 | test result: ok. 64 passed; 0 failed; 26 ignored; 0 measured; 1368 filtered out; finished in 196.82s |
| v4-i0018 | 0 | test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1453 filtered out; finished in 9.88s |
| v4-workspace-check | 0 |  |

The two v3-empty-filter runs selected no tests because an older binary path was copied; not accepted as evidence. `v3-i-all` also used the V2 executable; V4 reruns the actual final source. The V1 merged-h-suite failure is preserved. `v4-fusion`, `v4-i-all`, `v4-h-suite`, `v4-h0018-durability`, `v4-compound` are the final scoped verification; historical MAIN aligned/overlap/witness regression matrices ran on V2.

## Remaining acceptance
See unified NEXT_AGENT for all I/H/Q residuals, preserved original I0019/H0019 and detailed trackers. Highest shared blocker is exact historical mixed guarded Γ and archived native Query/RowLocal source proof including virtual prefixes. Then actual rowless source-native B1 pin/transfer/release with staged partial publication and selective FIFO erasure; group COMMIT, retry original stale formation after process loss, composite/nonlinear producer capsule transport, general crossing contraction and relational Set/Group/Aggregate, actual bounded writer pause. No full historical mixed checkpoint or native rowless pin-transfer claim. No gauge change for partial work.
