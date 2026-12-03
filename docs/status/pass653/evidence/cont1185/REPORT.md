# CONT1185 — typed ordering predicates, ZDM #14

Canonical input CONT1184. Rust 1.100.0 offline locked, check jobs 2, test jobs 1, test debug 0, codegen units 256, incremental off. First observed UTC 2026-11-30T20:34:55+00:00, prepack UTC 2026-11-30T20:55:07.423844+00:00, elapsed 0:20:12.423844. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Production cutover and scope

The active structural `FilterOrderConst` no longer compares encoded atom identifiers or requires the exact canonical scalar order. `ProductOrderPredicate1185` carries the shared pinned `CompiledOrdering`, the canonical constant key, comparison, raw column origin and codec. `compile_product_ordering1185` is shared with TopK, checks the domain and installed equality/ordering congruence, and reconstructs the supported builtin semantic contracts from pins (including structural Mu/Var). Scan predicates reject on raw values before interning; derived role predicates decode raw values and propagate errors. Old structural atom-order comparator removed; exact I64 specialized product remains a distinct active producer. For non-I64 ordered Join input, structural routing is required so a Group can use native reduction. No durable wire format changes, no SQL route, fallback or increased factor limit.

`TreeEndpoint1131::visit_classes` was identified in a stack sample during the first combined matrix. Repeated `TreeTopology1131::count` reached `SparseFactor1132::multiply` through unbounded intermediate products even for a small composed graph. Candidate D replaces this class traversal with lifted local group-selector factors and bounded `CensusCofactor1182` projection/restriction, visiting only nonempty leaves with exact mass. Initial support is at most the sum of local group supports; intermediate projection uses the same local support cap. The residual exact count at a leaf still has no universal aggregate scratch/work bound. No claim that all dense crossings are closed. No second persistent owner. Candidate D's completed tests below determine scope.

## Intermediate failures (not hidden)

- A: 36-root (old 23 plus new 13) combined migration timed out at 300s, exit 124; no profile was reported complete. Stack sample reached `live_tree_entries1131 -> visit_classes -> TreeTopology1131::count -> SparseFactor1132::multiply`. A's old recursive TopK and N4096 passed.
- C: new 6-root recursive ordering test passed all three profiles, with four new predicates and exact signed coordinates/cold compaction. Large new N4096 stopped with exit 137, cgroup oom_kill incremented; not a successful runtime measurement. Group routing had no explicit structural admission assertion; D selects composed non-I64 ordering and asserts all three native routes before bundle construction. No proven OOM cause beyond this diagnosis and repeat results. Candidate D narrows the new migration fixture to the 13 new roots instead of duplicating old 23; old tests remain independently available. Bounded census traversal and route fix were not present in C.

## Residuals

Physical zero-column scans remain guarded: `NativeRelation::typed_from_rows` calls `typed_columnar`, which derives cardinality from the first column and loses nonzero multiplicity on an empty column list. Need coherent zero-arity physical storage, B1 cardinality, durable checkpoint and replay, then compiler/descriptor admission, not merely remove the guard. No source changes there. Direct zero-width Set/Bag roots, remaining valid ordering/shape combinations, dense crossing, acyclic multi-key cohort path and actual touched-key work/output/scratch bounds remain subject to original acceptance. No arbitrary custom semantic revision claim. Full workspace test suite and SQLite comparison not run.

## Final candidate D evidence and blocker

Nine completed nonempty target filters exit 0, including the new recursive predicates and N4096, old TopK recursive and N4096, old shared rank N4096, 1064 histogram cells, 6480 tree/cyclic FIFO transitions, and Physical Set migration 3/3. New N4096: input 68,719,476,736; selected 34,359,738,368 -> 34,376,515,584; build 853.851 ms, commit 130.068 ms, native requested during build 9,728,576 bytes, total 6.12 s, RSS 99,296 KiB. Single run overlapping regressions, not ABBA. Exact Group count, FirstWitness, sampled signed range coordinates and cold compaction passed. Recursive 6 roots × 3 profiles includes 4 new filters; cold recovery, not rolling schema migration. The final D new 13-root migration was stopped at wall-cycle end (SIGTERM, exit 143), Directory initial checks 0..5 completed, root 6 (`FilterOrderConst(Difference(Union(j,j),j))`) started but not completed; no profile PASS and no new SIGKILL launched. D stack first sampled `TreeEndpoint1131::mass -> EqualityGraph1132::eliminate -> SparseFactor1132::multiply`; next sampled `visit_classes1185 -> live_tree_entries1131 -> select_class -> count -> eliminate`. Thus class visitation cutover alone is insufficient. New matrix signed-coordinate assertions and hostile Set importer checks have not been reached/completed. Retain all reproducing tests and explicitly partial canonical status. Final test build exit 0; last all-target check passed before the final narrow non-I64 route tweak (test build includes tweak). No full recheck of all targets after that tweak.

