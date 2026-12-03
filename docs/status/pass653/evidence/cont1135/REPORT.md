# CONT1135 — Structural negative operators

Baseline CONT1134. Rust 1.100.0, offline locked, native allocator domains, canonical source only.

AntiJoin compiles a right probe into retained-key sparse elimination; right-side multiplicity contributes existence only, and right output coordinates are constrained to a deterministic neutral unit in the main graph. Nested right probes, filters and union/product expressions use the same structural owner. Difference supports a single left Scan with unary Filter/Project, a factorized right expression, and exact left-class prefix cancellation via indexed right-class counts. The derived selection axis retains original B1 handles; physical history is persisted and derived controls are reconstructed. Fixed probe axes are excluded from active tree rank tables. CFJP1135 replaces CFJP1134.

Limits: arbitrary product/Union left Difference, non-I64 equivalence, Set/aggregate compositions, universal elimination and signature-combination bounds, historical lineage after WAL pruning, bounded writer pause remain open. Derived Difference selection is input-sized, not an arbitrary output-sized owner. The right count may require repeated elimination per distinct left class. Explicit row output remains enumerative. New tests added after production freeze; test-build2 proves the unchanged production source. No fresh SQLite release matrix.

## Actual checks
- all-targets.log: 0
- anti-domains.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 5.24s ; CONT1135_NEGATIVE_LARGE difference=false before=(16386, 0, 721152, 0) after=(32771, 16777216, 721256, 16777216) births=16777216 ranges=4096
- anti-large.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1238 filtered out; finished in 6.47s
- anti-passthrough.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1238 filtered out; finished in 29.24s
- anti-profile-print.log: 0
- anti-profile-record.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 20.27s ; test tests::cont1135_anti_large_runtime ... CONT1135_NEGATIVE_LARGE difference=false before=(16386, 0, 721152, 0) after=(32771, 16777216, 721256, 16777216) births=16777216 ranges=4096
- anti-transformed-first.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1238 filtered out; finished in 41.06s
- check.log: 0
- check2.log: 0
- difference-crash.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 7.84s
- difference-domains.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 4.11s ; CONT1135_NEGATIVE_LARGE difference=true before=(16387, 0, 753968, 0) after=(36868, 16777216, 754072, 16777216) births=16777216 ranges=1
- difference-prefix.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1243 filtered out; finished in 0.01s
- difference-profile-print.log: 0
- difference-profile-record.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 6.09s ; test tests::cont1135_difference_large_runtime ... CONT1135_NEGATIVE_LARGE difference=true before=(16387, 0, 753968, 0) after=(36868, 16777216, 754072, 16777216) births=16777216 ranges=1
- difference-strace.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 4.60s ; CONT1135_NEGATIVE_LARGE difference=true before=(16387, 0, 753968, 0) after=(36868, 16777216, 754072, 16777216) births=16777216 ranges=1
- driver-extra.log: INCOMPLETE
- driver-final.log: INCOMPLETE
- driver-first.log: INCOMPLETE
- driver-profile.log: INCOMPLETE
- final-anti-crash.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 44.65s
- final-anti-large.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 7.10s ; test tests::cont1135_anti_large_runtime ... CONT1135_NEGATIVE_LARGE difference=false before=(16386, 0, 721152, 0) after=(32771, 16777216, 721256, 16777216) births=16777216 ranges=4096
- final-anti-passthrough.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 25.40s
- final-anti-transformed.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 44.15s
- final-difference-large.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 5.29s ; test tests::cont1135_difference_large_runtime ... CONT1135_NEGATIVE_LARGE difference=true before=(16387, 0, 753968, 0) after=(36868, 16777216, 754072, 16777216) births=16777216 ranges=1
- final-difference-passthrough.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 7.34s
- final-difference-transformed.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1241 filtered out; finished in 10.17s
- reg-cont1130_.log: INCOMPLETE
- reg-cont1131_tree.log: 0; test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1231 filtered out; finished in 58.27s
- reg-cont1132_graph.log: 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1235 filtered out; finished in 107.22s
- reg-cont1133_union.log: 0; test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1236 filtered out; finished in 7.09s
- reg-cont1134_structural.log: 0; test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1237 filtered out; finished in 132.28s
- test-build.log: 0
- test-build2.log: 0
- test-build3.log: 0

## Profiles (same N4096 cardinality, different queries; not A/B latency comparison)
### anti
total runtime: 20.28s.
calls to allocation functions: 5550236 (273720/s)
temporary memory allocations: 243516 (12009/s)
peak heap memory consumption: 12.84M
peak RSS (including heaptrack overhead): 95.51M
### difference
total runtime: 6.09s.
calls to allocation functions: 671170 (110118/s)
temporary memory allocations: 120247 (19728/s)
peak heap memory consumption: 14.39M
peak RSS (including heaptrack overhead): 96.40M

Heaptrack identifies repeated factor construction and sparse elimination in TreeRank1131::contribution as the major AntiJoin allocation cost. New payload vectors are allocator-aware; BTreeMap nodes still use Global.

Repro: `cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1135 -- --nocapture --test-threads=1`; `cargo check --offline --locked --workspace --all-targets`. jobs=1, dev/test debug=0.
