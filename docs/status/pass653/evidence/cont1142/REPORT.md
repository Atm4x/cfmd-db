# CONT1142 — exact typed structural coordinates
UTC start 2026-11-29T14:49:47+00:00; packaging 2026-11-29T15:09:26.798190+00:00; elapsed 0:19:39.798190. Rust 1.100.0 offline locked. Canonical production version V3; V4 adds tests only.

## Completed inherited structural Difference matrices
On unchanged CONT1141 saved binary: missing three nested rank-cut migrations, three positive structural Union/Union migrations, and twelve nested rank-cut SIGKILL boundaries all passed. Combined with CONT1141 this completes those scoped 12/12 migration and 15/15 crash matrices. This is not a universal proof of arbitrary structural composition.

## Changes
- Exact reversible word codec for Unit, Bool, I64, F64Bitwise (F64Total ordering). Domain validation at compile time; no cross-domain comparison. IEEE sign and NaN payloads preserved. Physical B1 words decoded at output boundary. Current checkpoint rejects invalid typed words. No new output-sized owner.
- Existing specialized I64 direct owners remain selected for their existing scope; typed Join/Difference uses structural graph owner. No SQL fallback.
- Fixed scalar suite: two mixed typed materializations in each migration, finite independent coordinate/row oracle, hidden retries, cold reopen, compaction, all storage profiles, N4096 and killpoint campaign.
- TextExact/TextBinary: collision-free append-only owner-local persistent symbol dictionary, shared across epochs; encode only added atoms per epoch, compare independently reconstructed current physical scans by decoded typed values. Entity ID codecs are not admitted; lifecycle verification outstanding. Dictionary reclamation not implemented.

