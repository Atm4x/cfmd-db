# CONT1187 — zero-column composition and bounded contraction

Canonical input CONT1186, Rust 1.100.0 offline locked, workspace check jobs 2 and test jobs 1, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256, CARGO_INCREMENTAL=0. Start UTC 2026-11-30T21:53:23+00:00, report cutoff UTC 2026-11-30T22:12:53.292964+00:00, elapsed 0:19:30.292964 (before final archive packaging). PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Production cutover

1. `project_sparse1186`: substitute a fixed support variable into its incident factors independently, and retain scalar weight and empty support. `SparseFactor1132::absorb1187` uses an exact weighted lookup when one scope is contained in another. Bounded bucket traversal reuses per-depth scratch. No factor row cap increase, unbounded multiplication, or additional persistent owner. Independent fixed/subset oracle: 3600 projections, N4096 conceptual 16,777,216 combinations with 8193 retained local rows, exact mass 30*4096^2.
2. `PayloadSection1130::visit_weighted`: replace repeated global rank/histogram for a contiguous raw-run boundary with `TreeEndpoint1131::selected_run_tail1187`. A selected surviving occurrence lies after its semantic class FIFO debt; its later valid same-class coordinates inside the certified raw-run boundary also survive. Count the fixed prefix and suffix interval using the existing bounded topology count. Repeated local positions have identical full class. If different suffix class vectors share the same raw output, the counted class is a lower bound to the contiguous equal-raw interval; no other raw row is skipped. Existing direct last-axis and uniform proofs retained. Old inverse rank remains an oracle, not the active weighted path. Runtime regression and exact independent coordinates remain the acceptance tests.
3. Admit physical zero-column Scan to structural composition; retain the gate-only existing role and real B1 handles, no fake output column. Choose structural owner for the verified composed grammar, retain direct Scan owner. Native Set Group/Distinct over zero-column source. 13-root migration fixture includes physical Bag/Set Union, Difference, composed Difference, Distinct, PromoteToBag, COUNT, I64->zero-column actual schema rewrite with passthrough source relations. Verify independent finite values, signed coordinate suffixes, retained FIFO histories, pinned snapshots, three concurrent preparation attempts and cold checkpoint/compaction. Test explicitly distinguishes historical passthrough B1 from fresh coordinates for the rewritten dependency.
4. Replace `issue_key_product1127` with typed `issue_key_product1187`, split `encode_key_product1187` as format-only codec. `validate_typed1177` checks pinned schema revision, Bag result and native key-product plan; exact runtime reconstruction remains independent semantic authority. Negative substitution: Set context, direct Scan instead of authorized product, and wrong frontier (format and typed route alone cannot certify frontier). All old active issuer callers cut over; format-only forgery tests intentionally use the encoder. No disk/wire-format change. Metadata-only codec calls remain format-only; independently replayed archive equality paths compare a freshly typed-issued image. Publication/import/recovery use typed validation or required coverage. No old reader/fallback.

Changed Rust files (18):
- `crates/kernel-durability/src/descriptor/causal_checkpoint416.rs`
- `crates/kernel-plan/src/runtime_impl/causal_graph_rank1132.rs`
- `crates/kernel-plan/src/runtime_impl/causal_payload_product1130.rs`
- `crates/kernel-plan/src/runtime_impl/causal_tree_rank1131.rs`
- `crates/kernel-plan/src/runtime_impl/owner_types.rs`
- `crates/kernel-plan/src/test_parts/anti_product1135.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`
- `crates/kernel-plan/src/test_parts/direct_join1126.rs`
- `crates/kernel-plan/src/test_parts/key_product1127.rs`
- `crates/kernel-plan/src/test_parts/parallel_history_h0001.rs`
- `crates/kernel-plan/src/test_parts/parallel_history_h0016.rs`
- `crates/kernel-plan/src/test_parts/rank_difference1136.rs`
- `crates/kernel-plan/src/test_parts/structural_product1134.rs`
- `crates/kernel-plan/src/test_parts/typed_product1142.rs`
- `crates/kernel-plan/src/test_parts/typed_product1143.rs`
- `crates/kernel-plan/src/test_parts/union_product1133.rs`
- `crates/kernel-query/src/carrier_observation.rs`
- `crates/kernel-query/src/structural_product1134.rs`

## Intermediate failures and decisions

