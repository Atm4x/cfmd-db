# CONT1146 — guarded recursive values and factorized first witness

Canonical V6. Rust 1.100.0, offline locked. Recorded start 2026-11-29T16:54:53Z; packaging 2026-11-29T17:14:41.263049+00:00; recorded interval 1188s. PASS653 6/7; zero downtime 13/17. V3 production and durability grammar identical to V4/V5/V6; subsequent changes are tests only.

## Production changes
- Compile closed, guarded recursive Mu/Var structural types without expanding the recursive type. TypeScope1146 resolves a Var by its lexical binder, and ClassTransform1144 stores a finite transform with a de Bruijn distance. A recursive value is traversed through its finite constructors. Raw identity is still reversible; exact classes can reuse the raw word, noninjective classes normalize finite values using the lexical scope. Duplicate active type binder names are conservatively rejected; no arbitrary recursion depth/stack bound claimed. Nested outer/inner binder references tested against independent registry canonical equivalence keys.
- Native first-witness factor for `PromoteToBag(Distinct(...))` over direct Scan/Join/Project/Filter graph (at least two direct scan axes). Every cross-axis equality except the activation gate must be determined by the projected semantic class on both ends. A raw coordinate determines all its semantic annotations; a finer class determines a coarser annotation. Local scan predicates and local equalities applied before first-witness selection. The local key is the tuple of projected class coordinates on each axis. Choose the first physical occurrence in B1 logical order per local class, using a transient allocator-aware PersistentOrdSet. No global set of output combinations. No claim for hidden join keys, arbitrary derived axes, or unpromoted Set.
- Correctness for this scope: fixing a projected output class fixes every cross-axis predicate, so its witnesses form the Cartesian product of surviving local class fibers, or the empty set. The lexicographically first witness is the tuple of local first occurrences. This preserves the original row and qualified B1 coordinates, not a folded replacement. The local witness owner is bounded by input scan cardinalities; the existing graph counting machinery is still responsible for counting/rank selection. No universal intermediate complexity claim. The raw atom dictionary remains append-only, including atoms not chosen as witnesses.
- Checkpoint issuer admits the syntactic promoted Distinct join shape. The native compiler still checks the factor scope; recovery reconstructs and validates the same typed graph with source-bound query and physical image. No generic unsupported-plan bypass. Historical selected rows keep FIFO identity when the class count does not change. No backward compatibility guarantee.

## Validation
V1 recursive storage/comparison, 9 migrations (exact/folded and aligned bilateral on all three storage profiles), 15 SIGKILL boundaries. V2 first witness compiled but failed durable genesis admission, despite initial finite oracle equality. V3 fixes checkpoint grammar, passes first-witness 6 migrations, 15 SIGKILL boundaries, initial N4096, recursive reruns and 24 inherited migration scenarios. V4 adds negative hidden-key case, two lexical binders (9 pairwise key cases), nested recursive live/historical 128-bit lifecycle (dangling deny, partial deletion deny, atomic deletion, historical ID, cold reopen and compaction), and scalar lifecycle regression. V5 adds three-axis cyclic first witness with scan filter, finite update, coordinate oracle and recovery. The exhaustive N4096 range coordinate read attempt was stopped after over 90 seconds (exit and stop record in raw evidence). V6 tests the same mutation, all range masses, and three sampled range coordinates instead of performing thousands of repeated rank selections. Production code unchanged. The likely bottleneck is repeated TreeRank1131::select prefix signature rebuild; this is a code-inspection hypothesis, not a sampled stack result. The slow exhaustive receipt path is not certified or fixed.

N4096 on V6 (sampled coordinate reads): CONT1146_WITNESS_LARGE input_mass=16777216 before=(4096, 4194304, 346092, 4194304) after=(8193, 4196352, 346326, 4196352) births=2048 ranges=2048 PASS. Peak RSS 95952 KiB; full instrumented test 5.04s, not isolated query latency. Allocation domain census in RAW EVIDENCE; per-axis first_witness1146_scan phases include all scan allocations in scope, not just the set. External heaptrack/strace/perf not present.