## Changed Rust modules
- `crates/kernel-plan/src/runtime_impl/causal_aligned_bilateral1145.rs`
- `crates/kernel-plan/src/runtime_impl/causal_atoms1142.rs`
- `crates/kernel-plan/src/runtime_impl/causal_rank_difference1136.rs`
- `crates/kernel-plan/src/runtime_impl/causal_reduction1171.rs`
- `crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs`
- `crates/kernel-plan/src/runtime_impl/causal_tree_rank1131.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- `crates/kernel-plan/src/test_parts/typed_product1144.rs`
- `crates/kernel-query/src/lib.rs`
- `crates/kernel-query/src/structural_product1134.rs`

## Completed exits and case evidence

### check1185 — exit 0

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 55.49s
```

### check1185b — exit 0

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 53.77s
```

### check1185c — exit 0

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 32.86s
```

### check1185d — exit 0

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 04s
```

### build1185 — exit 0

```text
    Finished `test` profile [unoptimized] target(s) in 2m 14s
```

### build1185c — exit 0

```text
    Finished `test` profile [unoptimized] target(s) in 3m 18s
```

### build1185d — exit 0

```text
    Finished `test` profile [unoptimized] target(s) in 2m 12s
```

### a1185-cont1178_top_k_recursive_ordering — exit 0

```text
test tests::cont1178_top_k_recursive_ordering ... CONT1178_TOP_K_RECURSIVE mode=0 roots=2 PASS
CONT1178_TOP_K_RECURSIVE mode=1 roots=2 PASS
CONT1178_TOP_K_RECURSIVE mode=2 roots=2 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1609 filtered out; finished in 0.34s
	Exit status: 0
```

### a1185-cont1178_top_k_runtime_n4096 — exit 0

```text
test tests::cont1178_top_k_runtime_n4096 ... CONT1178_TOP_K_N4096 input_mass=68719476736 selected=34359738368->16777216 build_ms=536.333 commit_ms=154.060 native_requested=18209680 before=(22532, 34359738368, 688541, 34359738368) after=(43017, 16777216, 688694, 34376515584) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1609 filtered out; finished in 4.80s
	Exit status: 0
```

### a1185-cont1185_order_predicate_migration_matrix — exit 124

```text
	Exit status: 124
```

### c1185-cont1185_order_predicate_runtime_n4096 — exit 137


### c1185-cont1185_recursive_order_predicate — exit 0

```text
test tests::cont1185_recursive_order_predicate ... CONT1178_TOP_K_RECURSIVE mode=0 extended_order=true roots=6 PASS
CONT1178_TOP_K_RECURSIVE mode=1 extended_order=true roots=6 PASS
CONT1178_TOP_K_RECURSIVE mode=2 extended_order=true roots=6 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 0.43s
```

### d1185-cont1131_tree_signed_fifo_oracle — exit 0

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 3.13s
```

### d1185-cont1132_graph_signed_fifo_oracle — exit 0

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 1.93s
```

### d1185-cont1177_physical_set_migration_matrix — exit 0

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 3.21s
```

### d1185-cont1178_top_k_recursive_ordering — exit 0

```text
test tests::cont1178_top_k_recursive_ordering ... CONT1178_TOP_K_RECURSIVE mode=0 extended_order=false roots=2 PASS
CONT1178_TOP_K_RECURSIVE mode=1 extended_order=false roots=2 PASS
CONT1178_TOP_K_RECURSIVE mode=2 extended_order=false roots=2 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 0.49s
```

### d1185-cont1178_top_k_runtime_n4096 — exit 0

```text
test tests::cont1178_top_k_runtime_n4096 ... CONT1185_ORDER_N4096 filter=false input_mass=68719476736 selected=34359738368->16777216 build_ms=545.679 commit_ms=149.618 native_requested=18209680 before=(22532, 34359738368, 688541, 34359738368) after=(43017, 16777216, 688694, 34376515584) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 4.79s
```

### d1185-cont1179_shared_rank_runtime_n4096 — exit 0

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 7.55s
```

### d1185-cont1184_histogram_degenerate_oracle — exit 0

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 0.01s
```

### d1185-cont1185_order_predicate_migration_matrix — exit 143

```text
test tests::cont1185_order_predicate_migration_matrix ... CONT1185_INITIAL mode=0 root=0
CONT1185_INITIAL mode=0 root=1
CONT1185_INITIAL mode=0 root=2
CONT1185_INITIAL mode=0 root=3
CONT1185_INITIAL mode=0 root=4
CONT1185_INITIAL mode=0 root=5
CONT1185_INITIAL mode=0 root=6
	Exit status: 0
```

### d1185-cont1185_order_predicate_runtime_n4096 — exit 0

```text
test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=853.851 commit_ms=130.068 native_requested=9728576 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 6.12s
	Exit status: 0
```

### d1185-cont1185_recursive_order_predicate — exit 0

```text
test tests::cont1185_recursive_order_predicate ... CONT1178_TOP_K_RECURSIVE mode=0 extended_order=true roots=6 PASS
CONT1178_TOP_K_RECURSIVE mode=1 extended_order=true roots=6 PASS
CONT1178_TOP_K_RECURSIVE mode=2 extended_order=true roots=6 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 0.39s
	Exit status: 0
```
