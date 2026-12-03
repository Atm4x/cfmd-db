# CONT1170 — Hidden-key FirstWitness, ZDM #14

Start investigation UTC 2026-11-30T02:27:13+00:00, edit start 2026-11-30T02:30:31+00:00, pre-packaging 2026-11-30T02:46:17.500503+00:00, investigation-to-packaging 0:19:04.500503, edit-to-packaging 0:15:46.500503. Rust 1.100.0 offline locked jobs 2, unoptimized test profile debug=0, codegen units=256, incremental=0. Input last packaged CONT1168 plus actual retained CONT1169 cleanup. PASS653 6/7, ZDM 13/17, I strict 2/10, H 5/10. No gate promotion.

## Actual cutover

Active structural compiler `first_witness1146` now dispatches hidden equality keys to `first_witness_tree1170` when visible class keys do not determine all cross predicates. Supports `PromoteToBag(Distinct(Project(...)))` over a connected acyclic graph of typed Bag scans, with all visible columns on any single scan (including middle or last scan), local equalities and compound equality edges. Bottom-up messages keyed by boundary column tuple retain the lexicographically earliest full AST-order coordinate vector per boundary class. At the visible axis, one minimum vector per visible class; sort final witnesses in source occurrence order. Input scans are neutralized in output geometry and aligned derived witness slices share a synthetic rank while preserving actual leaf B1 handles. Existing determined-key native path remains an active specialization, not a compatibility adapter. No dense Join enumeration or SQL fallback. Uncertified hidden cyclic and multi-visible-axis shapes rejected. No new durable format; serialized original scan factors remain the sole source payload; derived witness slices reconstructed during cold decode. Unchanged scan owners can be reused. Changed witness within one semantic output class does not generate a new FIFO birth. NativeAllocation vectors tracked; BTreeMap nodes, Arc and some temporary standard allocations not included in native requested bytes. Work is proportional to input rows times tree/vector/key costs (including ordered-map lookup and sorting), not output mass; updates can rebuild messages, no touched-key bound or universal writer-pause guarantee.

## Evidence

- 111,132 independent finite nested-loop oracle cases: two three-axis tree shapes, every visible axis, local equality variants, exact ordered selected positions.
- Three storage profiles, five materializations (first/middle/last visible axis, nested Join, Union), exact signed delta / finite oracle, unchanged FIFO birth under witness changes, live interleaved source commits during transformed schema migration, cold checkpoint and compaction.
- 15 SIGKILL cases (3 profiles × extent_reserved, extent_staged, before_prepare, after_prepare, after_commit), exact recovered coordinates/revision. Negative unsupported hidden cycle and multi-visible-axis cases fail closed.
- N4096 per scan, 12,288 source rows, logical input Join mass 68,719,476,736. Geometry-only standalone: 4096 classes, 10.567 ms, 1,048,576 requested NativeAllocation bytes. Runtime standalone Directory: 32→33 classes, build 528.738 ms, commit 129.851 ms; exact one birth, then middle witness deletion with no semantic births/deaths, historical B1 preserved across cold checkpoint/compaction. Final combined test rerun under concurrency: geometry 13.963 ms, 1,893,536 bytes (shared allocation domain may include parallel test allocations, not isolated); runtime build 530.916 ms, commit 84.994 ms. Single runs, not ABBA, not RSS or whole-file disk size, not SQLite comparison.

## CONT1169 cleanup integrated

Actual unarchived prior-cycle changes preserved: reject checkpoint formats 1/2, semantic context 1/2, obsolete Carrier tags 6/7, and Directory manifests without issuer commitment. Issuer commitment mandatory on current paths. Full and compact current checkpoint encodings have active distinct producers; not old format fallback. No compatibility shims added. Legacy/vendor untouched. Prior full durability test invocation timed out (exit 124), not counted as complete; targeted exits below.

## Remaining ZDM work

#14 partial: general hidden multi-visible-axis/cyclic/crossing projections, arbitrary typed Set/Group/Aggregate, nested compositions and actual incremental work bounds. Next inspect the active compiler Group/Aggregate producer and general native quotient/reduction owner; no narrow operator variants unrelated to ZDM. #15 mixed/object/inverse/cascade and exact group credit exhaustion, whole-group FIFO parking and identity after retirement (ignored CONT1168 test remains); #16 integrated Q/I/H recovery; #17 capture/stage/validation/reclamation bounded work and progress. Preserve inherited H obligations as backlog, do not expand unrelated H06f. Full workspace test suite, SQLite comparison, universal bound not run/proven. Current test-only final additions verified by final-all.