## Results (completed exits only, explicitly versioned)
- baseline-crash-0-after_commit: exit 0; CONT1137_RANK_CRASH kind=6 mode=0 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 14.80s | real 14.81
- baseline-crash-0-after_prepare: exit 0; CONT1137_RANK_CRASH kind=6 mode=0 point=after_prepare PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 13.71s | real 13.71
- baseline-crash-1-after_commit: exit 0; CONT1137_RANK_CRASH kind=6 mode=1 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 15.45s | real 15.46
- baseline-crash-1-after_prepare: exit 0; CONT1137_RANK_CRASH kind=6 mode=1 point=after_prepare PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 14.01s | real 14.01
- baseline-crash-1-before_prepare: exit 0; CONT1137_RANK_CRASH kind=6 mode=1 point=before_prepare PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 13.68s | real 13.68
- baseline-crash-1-extent_reserved: exit 0; CONT1137_RANK_CRASH kind=6 mode=1 point=extent_reserved PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 12.40s | real 12.40
- baseline-crash-1-extent_staged: exit 0; CONT1137_RANK_CRASH kind=6 mode=1 point=extent_staged PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 12.43s | real 12.44
- baseline-crash-2-after_commit: exit 0; CONT1137_RANK_CRASH kind=6 mode=2 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 14.36s | real 14.36
- baseline-crash-2-after_prepare: exit 0; CONT1137_RANK_CRASH kind=6 mode=2 point=after_prepare PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 13.17s | real 13.17
- baseline-crash-2-before_prepare: exit 0; CONT1137_RANK_CRASH kind=6 mode=2 point=before_prepare PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 13.73s | real 13.73
- baseline-crash-2-extent_reserved: exit 0; CONT1137_RANK_CRASH kind=6 mode=2 point=extent_reserved PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 14.04s | real 14.04
- baseline-crash-2-extent_staged: exit 0; CONT1137_RANK_CRASH kind=6 mode=2 point=extent_staged PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 13.09s | real 13.09
- baseline-deep-2-0-0: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=2 staged=false passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 35.62s | real 35.67
- baseline-deep-2-1-0: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 36.09s | real 36.14
- baseline-deep-2-1-1: exit 0; CONT1137_RANK_RUNTIME kind=6 mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 13.97s | real 13.97
- baseline-positive-2-0-1: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=2 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 99.31s | real 99.31
- baseline-positive-2-1-0: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 81.58s | real 81.59
- baseline-positive-2-1-1: exit 0; CONT1137_RANK_RUNTIME kind=4 mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 99.61s | real 99.62
- build1: exit 0
- build2: exit 0
- build3: exit 0
- build4: exit 0
- check1: exit 0
- check3: exit 0
- profile-print: exit 0
- profile-record: exit 0; test tests::cont1142_typed_large_runtime ... CONT1142_TYPED_LARGE before=(6144, 4194304, 344208, 4194304) after=(14336, 8388608, 458944, 8388608) births=4194304 ranges=2048 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 5.81s
- strace: exit 0; CONT1142_TYPED_LARGE before=(6144, 4194304, 344208, 4194304) after=(14336, 8388608, 458944, 8388608) births=4194304 ranges=2048 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 3.33s
- text-profile-print: exit 0
- text-profile-record: exit 0; test tests::cont1142_text_large_runtime ... CONT1142_TEXT_LARGE before=(6144, 4194304, 344250, 4194304) after=(14336, 8388608, 458994, 8388608) births=4194304 ranges=2048 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1292 filtered out; finished in 6.35s
- text-strace: exit 0; CONT1142_TEXT_LARGE before=(6144, 4194304, 344250, 4194304) after=(14336, 8388608, 458994, 8388608) births=4194304 ranges=2048 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1292 filtered out; finished in 3.31s
- typed-one: exit 0; test tests::cont1142_typed_one ... CONT1142_TYPED_RUNTIME mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1283 filtered out; finished in 0.70s | real 0.70
- v1-cont1142_typed_passthrough: exit 0; CONT1142_TYPED_RUNTIME mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1283 filtered out; finished in 3.38s | real 3.38
- v1-cont1142_typed_transformed: exit 0; CONT1142_TYPED_RUNTIME mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1283 filtered out; finished in 3.29s | real 3.30
- v2-cont1142_typed_crash_matrix: exit 0; CONT1142_TYPED_CRASH mode=2 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 4.13s | real 4.13
- v2-cont1142_typed_large_runtime: exit 0; test tests::cont1142_typed_large_runtime ... CONT1142_TYPED_LARGE before=(6144, 4194304, 344208, 4194304) after=(14336, 8388608, 458944, 8388608) births=4194304 ranges=2048 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 3.13s | real 3.13
- v2-cont1142_typed_one: exit 0; test tests::cont1142_typed_one ... CONT1142_TYPED_RUNTIME mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 0.68s | real 0.68
- v2-cont1142_typed_passthrough: exit 0; CONT1142_TYPED_RUNTIME mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 3.80s | real 3.80
- v2-cont1142_typed_transformed: exit 0; CONT1142_TYPED_RUNTIME mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 3.56s | real 3.57
- v2-reg-cont1126: exit 0; test runtime_impl::cont1126_join_coordinate_tests::cont1126_finite_global_surplus_coordinates ... CONT1126_GLOBAL_SURPLUS_ORACLE transitions=19600 | test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 6.74s | real 6.77
- v2-reg-cont1127: exit 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1280 filtered out; finished in 6.81s | real 6.81
- v2-reg-cont1131_tree_signed_fifo_oracle: exit 0; test runtime_impl::cont1131_tree_oracle::cont1131_tree_signed_fifo_oracle ... TREE_GRAPH_ORACLE cyclic=false transitions=3240 signed_sections=6480 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 3.04s | real 3.04
- v2-reg-cont1132_graph_signed_fifo_oracle: exit 0; test runtime_impl::cont1131_tree_oracle::cont1132_graph_signed_fifo_oracle ... TREE_GRAPH_ORACLE cyclic=true transitions=3240 signed_sections=6480 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 1.32s | real 1.33
- v2-reg-cont1141_nested_rank_large_runtime: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 3.34s | real 3.34
- v3-all-targets: exit 0
- v3-cont1132_graph_signed_fifo_oracle: exit 0 (empty filter, NOT a test pass); test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1290 filtered out; finished in 0.00s | real 0.00
- v3-cont1141_nested_rank_large_runtime: exit 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 3.54s | real 3.54
- v3-cont1142_text_passthrough: exit 0; CONT1142_TEXT_RUNTIME mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 4.08s | real 4.09
- v3-cont1142_text_transformed: exit 0; CONT1142_TEXT_RUNTIME mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 3.70s | real 3.71
- v3-cont1142_typed_crash_matrix: exit 0; CONT1142_TYPED_CRASH mode=2 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 4.12s | real 4.13
- v3-cont1142_typed_large_runtime: exit 0; test tests::cont1142_typed_large_runtime ... CONT1142_TYPED_LARGE before=(6144, 4194304, 344208, 4194304) after=(14336, 8388608, 458944, 8388608) births=4194304 ranges=2048 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 3.15s | real 3.15
- v3-cont1142_typed_passthrough: exit 0; CONT1142_TYPED_RUNTIME mode=2 staged=true passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 3.64s | real 3.64
- v3-cont1142_typed_transformed: exit 0; CONT1142_TYPED_RUNTIME mode=2 staged=true passthrough=false PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 3.55s | real 3.57
- v3-reg-cont1123: exit 0; test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1286 filtered out; finished in 38.84s | real 38.84
- v3-reg-cont1126: exit 0; test runtime_impl::cont1126_join_coordinate_tests::cont1126_finite_global_surplus_coordinates ... CONT1126_GLOBAL_SURPLUS_ORACLE transitions=19600 | test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1283 filtered out; finished in 7.12s | real 7.12
- v3-reg-cont1127: exit 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1283 filtered out; finished in 6.78s | real 6.78
- v3-reg-cont1134_structural_choice_large_runtime: exit 0 (empty filter, NOT a test pass); test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1290 filtered out; finished in 0.00s | real 0.00
- v3-reg-cont1141_prepared_graph_oracle: exit 0 (empty filter, NOT a test pass); test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1290 filtered out; finished in 0.00s | real 0.00
- v3-text-one: exit 0; test tests::cont1142_text_one ... CONT1142_TEXT_RUNTIME mode=0 staged=false passthrough=true PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1289 filtered out; finished in 0.62s
- v4-cont1142_text_crash_matrix: exit 0; CONT1142_TEXT_CRASH mode=2 point=after_commit PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1292 filtered out; finished in 3.95s | real 3.95
- v4-cont1142_text_large_runtime: exit 0; test tests::cont1142_text_large_runtime ... CONT1142_TEXT_LARGE before=(6144, 4194304, 344250, 4194304) after=(14336, 8388608, 458994, 8388608) births=4194304 ranges=2048 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1292 filtered out; finished in 3.26s | real 3.26
- word-oracle: exit 0; CONT1142_WORD_ORACLE words=20010 PASS | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 404 filtered out; finished in 0.02s

## Heaptrack: exact F64 N4096 (not isolated latency)
```text
total runtime: 5.81s.
calls to allocation functions: 3580364 (616560/s)
temporary memory allocations: 197888 (34077/s)
peak heap memory consumption: 15.57M
peak RSS (including heaptrack overhead): 98.39M
```

## Heaptrack: TextExact N4096 (not isolated latency)
```text
total runtime: 6.35s.
calls to allocation functions: 3580374 (564104/s)
temporary memory allocations: 197857 (31173/s)
peak heap memory consumption: 15.45M
peak RSS (including heaptrack overhead): 98.79M
```

## Limits
PASS653 6/7, zero downtime 13/17. Exact scalar support is not arbitrary semantic equivalence. Non-injective representatives, compound and recursive types, nested Set/Aggregate, universal quotient complexity, lineage after WAL pruning and bounded writer pause remain open. No new SQLite N4096 measurements. No blanket compatibility guarantee for earlier checkpoint formats. No I/H changes or cumulative MAIN patch.