- A test compile errors: `Value` cannot serve as Ord and snapshot macro originally typed the wrong candidate. Fixed tests; production cargo check passed.
- B new fixture first reached the real migration but rewrite of an unchanged relation was rejected as `RewriteTargetsPassthroughRelation`. Corrected fixture to rewrite an extra I64 relation to a zero-column Bag via Union(a,a); actual existing zero-column sources remain passthrough.
- C fixture compared passthrough historical B1 coordinates to fresh HEAD coordinates after commit; the two legitimately differ. Fixed independent oracle using FIFO removal and insertion of exact signed suffix coordinates. Rewritten dependent root uses fresh target coordinates. No coordinate assertion removed.
- B live worker stack: bucket1186::visit -> CensusCofactor1182::from_sparse1184 -> histogram_plan1183 -> histogram1180 -> TreeRank1131::rank -> PayloadSection1130::visit_weighted -> commit. D replaces that active call with the certified local same-class interval count.
- Additional final D `cont1127_` filter: 6 tests PASS, one FAIL `cont1127_key_product_provenance_checks_independent_columns`. Same failure independently reproduced on unchanged CONT1186 binary (exit 101); stale expectation of empty projection rejection is inconsistent with already supported grammar, verify separately with exact cases. No PASS claimed and no new test weakening.
- No universal incremental or aggregate scratch/time proof; output-sensitive work and arbitrary dense/crossing bounds remain open. No new zero-column SIGKILL matrix; typed-ordering crash is a different fixture. Full workspace test suite and SQLite comparison not run.

## Exact test exits at cutoff

- `check1187a` exit 0:     Finished `dev` profile [unoptimized + debuginfo] target(s) in 56.27s
- `check1187c` exit 0:     Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.19s
- `check1187d` exit 0:     Finished `dev` profile [unoptimized + debuginfo] target(s) in 33.93s
- `check1187final` exit 0:     Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.11s
- `build1187a` exit 101: error: could not compile `kernel-plan` (lib test) due to 8 previous errors; 41 warnings emitted
- `build1187b` exit 0:     Finished `test` profile [unoptimized] target(s) in 1m 37s
- `build1187c` exit 0:     Finished `test` profile [unoptimized] target(s) in 1m 41s
- `build1187d` exit 0:     Finished `test` profile [unoptimized] target(s) in 1m 36s
- `b1187-cont1131_tree_signed_fifo_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 3.14s
- `b1187-cont1132_graph_signed_fifo_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 2.26s
- `b1187-cont1137_graph_fixed_variables_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.05s
- `b1187-cont1141_prepared_subset_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.31s
- `b1187-cont1179_shared_rank_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 8.38s
- `b1187-cont1182_cohort_boundary_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.03s
- `b1187-cont1184_histogram_degenerate_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.01s
- `b1187-cont1185_order_predicate_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 181.23s
- `b1187-cont1185_order_predicate_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 5.84s
- `b1187-cont1186_` exit 0: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1616 filtered out; finished in 1.20s
- `b1187-cont1187_order_crash_directory` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 293.48s
- `b1187-cont1187_zero_column_composed_migration` exit 101: thread 'tests::cont1187_zero_column_composed_migration' (66749) panicked at crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs:953:12: | test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.11s
- `c1187-cont1187_fixed_subset_projection_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.10s
- `c1187-cont1187_zero_column_composed_migration` exit 101: thread 'tests::cont1187_zero_column_composed_migration' (67879) panicked at crates/kernel-plan/src/test_parts/union_product1133.rs:28:5: | test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.25s
- `d1187-cont1127_` exit 101: thread 'tests::cont1127_key_product_provenance_checks_independent_columns' (69051) panicked at crates/kernel-plan/src/test_parts/key_product1127.rs:309:17: | test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 9.23s
- `d1187-cont1131_tree_large_uniform_weighted` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.01s
- `d1187-cont1131_tree_signed_fifo_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 3.98s
- `d1187-cont1132_graph_signed_fifo_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 2.16s
- `d1187-cont1133_union_filtered_branch_graph` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.10s
- `d1187-cont1133_union_passthrough` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 2.33s
- `d1187-cont1170_hidden_witness_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 13.08s
- `d1187-cont1171_reduction_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 37.20s
- `d1187-cont1172_` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 8.43s
- `d1187-cont1174_` exit 0: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1617 filtered out; finished in 4.21s
- `d1187-cont1177_physical_set_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 4.80s
- `d1187-cont1178_top_k_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 6.51s
- `d1187-cont1179_shared_rank_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 9.06s
- `d1187-cont1180_` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.15s
- `d1187-cont1181_` exit 0: test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.19s
- `d1187-cont1182_cohort_boundary_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.05s
- `d1187-cont1182_sparse_cohort_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.36s
- `d1187-cont1183_multikey_sparse_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 4.13s
- `d1187-cont1184_histogram_degenerate_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.01s
- `d1187-cont1185_order_predicate_migration_matrix` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 134.26s
- `d1187-cont1185_order_predicate_runtime_n4096` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 8.67s
- `d1187-cont1185_recursive_order_predicate` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.53s
- `d1187-cont1186_` exit 0: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1617 filtered out; finished in 1.15s
- `d1187-cont1187_fixed_subset_projection_oracle` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.11s
- `d1187-cont1187_order_crash_directory` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 191.54s
- `d1187-cont1187_order_crash_encrypted` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 190.21s
- `d1187-cont1187_order_crash_single_file` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 190.18s
- `d1187-cont1187_zero_column_composed_migration` exit 0: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 3.19s
- `d1187-ingress_i0019` exit 0: test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1610 filtered out; finished in 38.95s
- `d1187-parallel_history_` exit 0: test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1592 filtered out; finished in 35.50s

## Selected executed evidence

### d1187-cont1127_
```text
CONT1127_PRODUCT_CRASH mode=0 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=0 point=after_commit binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=1 point=after_commit binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=extent_reserved binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=extent_staged binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=before_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=after_prepare binary=false nary=false multi=false cyclic=false PASS
CONT1127_PRODUCT_CRASH mode=2 point=after_commit binary=false nary=false multi=false cyclic=false PASS
test tests::cont1127_product_passthrough_migration ... CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=true payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=false binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 9.23s
	User time (seconds): 6.61
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:09.23
	Maximum resident set size (kbytes): 102944
