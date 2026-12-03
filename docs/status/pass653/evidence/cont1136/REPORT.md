# CONT1136 — factorized left Difference

UTC start 2026-11-29T04:20:10+00:00; report 2026-11-29T04:40:02.993726+00:00; elapsed 0:19:52.993726.

Baseline CONT1135. Rust 1.100.0 offline locked. One canonical source owner; no cumulative MAIN patch.

Rank-cut Difference supports a product/Union/negative left expression whose complete projected equivalence class originates in a single structural role, and a factorized right expression. Compute per-class cancellation by capped sparse sum-product counts, select the first survivor by lexicographic prefix bisection, split each original axis at cutoff boundaries, and compose deterministic suffix guards using disjoint dyadic interval covers. Each guard admits a unique path for an accepted physical coordinate. Original physical scans are the only persisted authority; derived slices, class maps and interval factors are reconstructed on recovery. The previous input-sized linear-left Difference remains a specialization within the same structural owner. CFJP1136 replaces CFJP1135 without backward compatibility.

Storage of guard factors is O(sum_i (C+B_i) log(B_i+1)) for C input-bounded classes and B_i cut bins per axis, in addition to copied input axes. It does not enumerate left output tuples. Sparse elimination may still build large intermediate factors; no universal time/space bound is claimed. Multi-origin output-class domains remain unsupported. Both counts saturated at 2^64 are rejected rather than guessed. More general typed equivalence, aggregates/Set compositions, durable lineage pruning, and bounded writer pause remain open. Transformed migration and structural regression campaigns were stopped at the wall-clock limit (signal 15, not an assertion failure). A fresh SQLite matrix was not run.

## Actual checks
- all-targets.log: 0
- check.log: 0
- driver-final.log: INCOMPLETE
- driver-first.log: INCOMPLETE
- driver-query.log: INCOMPLETE
- dyadic.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 6.48s
- final-rank-large.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 4.65s ; test tests::cont1136_rank_large_runtime ... CONT1136_RANK_LARGE before=(24584, 0, 786784, 0) after=(45096, 12578815, 786856, 12578815) cancelled=4198401 births=12578815 ranges=1
- final-rank-one.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 142.51s ; test tests::cont1136_rank_one ... CONT1136_RANK_RUNTIME mode=0 staged=false passthrough=true PASS
- final-rank-transformed.log: 143
- kernel-query.log: 0; test result: ok. 383 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 11.43s
- rank-domains.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 5.70s ; CONT1136_RANK_LARGE before=(24584, 0, 786784, 0) after=(45096, 12578815, 786856, 12578815) cancelled=4198401 births=12578815 ranges=1
- rank-large-first.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1249 filtered out; finished in 4.29s ; test tests::cont1136_rank_large_runtime ... CONT1136_RANK_LARGE before=(24582, 0, 786784, 0) after=(45078, 12578815, 786856, 12578815) cancelled=4198401 births=12578815 ranges=1
- rank-one.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1249 filtered out; finished in 77.65s ; test tests::cont1136_rank_one ... CONT1136_RANK_RUNTIME mode=0 staged=false passthrough=true PASS
- rank-profile-print.log: 0
- rank-profile-record.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 7.71s ; test tests::cont1136_rank_large_runtime ... CONT1136_RANK_LARGE before=(24584, 0, 786784, 0) after=(45096, 12578815, 786856, 12578815) cancelled=4198401 births=12578815 ranges=1
- rank-strace.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 5.32s ; CONT1136_RANK_LARGE before=(24584, 0, 786784, 0) after=(45096, 12578815, 786856, 12578815) cancelled=4198401 births=12578815 ranges=1
- reg-anti-large.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 8.59s
- reg-difference-full.log: 0; test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1246 filtered out; finished in 33.18s
- reg-difference-large.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 5.09s
- reg-difference-prefix.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1250 filtered out; finished in 0.00s
- reg-structural.log: 143
- reg-union.log: 0; test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1245 filtered out; finished in 13.83s
- test-build.log: 0
- test-build2.log: 0

## Profile: new N4096 product-left Difference (not an A/B time comparison)
total runtime: 7.72s.
calls to allocation functions: 978501 (126798/s)
temporary memory allocations: 40694 (5273/s)
peak heap memory consumption: 22.40M
peak RSS (including heaptrack overhead): 107.01M

Native allocator vectors for rank cuts, axes, and selected coordinates; metadata allocator inside sparse elimination. BTreeMap nodes and Arc control blocks remain Global. Repeated elimination for deterministic structural factors is a latency bottleneck; decode_role1129 also allocates per input occurrence.

Repro: `cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1136_rank -- --nocapture --test-threads=1`; `cargo check --offline --locked --workspace --all-targets`. New dedicated crash matrix is in source, not a claimed completed campaign unless its log exists with exit 0.
