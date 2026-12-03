# CONT1134 — Structural Choice/Product

Baseline CONT1133; Rust 1.100.0. MAIN modifies canonical sources, no cumulative patch.

Structural compiler lowers arbitrary nonempty-output I64Exact Bag Scan/Project/Union/JoinEq/FilterEqColumns/FilterEqConst/FilterOrderConst expressions with product Union into one equality graph. Choice axes precede both branches, inactive physical axes have one neutral coordinate, and deterministic mux factors merge output origins. Dead muxes are removed. Qualified receipts return only active physical B1 handles with absolute AST leaf ordinals. The same PayloadChronology1130 provides FIFO and signed publication. CFJP1134 stores physical role history; virtual controls are deterministically rederived on import.

Limits: requires all leaf columns I64Exact; no universal sub-Cartesian complexity of elimination/signature interactions, no arbitrary AntiJoin/Difference, no bounded writer pause or historical proof after WAL pruning. For structural ranges left() refers to the first physical coordinate at rank zero; right_arity() is a leaf-count upper bound, not a fixed occurrence arity.

## Actual checks
- all-targets.log: INCOMPLETE
- campaign-driver.log: INCOMPLETE
- campaign-final-driver.log: INCOMPLETE
- campaign-parallel-driver.log: INCOMPLETE
- check.log: 0
- query-check.log: 0
- reg-cont1126_.log: 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1227 filtered out; finished in 6.08s
- reg-cont1127_.log: 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1227 filtered out; finished in 5.24s
- reg-cont1128_.log: 0; test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 1218 filtered out; finished in 12.97s
- reg-cont1129_.log: 0; test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1225 filtered out; finished in 7.87s
- reg-cont1130_.log: 0; test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1227 filtered out; finished in 19.20s
- reg-cont1131_tree.log: INCOMPLETE
- reg-cont1133_union.log: 0; test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1228 filtered out; finished in 16.14s
- structural-crash.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1233 filtered out; finished in 81.35s
- structural-first-failure.log: 101; test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1233 filtered out; finished in 0.18s
- structural-large.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1233 filtered out; finished in 14.30s
- structural-passthrough.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1233 filtered out; finished in 45.42s
- structural-transformed.log: 0; test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1233 filtered out; finished in 60.29s
- test-build.log: 101
- test-build2.log: 0
- test-build3.log: 0

Initial test build failed due to a missing test-fixture field; initial runtime seed passed both exact ordered output comparisons but durable issuer rejected product Union grammar. Both corrections are in this source. No fresh SQLite matrix.

Repro: `cargo test --offline --locked -p kernel-plan --lib --features allocation-probe cont1134_structural -- --nocapture --test-threads=1`; `cargo check --offline --locked --workspace --all-targets`. Rust 1.100.0, jobs=1, debug=0 for test/dev.