```

### d1187-cont1131_tree_large_uniform_weighted
```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.01s
	User time (seconds): 0.01
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.01
	Maximum resident set size (kbytes): 39936
```

### d1187-cont1131_tree_signed_fifo_oracle
```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 3.98s
	User time (seconds): 3.96
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:03.98
	Maximum resident set size (kbytes): 45576
```

### d1187-cont1132_graph_signed_fifo_oracle
```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 2.16s
	User time (seconds): 2.14
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:02.17
	Maximum resident set size (kbytes): 45200
```

### d1187-cont1133_union_filtered_branch_graph
```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.10s
	User time (seconds): 0.06
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.09
	Maximum resident set size (kbytes): 70464
```

### d1187-cont1133_union_passthrough
```text
test tests::cont1133_union_passthrough ... CONT1133_UNION_RUNTIME mode=0 staged=false passthrough=true PASS
CONT1133_UNION_RUNTIME mode=0 staged=true passthrough=true PASS
CONT1133_UNION_RUNTIME mode=1 staged=false passthrough=true PASS
CONT1133_UNION_RUNTIME mode=1 staged=true passthrough=true PASS
CONT1133_UNION_RUNTIME mode=2 staged=false passthrough=true PASS
CONT1133_UNION_RUNTIME mode=2 staged=true passthrough=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 2.33s
	User time (seconds): 1.62
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:02.33
	Maximum resident set size (kbytes): 76328
```

### d1187-cont1170_hidden_witness_migration_matrix
```text
test tests::cont1170_hidden_witness_migration_matrix ... CONT1170_WITNESS mode=0 attempts=3 PASS
CONT1170_WITNESS mode=1 attempts=3 PASS
CONT1170_WITNESS mode=2 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 13.08s
	User time (seconds): 10.36
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:13.08
	Maximum resident set size (kbytes): 86056
```

### d1187-cont1171_reduction_migration_matrix
```text
test tests::cont1171_reduction_migration_matrix ... CONT1171_REDUCTION mode=0 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=1 roots=32 attempts=3 PASS
CONT1171_REDUCTION mode=2 roots=32 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 37.20s
	User time (seconds): 29.03
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:37.20
	Maximum resident set size (kbytes): 87948
```

### d1187-cont1172_
```text
test runtime_impl::cont1172_fused_bucket_selective_oracle ... CONT1172_FUSED_ORACLE cases=36 pair_prefix=4096 constrained_rows=64 limit=193 over_limit_rejected=1 PASS
test tests::cont1172_compound_rank_n4096 ... CONT1172_RANK_N4096 left_mass=8192 cancelled=4096 survivors=4096 groups=32 build_ms=711.595 commit_ms=661.704 native_requested=15804432 PASS
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 8.43s
	User time (seconds): 8.25
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:08.43
	Maximum resident set size (kbytes): 112940