## Source changes
- `crates/kernel-durability/src/checkpoint/revision_codec.rs`
- `crates/kernel-durability/src/checkpoint/source_native_codec.rs`
- `crates/kernel-durability/src/checkpoint/tests.rs`
- `crates/kernel-durability/src/metadata/revision_change_codec.rs`
- `crates/kernel-durability/src/store/foreign_install836.rs`
- `crates/kernel-durability/src/store/foreign_wire910.rs`
- `crates/kernel-durability/src/store/format_registry.rs`
- `crates/kernel-durability/src/store/manifest.rs`
- `crates/kernel-durability/src/store/metadata_storage.rs`
- `crates/kernel-durability/src/store/replication_facade.rs`
- `crates/kernel-durability/src/store/tests.rs`
- `crates/kernel-durability/src/store.rs`
- `crates/kernel-plan/src/runtime_impl/causal_rank_difference1136.rs`
- `crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs`
- `crates/kernel-plan/src/test_parts/cont1170_hidden_witness.rs`
- `crates/kernel-plan/src/tests.rs`
- `crates/kernel-query/src/lib.rs`
- `crates/kernel-query/src/structural_product1134.rs`

## Exact completed exits
- cont1169/check: exit 101
- cont1169/check2: exit 0
- cont1169/durability-checkpoint::tests: exit 0 — test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 703 filtered out; finished in 0.15s
- cont1169/durability-cont1034_: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 719 filtered out; finished in 0.06s
- cont1169/durability-cont1035_: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.12s
- cont1169/durability-cont1074_: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 719 filtered out; finished in 0.00s
- cont1169/durability-cont1169_: exit 0 — test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 717 filtered out; finished in 0.01s
- cont1169/durability-cont833_: exit 0 — test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 716 filtered out; finished in 0.07s
- cont1169/durability-full: exit 124
- cont1169/durability-group_commit: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 714 filtered out; finished in 0.03s
- cont1169/durability-pre_release_: exit 0 — test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 713 filtered out; finished in 0.01s
- cont1169/plan-cont1163_: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1557 filtered out; finished in 7.80s
- cont1169/plan-cont1166_: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1558 filtered out; finished in 30.17s
- cont1169/plan-cont1167_: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1562 filtered out; finished in 5.81s
- cont1169/plan-cont1168_group_: exit 0 — test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1556 filtered out; finished in 3.83s
- cont1169/plan-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1553 filtered out; finished in 26.72s
- cont1169/plan-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1535 filtered out; finished in 37.92s
- cont1170/build-general: exit 0
- cont1170/build-union: exit 0
- cont1170/build: exit 0
- cont1170/check: exit 0
- cont1170/final-all: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1564 filtered out; finished in 6.08s
- cont1170/final-cont1170_hidden_witness_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1568 filtered out; finished in 3.98s
- cont1170/final-cont1170_hidden_witness_dense_class_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1568 filtered out; finished in 0.03s
- cont1170/final-cont1170_hidden_witness_migration_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1568 filtered out; finished in 1.82s
- cont1170/final-cont1170_hidden_witness_runtime_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1568 filtered out; finished in 4.04s
- cont1170/final-cont1170_hidden_witness_tree_oracle: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1568 filtered out; finished in 0.46s
- cont1170/final-workspace-check: exit 0
- cont1170/reg-cont1144_semantic_migration_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1568 filtered out; finished in 7.82s
- cont1170/reg-cont1146_first_witness_: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1563 filtered out; finished in 5.48s
- cont1170/reg-cont1148_: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1564 filtered out; finished in 64.96s
- cont1170/reg-cont1163_: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1563 filtered out; finished in 6.81s
- cont1170/reg-cont1166_: exit 0 — test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1564 filtered out; finished in 16.62s
- cont1170/reg-cont1167_: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1568 filtered out; finished in 6.24s
- cont1170/reg-cont1168_group_: exit 0 — test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1562 filtered out; finished in 2.53s
- cont1170/reg-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1559 filtered out; finished in 17.65s
- cont1170/reg-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1541 filtered out; finished in 17.37s
- cont1170/union-cont1170_hidden_witness_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1569 filtered out; finished in 4.48s
- cont1170/union-cont1170_hidden_witness_migration_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1569 filtered out; finished in 1.55s
- cont1170/union-cont1170_hidden_witness_rejects_uncertified_crossing: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1569 filtered out; finished in 0.00s
- cont1170/workspace-check: exit 0

## Final targeted case evidence
```text
CONT1170_WITNESS_DENSE n=4096 input_join_mass=68719476736 classes=4096 ms=13.963 native_requested=1893536 PASS
CONT1170_WITNESS_CRASH mode=0 point=extent_reserved PASS
CONT1170_WITNESS_ORACLE cases=111132 PASS
CONT1170_WITNESS_CRASH mode=0 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=0 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=0 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=0 point=after_commit PASS
CONT1170_WITNESS_CRASH mode=1 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=1 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=1 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=1 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=1 point=after_commit PASS
CONT1170_WITNESS_CRASH mode=2 point=extent_reserved PASS
CONT1170_WITNESS_CRASH mode=2 point=extent_staged PASS
CONT1170_WITNESS_CRASH mode=2 point=before_prepare PASS
CONT1170_WITNESS_CRASH mode=2 point=after_prepare PASS
CONT1170_WITNESS_CRASH mode=2 point=after_commit PASS
CONT1170_WITNESS_RUNTIME input_join_mass=68719476736 build_ms=530.916 commit_ms=84.994 before=(12419, 32, 886342, 32) after=(24843, 33, 886532, 33) PASS
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1564 filtered out; finished in 6.08s
```
