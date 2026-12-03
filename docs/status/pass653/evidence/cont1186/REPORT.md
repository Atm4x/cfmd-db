# CONT1186 — bounded rank contraction, ZDM #14
Canonical input CONT1185. Rust 1.100.0. Offline locked, workspace check jobs 2, test jobs 1 (4 GiB memory limit), test debug 0, codegen units 256, incremental disabled. Start UTC 2026-11-30T21:00:03+00:00, evidence cutoff 2026-11-30T21:20:19.134684+00:00, elapsed 0:20:16.134684 before final packaging. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.
## Active cutover

Production rank changes in `crates/kernel-plan/src/runtime_impl/causal_graph_rank1132.rs` and `causal_tree_rank1131.rs`. Removed unbounded `SparseFactor1132::multiply` and old unrestricted `EqualityGraph1132::eliminate` bucket loop. `contract1186` uses bounded projection, exact semijoin support pruning and disjoint conditioning on smallest active separator domain if no projection fits. Each retained intermediate factor uses original local row budget (1+sum initial local sparse rows; temporary one-row excess signals refusal); no dense materialized result, no fallback to unbounded multiply. This is exact within the inherited capped-u64+1 rank semiring; it is not a new unbounded-integer count implementation. Valid public Bag endpoints require mass <= u64. Recursion may enumerate many assignments; neither universal work nor aggregate scratch bounds proved. Candidate A replaces unbounded path and uses per-axis weight vector for `select_class`, avoiding a fresh contraction at each binary-search probe. Candidate B adds full indexed fused bucket projection with boundary-support rejection for >=3 inputs, avoids per-pivot BTreeSet allocation, preserves prepared census local limit through final contraction and propagates pinned assignments before building cyclic histogram. Both new independent oracles passed. Dense K4 n16 first projection 4096 > local limit 1537, total weighted mass 3584671, all 16 retained marginals checked; 4013 class coordinate select/prefix checks across 240 random small tree/cyclic inputs. Candidate C retains B rank code byte-identically and fixes `NativeRelation::typed_from_rows` to preserve explicit row cardinality for zero-column TypedColumnar input. Direct zero-column Bag and Set Scan, B1 order/handle generations, one signed net insertion, old immutable snapshot, checkpoint/cold/compaction verified on all three storage profiles. Set fixture stays one tuple; no Set mutation or zero-column rolling migration claim. No change to structural Scan empty-column guard or durable key-product syntax guard. No new disk format or persistent owner. Old unused `recovered_native_relation` not edited.

## Candidate results and limitations

A complete 13-root ordering migration 3/3 in 156.29s, B 3/3 in 199.84s; both exact independent result/coordinate/signed delta, three attempts and cold compaction. B CPU user 199.42s vs A 155.62s, non-controlled runs, indicates a potential actual regression from additional fused bucket preparation. B crash `cont1185_order_predicate_crash_matrix` Directory `extent_reserved`, `extent_staged` verified; `before_prepare` did not reach marker within existing 60s, exit 101. No marker timeout increase. Profile of C live ordering matrix `/tmp/stack1186c.log`: `SparseFactor1132::bucket1186::visit` -> `CensusCofactor1182::from_sparse1184` -> `TreeRank1131::histogram_plan1183/histogram1180` -> `PayloadSection1130::visit_weighted`; overhead from visiting supported assignments still present, not the removed unbounded multiply. Second live stack `/tmp/stack1186c2.log` also reaches bucket1186::visit via CensusBoundary1182::from_left1183 -> TreeRank1131::census1181 -> PayloadSection1130::build_tree1131, so the shared projection work affects both census construction and address/weighted visitation. B shared-rank crash evidence is separate from ordering crash and from C constructor change. No full workspace test suite or SQLite comparison. Timings are individual runs, not ABBA; C N4096 ran alongside crash regression and ordering matrix. No compatibility, unrelated Legacy/vendor edits, guard weakening or factor cap increases.

## A (first bounded rank) — exact completed exits
- `a1186-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 3.34s
- `a1186-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 2.13s
- `a1186-cont1137_graph_fixed_variables_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 0.11s
- `a1186-cont1141_prepared_subset_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 0.42s
- `a1186-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 8.04s
- `a1186-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 156.29s
- `a1186-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 5.78s

## B (final rank, before zero-column constructor fix) — exact completed exits
- `b1186-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 2.97s
- `b1186-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 1.84s
- `b1186-cont1137_graph_fixed_variables_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 0.05s
- `b1186-cont1141_prepared_subset_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 0.37s
- `b1186-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 10.02s
- `b1186-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 23.49s
- `b1186-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 2.86s
- `b1186-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 4.81s
- `b1186-cont1179_shared_rank_crash_matrix_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 142.75s
- `b1186-cont1179_shared_rank_crash_matrix_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 142.62s
- `b1186-cont1179_shared_rank_crash_matrix_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 142.40s
- `b1186-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 7.30s
- `b1186-cont1182_cohort_boundary_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 0.03s
- `b1186-cont1183_` exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1612 filtered out; finished in 4.23s
- `b1186-cont1184_histogram_degenerate_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 0.01s
- `b1186-cont1185_order_predicate_crash_matrix` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 187.65s
- `b1186-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 199.84s
- `b1186-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 5.97s
- `b1186-cont1185_recursive_order_predicate` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out; finished in 0.48s
- `b1186-cont1186_` exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1612 filtered out; finished in 1.06s
- `b1186-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1604 filtered out; finished in 27.51s
- `b1186-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1586 filtered out; finished in 33.72s

## C (canonical rank + constructor fix) — exact completed exits
- `c1186-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 10.88s
- `c1186-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 201.93s
- `c1186-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 8.12s
- `c1186-cont1186_bounded_contraction_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 1.00s
- `c1186-cont1186_class_select_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 0.30s
- `c1186-zero` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 1.14s