```

### d1187-cont1174_
```text
test runtime_impl::cont1174_quotient_budget_and_empty ... CONT1174_QUOTIENT_BUDGET output=4096 limit=129 rejected=1 accepted=64 empty=1 PASS
test tests::cont1174_quotient_runtime_n4096 ... CONT1174_QUOTIENT_N4096 mass=68719476736 direct_set=64->66 historical_witness=64->66 build_ms=619.676 commit_ms=149.597 native_requested=14389792 PASS
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1617 filtered out; finished in 4.21s
	User time (seconds): 4.07
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:04.21
	Maximum resident set size (kbytes): 104436
```

### d1187-cont1177_physical_set_migration_matrix
```text
test tests::cont1177_physical_set_migration_matrix ... CONT1177_PHYSICAL_SET mode=0 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=1 roots=22 attempts=3 PASS
CONT1177_PHYSICAL_SET mode=2 roots=22 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 4.80s
	User time (seconds): 3.57
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:04.80
	Maximum resident set size (kbytes): 78856
```

### d1187-cont1178_top_k_migration_matrix
```text
test tests::cont1178_top_k_migration_matrix ... CONT1178_TOP_K mode=0 extended_order=false roots=23 attempts=3 PASS
CONT1178_TOP_K mode=1 extended_order=false roots=23 attempts=3 PASS
CONT1178_TOP_K mode=2 extended_order=false roots=23 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 6.51s
	User time (seconds): 5.08
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:06.51
	Maximum resident set size (kbytes): 79932
```

### d1187-cont1179_shared_rank_runtime_n4096
```text
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=943.453 commit_ms=811.006 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 9.06s
	User time (seconds): 7.68
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:09.06
	Maximum resident set size (kbytes): 115512
```

### d1187-cont1180_
```text
test runtime_impl::cont1131_tree_oracle::cont1180_fiber_cohort_oracle ... CONT1180_FIBER_COHORT classes=6222 PASS
test runtime_impl::cont1131_tree_oracle::cont1180_multifiber_rank_n4096 ... CONT1180_MULTIFIBER N4096 mass=8388608 classes=256 checks=10 ms=17.583 PASS
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.15s
	User time (seconds): 0.14
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.15
	Maximum resident set size (kbytes): 42004
```

### d1187-cont1181_
```text
test runtime_impl::cont1131_tree_oracle::cont1181_debt_posting_oracle ... CONT1181_DEBT_POSTING cases=12359 PASS
test runtime_impl::cont1131_tree_oracle::cont1181_unchanged_rectangle_n4096 ... CONT1181_RECTANGLE N4096 input=68719476736 classes=65^3 surviving=16777216 census_ms=1.011 PASS
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 0.19s
	User time (seconds): 0.18
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.19
	Maximum resident set size (kbytes): 41764
```

### d1187-cont1182_cohort_boundary_oracle
```text
test runtime_impl::cont1182_cohort_boundary_oracle ... CONT1182_BOUNDARY_ORACLE checked=3600 projected=211 residual=89 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.05s
	User time (seconds): 0.05
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.06
	Maximum resident set size (kbytes): 36012
```

### d1187-cont1182_sparse_cohort_n4096
```text
test runtime_impl::cont1131_tree_oracle::cont1182_sparse_cohort_n4096 ... CONT1182_SPARSE_COHORT n=32 potential=256 represented=16 states=33 choices=32 leaves=16 surviving=32 ms=83.442 PASS
CONT1182_SPARSE_COHORT n=4096 potential=4194304 represented=2048 states=4097 choices=4096 leaves=2048 surviving=4096 ms=183.515 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.36s
	User time (seconds): 0.34
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.36
	Maximum resident set size (kbytes): 61896
```

### d1187-cont1183_multikey_sparse_n4096
```text
test runtime_impl::cont1131_tree_oracle::cont1183_multikey_sparse_n4096 ... CONT1183_MULTIKEY n=32 potential=256 represented=16 states=33 choices=32 leaves=16 surviving=256 ms=830.447 PASS
CONT1183_MULTIKEY n=4096 potential=4194304 represented=2048 states=4097 choices=4096 leaves=2048 surviving=4194304 ms=3195.183 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 4.13s
	User time (seconds): 4.09
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:04.13
	Maximum resident set size (kbytes): 64980