## Test exits
| Run | Exit | Evidence |
|---|---:|---|
| build-v2 | 0 | 0 marked passes;  |
| build-v3 | 0 | 0 marked passes;  |
| build-v4 | 0 | 0 marked passes;  |
| build-v5 | 0 | 0 marked passes;  |
| build-v6 | 0 | 0 marked passes;  |
| build | 0 | 0 marked passes;  |
| check | 0 | 0 marked passes;  |
| v1-cont1144_semantic_migration_matrix | 0 | 11 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1320 filtered out; finished in 8.73s |
| v1-cont1145_aligned_bilateral_migration | 0 | 5 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1320 filtered out; finished in 33.00s |
| v1-cont1145_unordered_migration_matrix | 0 | 5 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1320 filtered out; finished in 6.35s |
| v1-cont1146_recursive_comparison | 0 | 0 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1320 filtered out; finished in 0.36s |
| v1-cont1146_recursive_crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1320 filtered out; finished in 25.46s |
| v1-cont1146_recursive_migration | 0 | 8 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1320 filtered out; finished in 21.47s |
| v1-cont1146_recursive_storage | 0 | 0 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1320 filtered out; finished in 0.27s |
| v2-witness-one | 101 | 0 marked passes; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1322 filtered out; finished in 0.03s |
| v3-cont1144_semantic_migration_matrix | 0 | 12 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 9.40s |
| v3-cont1145_aligned_bilateral_migration | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 34.42s |
| v3-cont1145_unordered_migration_matrix | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 6.11s |
| v3-cont1146_first_witness_crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 3.22s |
| v3-cont1146_first_witness_migration | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 2.65s |
| v3-cont1146_recursive_crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 25.90s |
| v3-cont1146_recursive_migration | 0 | 9 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 22.54s |
| v3-witness-large | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 4.10s |
| v3-witness-one | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1324 filtered out; finished in 0.07s |
| v4-cont1143_entity_identity_and_lifecycle | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1327 filtered out; finished in 0.09s |
| v4-cont1146_first_witness_hidden_key_rejected | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1327 filtered out; finished in 0.00s |
| v4-cont1146_nested_binders | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1327 filtered out; finished in 0.00s |
| v4-cont1146_nested_entity_lifecycle | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1327 filtered out; finished in 0.10s |
| v5-cont1146_first_witness_crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 2.58s |
| v5-cont1146_first_witness_hidden_key_rejected | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 0.00s |
| v5-cont1146_first_witness_migration | 0 | 6 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 2.48s |
| v5-cont1146_nested_binders | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 0.00s |
| v5-cont1146_nested_entity_lifecycle | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 0.10s |
| v5-cont1146_recursive_crash | 0 | 15 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 28.42s |
| v5-cont1146_recursive_migration | 0 | 9 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 24.59s |
| v5-cyclic | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 0.04s |
| v5-witness-large | 143 | 0 marked passes;  |
| v6-witness-large | 0 | 1 marked passes; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1328 filtered out; finished in 5.04s |
| witness-check | 0 | 0 marked passes;  |

## Remaining blockers
Nonaligned bilateral quotient is not closed. A right partition may combine coordinates belonging to several left axes; the right frequency cannot be assigned to one local left class. For direct product partitions with all predicates determined by projected class, the exact threshold remains r1*a2+r2 >= b1(overlap)*b2(overlap), but both right factors are functions of mixed-axis projections. A possible next cutover is a factor graph of overlap keys with explicit zero-frequency completion and a deterministic arithmetic circuit for threshold; prove the counting/rank algorithm does not reconstruct the Cartesian signature census. For predicates depending on hidden columns one needs a joint right count, not a product of local counts. Do not relax the guard without a correct native representation and independent oracle. General relational Set/Group/Aggregate and arbitrary Query rewrite, history after WAL pruning, universal bounded writer pause remain open. Nested live refs validated in scoped finite commit/checkpoint path, not full migration/crash matrix. No I/H merge, no SQL fallback, no Legacy/Obsolete changes. Full workspace suite not run; no new SQLite N4096 comparison.
