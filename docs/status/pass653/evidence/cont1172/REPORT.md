# CONT1172 — Fused graph reduction, ZDM #14

Input canonical CONT1171. Rust 1.100.0 offline locked, jobs 2; test debug 0, codegen units 256, incremental disabled. Work-directory creation UTC 2026-11-30T11:25:21+00:00; pre-packaging UTC 2026-11-30T11:44:40.606066+00:00; measured interval 0:19:19.606066. Includes investigation and compilation, excludes final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H 5/10. No broad gate promoted.

## Active cutover

`ReductionFactor1171::contract` replaces pairwise materialized multiplication and subsequent projection with indexed whole-bucket contraction that immediately emits the projected output key. Factors are joined against the intersection of all previously bound variables; exact count, weighted ExactF64Sum, nonfinite flag and lexicographic first occurrence remain the annotated semiring. One-factor elimination still uses exact `sum_out`; there is no pairwise materialized fallback. A deterministic elimination choice uses the current local key-frequency join upper bound and projected cardinality upper bound, not width alone. The original distinct-factor-row budget (1 + sum of visible local class counts) is unchanged. Genuine overflow rejects, and all existing type/geometry/durability checks stay intact. Native allocator is used for keys and indexed row lists; BTreeMap nodes and some planning/scratch metadata still use the ordinary allocator. The code is shared by all supported structural reductions, not special-cased for one query shape. No wire change, new owner, compatibility shim or legacy/vendor changes.

Baseline reproduction: replacing the simple Difference with `Group(Difference(Union(A,C),B))` hit the factor row bound. Fused contraction alone still hit an actual projected factor bound. Frequency-aware elimination together with fused contraction resolved it. Diagnostic `CFMD_DEBUG1172` instrumentation removed; original invalid-product error function restored byte-for-byte. First selective oracle explicitly compares 4096 unconstrained pair rows, 64 constrained projected rows and a budget of 193; 36 variants check multiplicity, exact weighted sum, first witness, factor orders and empty support. An actual 4096-row output without the third constraint remains rejected.

## Integrated scope

Preserves the ten earlier materializations, adds promoted Group SUM and multi-key COUNT over composed Difference of Union and Scan. The 12-root fixture verifies independent finite outputs, exact signed weighted/ranged receipts, causal FIFO order, source edits, transformed migration with two interleaved writers and three candidate attempts, all three storage profiles, immutable old snapshots, cold reopen, checkpoint, compaction, and 15 SIGKILL cases. Existing 65,536 finite reduction oracle and wide exact 2^72 mass cases pass. No dense intermediate pair materialization. Individual joined combinations may still be visited; this is not a universal subproduct work proof or touched-key incremental complexity guarantee. Greedy order can still exceed the unchanged admitted bound for other graphs. Direct native Set/Group output remains open: Set output semantics and current representative selection must not be replaced by Bag FIFO or a type-only cast. Arbitrary crossings and multi-axis/cyclic FirstWitness remain open.

## N4096 evidence

CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=823.098 commit_ms=247.991 native_requested=8434048 PASS

The prior Join N4096 run was concurrent with all-target check; not a controlled performance comparison. Requested bytes are allocation requests, not peak live memory or RSS.

N4096 composed rank fixture: 4096 rows per A/B/C; Union left mass 8192, cancellation 4096, expected 32 groups by finite evaluator. Initial RuntimeRevisionBundle::build rejected with Query(InconsistentIncrementalDelta), exit 101; no commit or timing accepted. Reproducer cont1172_compound_rank_n4096 retained with explicit ignored annotation (only final annotation not rebuilt). Run explicitly with --ignored; diagnose exact guard, do not merely raise the row limit. No acceptance promotion.

## Completed exits (canonical production)

- Kernel-plan test build: exit 0.
- Workspace all-target check: exit 0 (same production source; the additional large rank test is test-only and separately compiled; the final ignored annotation after its failed run was not rebuilt).
- `cont1172_fused_bucket_selective_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1576 filtered out; finished in 0.01s
- `cont1171_reduction_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1576 filtered out; finished in 10.76s
- `cont1171_reduction_exact` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 2.71s
- `cont1171_reduction_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1576 filtered out; finished in 8.13s
- `cont1171_reduction_crash_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1576 filtered out; finished in 35.97s
- `cont1170_hidden` exit 0: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1571 filtered out; finished in 8.20s
- `cont1146_first_witness` exit 0: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1571 filtered out; finished in 10.40s
- `cont1145_aligned_bilateral` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 58.43s
- `parallel_history_` exit 0: test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1549 filtered out; finished in 21.29s
- `ingress_i0019` exit 0: test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1567 filtered out; finished in 20.89s
- `cont1168_group` exit 0: test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 1570 filtered out; finished in 2.36s
- `cont1163_recovered` exit 0: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 6.93s
- `cont1172_compound_rank_n4096` exit 101: test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 0.83s

No full workspace test suite, SQLite benchmark, proven work/pause bound or general Set support. Earlier cumulative-credit test remains ignored. No claims on filters without completed nonzero test counts. See prior CONT1171 for inherited evidence.

## Changed production / test paths

- `crates/kernel-plan/src/runtime_impl/causal_reduction1171.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`

## Next priority

ZDM #14: first diagnose the N4096 composed rank admission rejection with the retained ignored reproducer, then direct Set/Group as native extensional quotient of the same reduction graph (current exact representatives and canonical class identities, not Bag chronology); subsequent general rank/crossing composition and multi-axis/cyclic witnesses. Close actual work budgets rather than increasing row limits. ZDM #15 mixed/object/inverse/cascade group COMMIT, cumulative credit and FIFO; #16 integrated crash recovery; #17 bounded writer pause/progress. Preserve original tracker. No unrelated durability expansion.
