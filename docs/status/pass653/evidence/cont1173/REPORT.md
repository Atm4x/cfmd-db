# CONT1173 — support-aware graph reduction and extensional Group, ZDM #14

Input canonical CONT1172. Rust 1.100.0 offline locked, jobs 2, test debug 0, codegen units 256, incremental disabled. Work-directory extraction stamp UTC 2026-11-30T13:44:31+00:00, pre-packaging UTC 2026-11-30T14:04:18.634404+00:00, elapsed 0:19:47.634404 (excludes earlier investigation and final packaging). PASS653 6/7; ZDM 13/17; I strict 2/10; H 5/10. No broad gate promoted.

## Active cutover

Baseline ignored `cont1172_compound_rank_n4096` reproduced exit 101: projected rank factor scope [24,27,40,42] exceeded 1575 admitted distinct rows despite 32 final groups. Exact semijoin support projections now propagate to fixed point before elimination. Fused contraction additionally consults shared-variable projections of external factors before inserting a projected row; no weights are approximated or altered. After each elimination seed only the newly produced factor in the propagation worklist. Preserve exact count, weighted ExactF64Sum, nonfinite and lexicographic first witness. No factor row budget increase, dense pairwise fallback or compatibility adapter. New separator oracle 18 variants, including 4096 potential pairs under a 193 row budget, exact annotations and chained propagation. General contraction CPU, support-index allocations and greedy order remain unbounded in the universal case. Native allocator does not account for every BTreeMap node / scratch object.

Direct structural Group: `NativeSet1173` selected for composed structural input, with root reduction output extracted from the same structural graph. Deferred output owner is a disjoint Head/Causal/NativeSet enum; no Bag chronology for this Set and no second retained factor payload. Current raw representatives and order are retained in the Set, semantic signed delta from extensional equivalence, not FIFO events. Cold recompile checks exact ordered result digest in existing CFSF1121 image, rejects a causal image substituted for a native Set. Existing active direct Factor/Gamma forms are not replaced; no old-format decoder introduced. New output rows use existing ordinary RelationValue allocation, not a fully metered native allocator domain. No generic direct Distinct or full Set grammar claim. The 15-root matrix adds three unpromoted Group roots over Union tree and composed Difference (COUNT and SUM), including exact raw current representatives, weighted delta, two interleaved writes, migration and cold compaction. Large direct Set output is not separately N4096-certified; large rank test remains the two promoted Group roots. No end-to-end touched-key incremental proof: native Set capture may rebuild reduction.

## N4096

Optimized support-only candidate (before direct Set cutover; identical reduction algorithm):

- test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=1012.938 commit_ms=551.995 native_requested=15804432 PASS
- test tests::cont1171_reduction_runtime_n4096 ... CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=576.801 commit_ms=146.182 native_requested=8434048 PASS

Final combined production test runs (may overlap workspace check; not ABBA or SQLite comparison):
- test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=1454.989 commit_ms=721.388 native_requested=15804432 PASS
- test tests::cont1171_reduction_runtime_n4096 ... CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=543.891 commit_ms=152.177 native_requested=8434048 PASS

Allocation requested bytes are cumulative requests, not peak memory or RSS.

## Completed exits

- Final kernel-plan test build exit 0
- Workspace all-target check: exit 0

### Final combined
- `cont1171_reduction_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 12.55s
- `cont1171_reduction_crash_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 39.58s
- `cont1172_compound_rank_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 12.66s
- `cont1171_reduction_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 5.28s
- `cont1173_boundary_support_exact_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 0.02s
- `cont1171_reduction_exact` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 1.95s
- `cont1170_hidden` exit 0: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1573 filtered out; finished in 12.63s
- `cont1146_first_witness` exit 0: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1573 filtered out; finished in 11.47s

### Earlier support-only candidates
- `cont1171_reduction_exact` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 1.84s
- `cont1172_fused_bucket_selective_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 0.01s
- `cont1171_reduction_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 8.44s
- `cont1171_reduction_crash_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 28.58s
- `cont1171_reduction_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 4.79s
- `cont1170_hidden` exit 0: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 10.70s
- `cont1146_first_witness` exit 0: test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out; finished in 9.96s
- `parallel_history_` exit 0: test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1550 filtered out; finished in 36.04s
- `ingress_i0019` exit 0: test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1568 filtered out; finished in 28.82s
- `cont1168_native_relation_group` exit 0: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 0.00s (empty filter, not evidence)
- `cont1163_recovered` exit 0: test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1573 filtered out; finished in 5.80s
- `cont1172_compound_rank_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 9.17s
- `cont1171_reduction_exact` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 1.84s
- `cont1171_reduction_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1578 filtered out; finished in 4.79s

Baseline failed N4096 (exit 101). One initial final regression launcher incorrectly assumed the default cargo deps path; exit 127 for its invocations, no tests executed. Corrected to actual executable emitted by cargo; only completed tests above are evidence. No full workspace test suite, SQLite benchmark, universal complexity/credit/writer pause or arbitrary query claim. Previous cumulative-credit ignored case unchanged.

## Changed paths

- `crates/kernel-plan/src/runtime_impl/bundle/gamma_pair.rs`
- `crates/kernel-plan/src/runtime_impl/causal_reduction1171.rs`
- `crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`
- `crates/kernel-plan/src/runtime_impl/owner_types.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- `crates/kernel-query/src/carrier_observation.rs`
- `crates/kernel-query/src/structural_product1134.rs`

## Next priority

ZDM #14 first. CONT1173 restores the formerly ignored N4096 composed rank test using exact support semijoin propagation and boundary-aware fused contraction, without raising the factor budget. Direct structural Group outputs now use an extensional Set owner with exact representative/order commitment, not Bag chronology; scope is selected composed Group, not arbitrary Set grammar. Next prioritize direct structural Distinct and multi-axis/cyclic FirstWitness through the same reduction mechanism, then arbitrary crossing/rank and actual touched-key incremental work. Do not equate admission of a finite shape with universal support or work bounds. Direct structural Group large N4096 Set output and hostile importer checks remain to be explicitly tested; specialized active Factor/Gamma are distinct producers. ZDM #15 mixed/object/inverse/cascade groups, cumulative credit/FIFO parking; #16 integrated crash recovery; #17 bounded writer pause/progress. No unrelated H expansion. PASS653 6/7; ZDM 13/17; I strict 2/10; H 5/10. Preserve all original acceptance criteria and wider backlog.