```

### d1187-cont1184_histogram_degenerate_oracle
```text
test runtime_impl::cont1131_tree_oracle::cont1184_histogram_degenerate_oracle ... CONT1184_HISTOGRAM_DEGENERATE cells=1064 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.01s
	User time (seconds): 0.00
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.01
	Maximum resident set size (kbytes): 39136
```

### d1187-cont1185_order_predicate_migration_matrix
```text
CONT1178_TOP_K mode=0 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=1 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=2 extended_order=true roots=13 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 134.26s
	User time (seconds): 109.30
	Elapsed (wall clock) time (h:mm:ss or m:ss): 2:14.27
	Maximum resident set size (kbytes): 83568
```

### d1187-cont1185_order_predicate_runtime_n4096
```text
test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=803.723 commit_ms=187.424 native_requested=9728576 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 8.67s
	User time (seconds): 6.82
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:08.67
	Maximum resident set size (kbytes): 99072
```

### d1187-cont1185_recursive_order_predicate
```text
test tests::cont1185_recursive_order_predicate ... CONT1178_TOP_K_RECURSIVE mode=0 extended_order=true roots=6 PASS
CONT1178_TOP_K_RECURSIVE mode=1 extended_order=true roots=6 PASS
CONT1178_TOP_K_RECURSIVE mode=2 extended_order=true roots=6 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.53s
	User time (seconds): 0.35
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.53
	Maximum resident set size (kbytes): 72856
```

### d1187-cont1186_
```text
test runtime_impl::cont1131_tree_oracle::cont1186_class_select_oracle ... CONT1186_CLASS_SELECT coordinates=4013 PASS
test runtime_impl::cont1186_bounded_contraction_oracle ... CONT1186_BOUNDED_CLIQUE n=16 local_limit=1537 first_projection=4096 total=3584671 PASS
test tests::cont1186_zero_column_physical_scan ... CONT1186_ZERO_COLUMN_SCAN mode=0 Bag=3->4 Set=1 PASS
CONT1186_ZERO_COLUMN_SCAN mode=1 Bag=3->4 Set=1 PASS
CONT1186_ZERO_COLUMN_SCAN mode=2 Bag=3->4 Set=1 PASS
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1617 filtered out; finished in 1.15s
	User time (seconds): 1.08
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:01.16
	Maximum resident set size (kbytes): 72268
```

### d1187-cont1187_fixed_subset_projection_oracle
```text
test runtime_impl::cont1187_fixed_subset_projection_oracle ... CONT1187_FIXED_SUBSET_ORACLE random=3600 N4096_joint=16777216 retained_rows=8193 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 0.11s
	User time (seconds): 0.11
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:00.11
	Maximum resident set size (kbytes): 34384
```

### d1187-cont1187_order_crash_directory
```text
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_commit PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 191.54s
	User time (seconds): 166.43
	Elapsed (wall clock) time (h:mm:ss or m:ss): 3:11.54
	Maximum resident set size (kbytes): 82132
```

### d1187-cont1187_order_crash_encrypted
```text
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_commit PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 190.21s
	User time (seconds): 164.05
	Elapsed (wall clock) time (h:mm:ss or m:ss): 3:10.28
	Maximum resident set size (kbytes): 82068
```

### d1187-cont1187_order_crash_single_file
```text
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_commit PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 190.18s
	User time (seconds): 165.65
	Elapsed (wall clock) time (h:mm:ss or m:ss): 3:10.28
	Maximum resident set size (kbytes): 81992
```

### d1187-cont1187_zero_column_composed_migration
```text
test tests::cont1187_zero_column_composed_migration ... CONT1187_ZERO_COLUMN mode=0 roots=13 attempts=3 PASS
CONT1187_ZERO_COLUMN mode=1 roots=13 attempts=3 PASS
CONT1187_ZERO_COLUMN mode=2 roots=13 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 3.19s
	User time (seconds): 3.01
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:03.19
	Maximum resident set size (kbytes): 76128
