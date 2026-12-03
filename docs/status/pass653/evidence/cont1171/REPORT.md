# CONT1171 — Native annotated equality-graph reduction, ZDM #14

Investigation start UTC 2026-11-30T02:48:29+00:00, edit start 2026-11-30T02:52:40+00:00, pre-packaging UTC 2026-11-30T03:09:31.242322+00:00; investigation-to-packaging 0:21:02.242322, edit-to-packaging 0:16:51.242322. Rust 1.100.0 offline locked jobs 2; test debug=0, codegen units=256, incremental=0. Input CONT1170. PASS653 6/7, ZDM 13/17, I strict 2/10, H 5/10; no gate promotion.

## Actual cutover

`ReductionCut1171` / `StructuralRoleKind1134::Reduction1171` add a native reduction of the existing structural equality graph, rather than a new dense intermediate Join or separate serialized aggregate owner. `PromoteToBag(Group(...))` compiles nested Group and supported Distinct/Bag expressions, preserving canonical grouping equivalences and raw earliest representative. Annotated sparse elimination combines exact arbitrary-width natural multiplicity, ExactF64Sum with exact weight scaling, and lexicographically earliest AST occurrence. Non-output equality variables eliminated before retained group keys. Empty global aggregate emits zero; matched nonfinite input and COUNT overflow rejected. Derived aggregate rows are synthetic, not falsely identified as physical B1 handles. Outer Join preserves coordinates of surviving scan leaves. Unchanged operand Arc reuse; derived output reconstructed from original scan-factor images on cold decode; existing CFJP1136 envelope recognizes the extended active Group grammar. No new compatibility decoder or second persistent input owner. Native vectors allocator-aware; standard map/Arc/other allocations not all counted in NativeAllocation. Per-factor distinct row bound is 1 + sum of visible local class counts; this is a conservative rejection condition, not a universal output/cardinality or total-work bound. Sparse factor multiplication may enumerate large pairs and changed operands may rebuild reductions. No claim of touched-key bound or bounded writer pause.

## Evidence

- 65,536 finite independent nested-loop oracle cases, two aggregate measures, multiple retained keys, cyclic/noncyclic equality constraints. Wide exact input mass 2^72 and exact sum 2^71; COUNT overflow and matched/unmatched nonfinite checks.
- Three profiles, ten simultaneous queries: multi-axis COUNT, ExactF64Sum over Union of Join trees, nested Group, Group in outer Join, hidden-key Distinct input, empty global COUNT and SUM, cyclic-equality SUM, AntiJoin, direct two-scan Difference. Exact signed ranges and weighted receipts, FIFO historical representatives and qualified B1 semantics; source writes during transformed migration (three attempts), cold checkpoint and compaction. Initial composed Difference (Union minus Scan) failed with InconsistentIncrementalDelta; final fixture explicitly uses direct Difference. This is a remaining unsupported shape, not a passing result. Earlier checkpoint failed old issuer grammar; final grammar extended, tests passed. No fallback or guard bypass.
- N4096 per scan (12,288 input rows), logical Join mass 68,719,476,736, 64 groups, exact severe cancellation SUM and COUNT. Directory runtime bundle build 536.521 ms, commit 126.771 ms, NativeAllocation requested delta 8,428,880 bytes (build interval, not peak RAM or complete scratch). Exact 64 births/deaths per root, original B1 order, cold reopen/checkpoint/compaction. One test run concurrent with small migration test; timings not controlled ABBA, not SQLite.
- 15/15 SIGKILL cases (3 profiles x extent_reserved/extent_staged/before_prepare/after_prepare/after_commit), exact recovered revision and ordered results. Prior FirstWitness 6/6, native group COMMIT 6 pass/1 ignored, ingress 8 pass/2 ignored, historical 28/28, workspace all-target check PASS.

## Remaining ZDM

#14 partial: direct Set/Group output and general Set compositions; composed rank Difference (including Union-minus-Scan) under reduction, arbitrary multi-axis/cyclic hidden witness, general crossing contraction, output-factor ownership beyond admitted sparse classes, incremental maintenance/work bounds. Prioritize actual general composition cutover; do not repeatedly add special grammar cases. #15 mixed/object/inverse/cascade groups, exact cumulative credit exhaustion, group FIFO parking and identity after pruning; #16 integrated crash recertification; #17 bounded capture/validation/reclamation/progress. Preserve all inherited obligations; no unrelated H expansion. Full workspace test suite and SQLite comparison not performed.

## Source changes
- `crates/kernel-durability/src/descriptor/causal_checkpoint416.rs`
- `crates/kernel-plan/src/runtime_impl/causal_reduction1171.rs`
- `crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- `crates/kernel-plan/src/tests.rs`
- `crates/kernel-query/src/lib.rs`
- `crates/kernel-query/src/structural_product1134.rs`

## Exact completed exits
- build: exit 0
- build2: exit 0
- build3: exit 0
- build4: exit 0
- check: exit 0
- exact2: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1574 filtered out; finished in 1.57s
- final-migration_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 2.54s
- final-runtime_n4096: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 4.31s
- migration: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 0.05s
- migration2: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 0.08s
- migration3: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 0.05s
- n4096-2: exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 0.95s
- reg-cont1168_group: exit 0 — test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1569 filtered out; finished in 7.35s
- reg-cont1170_hidden: exit 0 — test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1570 filtered out; finished in 16.64s
- reg-cont1171_reduction_crash_matrix: exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 26.60s
- reg-cont1171_reduction_exact: exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1574 filtered out; finished in 9.52s
- reg-ingress_i0019: exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1566 filtered out; finished in 29.27s
- reg-parallel_history_: exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1548 filtered out; finished in 29.14s
- workspace-check: exit 0

## Final case evidence
```text
CONT1171_REDUCTION mode=0 roots=10 attempts=3 PASS
CONT1171_REDUCTION mode=1 roots=10 attempts=3 PASS
CONT1171_REDUCTION mode=2 roots=10 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 2.54s
CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=536.521 commit_ms=126.771 native_requested=8428880 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 4.31s
CONT1171_REDUCTION_CRASH mode=0 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=0 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=0 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=0 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=0 point=after_commit PASS
CONT1171_REDUCTION_CRASH mode=1 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=1 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=1 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=1 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=1 point=after_commit PASS
CONT1171_REDUCTION_CRASH mode=2 point=extent_reserved PASS
CONT1171_REDUCTION_CRASH mode=2 point=extent_staged PASS
CONT1171_REDUCTION_CRASH mode=2 point=before_prepare PASS
CONT1171_REDUCTION_CRASH mode=2 point=after_prepare PASS
CONT1171_REDUCTION_CRASH mode=2 point=after_commit PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 26.60s
CONT1171_REDUCTION_WIDE mass=2^72 exact_sum=2^71 count_overflow=1 nonfinite_guard=1 PASS
CONT1171_REDUCTION_ORACLE cases=65536 PASS
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1574 filtered out; finished in 9.52s
```