- `check1186a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 49.63s
- `build1186a` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 34s
- `check1186b` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.97s
- `build1186b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 38s
- `check1186c` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 36.06s
- `build1186c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 47s

## Selected case evidence and timings

```text
a1186-cont1179_shared_rank_runtime_n4096
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=757.818 commit_ms=669.132 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
	User time (seconds): 7.90
	Maximum resident set size (kbytes): 116188
a1186-cont1185_order_predicate_migration_matrix
CONT1178_TOP_K mode=0 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=1 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=2 extended_order=true roots=13 attempts=3 PASS
	User time (seconds): 155.62
	Maximum resident set size (kbytes): 86600
a1186-cont1185_order_predicate_runtime_n4096
test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=598.748 commit_ms=136.389 native_requested=9728576 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
	User time (seconds): 5.70
	Maximum resident set size (kbytes): 98824
b1186-cont1179_shared_rank_crash_matrix_directory
CONT1179_SHARED_RANK_CRASH mode=0 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=before_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=after_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=0 point=after_commit PASS
	User time (seconds): 136.70
	Maximum resident set size (kbytes): 87952
b1186-cont1179_shared_rank_crash_matrix_encrypted
CONT1179_SHARED_RANK_CRASH mode=2 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=before_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=after_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=2 point=after_commit PASS
	User time (seconds): 136.96
	Maximum resident set size (kbytes): 87908
b1186-cont1179_shared_rank_crash_matrix_single_file
CONT1179_SHARED_RANK_CRASH mode=1 point=extent_reserved PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=extent_staged PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=before_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=after_prepare PASS
CONT1179_SHARED_RANK_CRASH mode=1 point=after_commit PASS
	User time (seconds): 136.32
	Maximum resident set size (kbytes): 87584
b1186-cont1179_shared_rank_runtime_n4096
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=723.935 commit_ms=640.918 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
	User time (seconds): 7.06
	Maximum resident set size (kbytes): 116520
b1186-cont1185_order_predicate_crash_matrix
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_reserved PASS
CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_staged PASS
	User time (seconds): 187.68
	Maximum resident set size (kbytes): 96316
b1186-cont1185_order_predicate_migration_matrix
CONT1178_TOP_K mode=0 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=1 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=2 extended_order=true roots=13 attempts=3 PASS
	User time (seconds): 199.42
	Maximum resident set size (kbytes): 84628
b1186-cont1185_order_predicate_runtime_n4096
test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=595.678 commit_ms=130.541 native_requested=9728576 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
	User time (seconds): 5.77
	Maximum resident set size (kbytes): 99068
b1186-cont1186_
test runtime_impl::cont1131_tree_oracle::cont1186_class_select_oracle ... CONT1186_CLASS_SELECT coordinates=4013 PASS
test runtime_impl::cont1186_bounded_contraction_oracle ... CONT1186_BOUNDED_CLIQUE n=16 local_limit=1537 first_projection=4096 total=3584671 PASS
	User time (seconds): 1.04
	Maximum resident set size (kbytes): 42056
c1186-cont1179_shared_rank_runtime_n4096
CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=1193.528 commit_ms=1060.839 native_requested=20130712 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
	User time (seconds): 8.50
	Maximum resident set size (kbytes): 116628
c1186-cont1185_order_predicate_migration_matrix
CONT1178_TOP_K mode=0 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=1 extended_order=true roots=13 attempts=3 PASS
CONT1178_TOP_K mode=2 extended_order=true roots=13 attempts=3 PASS
	User time (seconds): 196.44
	Maximum resident set size (kbytes): 87376
c1186-cont1185_order_predicate_runtime_n4096
test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=798.109 commit_ms=179.690 native_requested=9728576 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
	User time (seconds): 6.43
	Maximum resident set size (kbytes): 99504
c1186-cont1186_bounded_contraction_oracle
test runtime_impl::cont1186_bounded_contraction_oracle ... CONT1186_BOUNDED_CLIQUE n=16 local_limit=1537 first_projection=4096 total=3584671 PASS
	User time (seconds): 0.81
	Maximum resident set size (kbytes): 37004
c1186-cont1186_class_select_oracle
test runtime_impl::cont1131_tree_oracle::cont1186_class_select_oracle ... CONT1186_CLASS_SELECT coordinates=4013 PASS
	User time (seconds): 0.22
	Maximum resident set size (kbytes): 37624
c1186-zero
test tests::cont1186_zero_column_physical_scan ... CONT1186_ZERO_COLUMN_SCAN mode=0 Bag=3->4 Set=1 PASS
CONT1186_ZERO_COLUMN_SCAN mode=1 Bag=3->4 Set=1 PASS
CONT1186_ZERO_COLUMN_SCAN mode=2 Bag=3->4 Set=1 PASS
	User time (seconds): 0.11
	Maximum resident set size (kbytes): 69648
```