```

### d1187-ingress_i0019
```text
CONT1149 nested prefix crash mode=0 staged=false quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=0 staged=false quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=0 staged=true quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=1 staged=false quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=1 staged=true quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=2 staged=false quotient=true point=after_commit PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=false point=before_prepare PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=false point=after_prepare PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=false point=after_commit PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=true point=before_prepare PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=true point=after_prepare PASS
CONT1149 nested prefix crash mode=2 staged=true quotient=true point=after_commit PASS
CONT1149 prefix formation replay mode=0 staged=false quotient=false PASS
CONT1149 prefix formation replay mode=0 staged=false quotient=true PASS
CONT1149 prefix formation replay mode=0 staged=true quotient=false PASS
CONT1149 prefix formation replay mode=0 staged=true quotient=true PASS
CONT1149 prefix formation replay mode=1 staged=false quotient=false PASS
CONT1149 prefix formation replay mode=1 staged=false quotient=true PASS
CONT1149 prefix formation replay mode=1 staged=true quotient=false PASS
CONT1149 prefix formation replay mode=1 staged=true quotient=true PASS
CONT1149 prefix formation replay mode=2 staged=false quotient=false PASS
CONT1149 prefix formation replay mode=2 staged=false quotient=true PASS
CONT1149 prefix formation replay mode=2 staged=true quotient=false PASS
CONT1149 prefix formation replay mode=2 staged=true quotient=true PASS
test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1610 filtered out; finished in 38.95s
	User time (seconds): 25.02
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:38.95
	Maximum resident set size (kbytes): 79732
```

### d1187-parallel_history_
```text
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1592 filtered out; finished in 35.50s
	User time (seconds): 27.21
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:35.51
	Maximum resident set size (kbytes): 77800
```

### intermediate b1187-cont1179_shared_rank_runtime_n4096
```text
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=725.119 commit_ms=618.789 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 8.38s
	User time (seconds): 8.13
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:08.40
	Maximum resident set size (kbytes): 115432
```

### intermediate b1187-cont1185_order_predicate_migration_matrix
```text
CONT1178_TOP_K mode=0 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=1 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=2 extended_order=true roots=13 attempts=3 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 181.23s
	User time (seconds): 180.66
	Elapsed (wall clock) time (h:mm:ss or m:ss): 3:01.23
	Maximum resident set size (kbytes): 83032
```

### intermediate b1187-cont1185_order_predicate_runtime_n4096
```text
test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=517.278 commit_ms=133.387 native_requested=9728576 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 5.84s
	User time (seconds): 5.65
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:05.84
	Maximum resident set size (kbytes): 99172
```

### intermediate b1187-cont1187_order_crash_directory
```text
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_staged PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=before_prepare PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_prepare PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_commit PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1618 filtered out; finished in 293.48s
	User time (seconds): 293.46
	Elapsed (wall clock) time (h:mm:ss or m:ss): 4:53.48
	Maximum resident set size (kbytes): 81776
```

## Sequential ABBA — shared rank N4096

Identical workload, immutable CONT1186 C and CONT1187 D binaries, no parallel tests or compile during these four runs. All exit codes recorded below. This is not a SQLite benchmark.
### abba1187-A1 exit 0
```text
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=771.588 commit_ms=664.262 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 7.20s
	User time (seconds): 6.93
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:07.23
	Maximum resident set size (kbytes): 113120
```

### abba1187-A2 exit 0
```text
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=769.716 commit_ms=704.611 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 7.63s
	User time (seconds): 7.44
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:07.64
	Maximum resident set size (kbytes): 112020
```

### abba1187-B1 exit 0
```text
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=741.145 commit_ms=660.669 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 7.38s
	User time (seconds): 7.16
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:07.39
	Maximum resident set size (kbytes): 115384
```

### abba1187-B2 exit 0
```text
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=730.123 commit_ms=607.689 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1619 filtered out; finished in 7.00s
	User time (seconds): 6.89
	Elapsed (wall clock) time (h:mm:ss or m:ss): 0:07.01
	Maximum resident set size (kbytes): 114488
```

Medians A vs B: full 7.415 s -> 7.190 s, commit 684.437 ms -> 634.179 ms, peak RSS 109.932 MiB -> 112.242 MiB. Small sample; no asymptotic improvement claim. Ordering migration uncontrolled B -> D CPU 180.66 s -> 109.30 s, elapsed 181.23 s -> 134.26 s; no controlled ABBA for this full matrix.

## Remaining contract

Complete any unclosed ordering SIGKILL/other filters using the exact same candidate, no timeout increase. Profile residual weighted selection and class projection work; use actual touched-key updates and bound total allocator scratch, not just individual factor rows. Verify arbitrary dense/crossing and zero-width across independently certified semantics, including zero-column crash recovery. Avoid spending more iterations on already working small cases unless they block an original gate. Then ZDM #15 mixed/object/inverse/cascade groups and cumulative credits/FIFO parking; #16 integrated crash recertification; #17 bounded writer pause/progress. All original acceptance obligations preserved.
