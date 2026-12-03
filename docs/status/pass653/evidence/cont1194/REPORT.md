# CONT1194 — persistent partitioned Reduction support and stable witness labels

Canonical input CONT1193 C. First observed UTC 2026-12-01T00:55:45+00:00, evidence cutoff UTC 2026-12-01T01:15:11.135960+00:00, elapsed 0:19:26.135960 (excludes final packaging). Rust 1.100.0 offline locked, check jobs 2 and test jobs 1; test debug 0, codegen-units 256, incremental off; cgroup 4 GiB. Input manifest SHA256 checked against retained source directory (all entries OK). PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

`ReductionWeight1171.first` carries optional stable local order labels instead of positional rank vectors with sentinel MAX. Local weighted annotations use exact first label; multiplication joins disjoint witness axes and addition chooses lexicographically minimal ordered witness. General native contraction, TopK and shared-rank retrieve exact rows by label. The FirstWitness coordinate boundary still materializes ranks only where that existing interface requires them.

`ReductionPartition1194` certifies independent retained-key fibers by constructing the exact equality graph including gate=1 and hidden class=0. Every unfixed retained variable must occur in every participating role; every other cross-role variable must be fixed. Local equality and constant constraints are checked. Distinct groups have distinct first role-zero labels; their ordering is the lexicographic first tuple order. General crossing graphs outside that algebraic domain still use the existing exact native contraction, now with nonpositional witness. This is not a compatibility path; no guard or factor limit weakened.

The partitioned producer owns persistent group support (`ReductionSupport1194`): exact local mass, exact signed F64 accumulator, nonfinite count, ordered first class labels. No second raw row owner. Group cardinality is exact natural product; sum is exact measure-axis sum multiplied by all other local masses; quotient and first representative derive from exact ordered support. Missing local support suppresses a group except the canonical empty global aggregate. Nonfinite is rejected only for matched contributions. `visit_exact_changes` on persistent class maps issues signed count and first-label events, coalesces per fiber, removes displaced firsts before inserting new ones, recomputes only affected groups and patches output order/occurrences. Independent initial and cold builds reconstruct from admitted inputs; no new durable reader or disk format change. Protected local label ownership prevents equal-content replacement of source roles associated with retained support. Global scratch maps, persistent annotation retention, label growth and complete production work still need measurement.

Changed source paths before packaging metadata:
- `crates/kernel-plan/src/runtime_impl/causal_payload_product1130.rs`
- `crates/kernel-plan/src/runtime_impl/causal_rank_difference1136.rs`
- `crates/kernel-plan/src/runtime_impl/causal_reduction1171.rs`
- `crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`

## Evidence

Direct independent N4096 oracle: 10 comparisons across Count, Sum, Quotient; 270/273 shared support pages and 9424 cumulative PersistentAllocation bytes on measured local patch. Includes count-conserving representative reorder, multi-role key changes, cancellation, matched/unmatched nonfinite and empty global aggregate, pinned old root, independent full contraction. This is local support allocation, not total runtime, live or peak RSS. The full contraction is a separately computed exact oracle for the certified partitioned subcase. No universal work claim.

Rolling N4096 profiles with completed successful exits: 3/3. New fixture exercises native Bag Count and NativeSet Sum with typed order filter, folded join, target Union rewrite and two concurrent source edits, independent finite output, signed deltas and pinned prior view. See exact exits and per-attempt markers below; failed or uncompleted tests are not evidence of success. Reduction crash PASS markers in completed logs: 15 (see exact matrix exits). Do not infer completion of unrun profiles. Timings may overlap concurrent builds/tests; no ABBA claim unless explicitly noted. All allocator domain values in test logs are cumulative requested bytes; Global allocation, live/peak and aggregate scratch are unproven.

## Exact completed build/check exits

- `check1194stable` exit 101 — error: could not compile `kernel-plan` (lib test) due to 1 previous error; 41 warnings emitted
- `check1194a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.40s
- `build1194a` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 43s
- `check1194b` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 33.42s
- `build1194b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 40s

## Exact completed test exits

### a: {'success': 9, 'tests_passed': 9, 'ignored': 0}

- `a-cont1171_reduction_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 3.70s | WALL=3.71 CPU=3.68 RSS=36300
- `a-cont1171_reduction_exact_wide_and_nonfinite` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 0.05s | WALL=0.05 CPU=0.04 RSS=40376
- `a-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 32.39s | WALL=32.39 CPU=31.45 RSS=87356
- `a-cont1172_fused_bucket_selective_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=32380
- `a-cont1173_boundary_support_exact_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 0.03s | WALL=0.03 CPU=0.02 RSS=28492
- `a-cont1174_quotient_budget_and_empty` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=41596
- `a-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 7.31s | WALL=7.31 CPU=7.13 RSS=117564
- `a-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 4.40s | WALL=4.40 CPU=4.26 RSS=98192
- `a-cont1194_partitioned_reduction_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 2.88s | WALL=2.89 CPU=2.85 RSS=61064

### ar: {'success': 7, 'tests_passed': 7, 'ignored': 0}

- `ar-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 8.21s | WALL=8.21 CPU=7.95 RSS=83736
- `ar-cont1171_reduction_crash_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 142.52s | WALL=142.52 CPU=141.40 RSS=85812
- `ar-cont1171_reduction_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 4.07s | WALL=4.07 CPU=3.83 RSS=101324
- `ar-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 3.06s | WALL=3.06 CPU=2.91 RSS=78372
- `ar-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 4.73s | WALL=4.73 CPU=4.57 RSS=79476
- `ar-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 66.02s | WALL=66.02 CPU=65.14 RSS=86364
- `ar-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 96.00s | WALL=96.00 CPU=95.37 RSS=81572

### as: {'success': 12, 'tests_passed': 46, 'ignored': 2}

- `as-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 3.98s | WALL=3.97 CPU=3.94 RSS=47016
- `as-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 2.29s | WALL=2.28 CPU=2.28 RSS=47092
- `as-cont1187_zero_column_composed_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 2.56s | WALL=2.56 CPU=2.46 RSS=77448
- `as-cont1188_zero_column_crash_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 3.65s | WALL=3.65 CPU=3.26 RSS=76572
- `as-cont1188_zero_column_crash_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 3.38s | WALL=3.39 CPU=3.18 RSS=76228
- `as-cont1188_zero_column_crash_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 3.07s | WALL=3.07 CPU=2.87 RSS=76216
- `as-cont1191_persistent_support_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 0.09s | WALL=0.09 CPU=0.07 RSS=42376
- `as-cont1192_projected_control_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 12.63s | WALL=12.63 CPU=12.60 RSS=58288
- `as-cont1193_rolling_hidden_target_frontier` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 0.09s | WALL=0.09 CPU=0.03 RSS=74316
- `as-cont1193_rolling_order_only_target` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1639 filtered out; finished in 0.32s | WALL=0.32 CPU=0.27 RSS=75832
- `as-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1630 filtered out; finished in 26.26s | WALL=26.26 CPU=22.78 RSS=80536
- `as-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1612 filtered out; finished in 38.75s | WALL=38.75 CPU=30.82 RSS=76284

### b: {'success': 1, 'tests_passed': 1, 'ignored': 0}

- `b-cont1194_partitioned_rolling_n4096_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1642 filtered out; finished in 180.70s | WALL=180.71 CPU=178.95 RSS=167580

### bp: {'success': 2, 'tests_passed': 2, 'ignored': 0}

- `bp-cont1194_partitioned_rolling_n4096_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1642 filtered out; finished in 176.91s | WALL=176.91 CPU=175.24 RSS=168568
- `bp-cont1194_partitioned_rolling_n4096_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1642 filtered out; finished in 169.27s | WALL=169.27 CPU=168.12 RSS=169876

Pending at cutoff: none.

## Test markers

- `a-cont1179_shared_rank_runtime_n4096`: CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=837.647 commit_ms=423.692 native_requested=26929216 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- `a-cont1185_order_predicate_runtime_n4096`: test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=720.290 commit_ms=10.509 native_requested=11529432 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
- `a-cont1194_partitioned_reduction_n4096`: test runtime_impl::cont1194_partitioned_reduction_n4096 ... CONT1194_REDUCTION_N4096 n=4096 checks=10 shared=270/273 persistent_requested=9424 PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=0 point=extent_reserved PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=0 point=extent_staged PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=0 point=before_prepare PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=0 point=after_prepare PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=0 point=after_commit PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=1 point=extent_reserved PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=1 point=extent_staged PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=1 point=before_prepare PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=1 point=after_prepare PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=1 point=after_commit PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=2 point=extent_reserved PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=2 point=extent_staged PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=2 point=before_prepare PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=2 point=after_prepare PASS
- `ar-cont1171_reduction_crash_matrix`: CONT1171_REDUCTION_CRASH mode=2 point=after_commit PASS
- `ar-cont1171_reduction_runtime_n4096`: test tests::cont1171_reduction_runtime_n4096 ... CONT1171_REDUCTION_N4096 mass=68719476736 groups=64 build_ms=564.408 commit_ms=5.393 native_requested=10219984 PASS
- `as-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=extent_reserved PASS
- `as-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=extent_staged PASS
- `as-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=before_prepare PASS
- `as-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=after_prepare PASS
- `as-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=after_commit PASS
- `as-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=extent_reserved PASS
- `as-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=extent_staged PASS
- `as-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=before_prepare PASS
- `as-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=after_prepare PASS
- `as-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=after_commit PASS
- `as-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=extent_reserved PASS
- `as-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=extent_staged PASS
- `as-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=before_prepare PASS
- `as-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=after_prepare PASS
- `as-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=after_commit PASS
- `as-cont1191_persistent_support_delta_n4096`: test runtime_impl::cont1191_persistent_support_delta_n4096 ... CONT1191_SUPPORT_N4096 n=4096 all_shared=132/139 group_shared=132/139 persistent_requested=8696 raw_root_reuse=1 cross_group_root_reuse=1 PASS
- `b-cont1194_partitioned_rolling_n4096_directory`: test tests::cont1194_partitioned_rolling_n4096_directory ... CONT1194_REDUCTION_EDIT mode=0 tx=2460020 ms=873.354 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 4, output_changes: 4, witness_changes: 8 } persistent_requested=1598648 metadata_requested=10232288 native_requested=24395600
- `b-cont1194_partitioned_rolling_n4096_directory`: CONT1194_REDUCTION_CAPTURE mode=0 attempt=0 ms=1190.276 scan_rows=16388 work=ReductionWork1194 { full_builds: 2, full_classes: 16390, patches: 0, diff_callbacks: 0, changed_classes: 0, affected_fibers: 0, output_changes: 0, witness_changes: 0 } persistent_requested=117559336 metadata_requested=1346208 native_requested=12813024
- `b-cont1194_partitioned_rolling_n4096_directory`: CONT1194_REDUCTION_EDIT mode=0 tx=2460031 ms=779.479 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 8, output_changes: 8, witness_changes: 8 } persistent_requested=1577736 metadata_requested=9706304 native_requested=24139568
- `b-cont1194_partitioned_rolling_n4096_directory`: CONT1194_REDUCTION_CAPTURE mode=0 attempt=1 ms=90.648 scan_rows=4 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, changed_classes: 4, affected_fibers: 4, output_changes: 4, witness_changes: 4 } persistent_requested=787432 metadata_requested=265672 native_requested=666176
- `b-cont1194_partitioned_rolling_n4096_directory`: CONT1194_REDUCTION_EDIT mode=0 tx=2460032 ms=727.627 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 8, output_changes: 8, witness_changes: 8 } persistent_requested=1591096 metadata_requested=9704416 native_requested=24127568
- `b-cont1194_partitioned_rolling_n4096_directory`: CONT1194_REDUCTION_CAPTURE mode=0 attempt=2 ms=117.880 scan_rows=4 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, changed_classes: 4, affected_fibers: 4, output_changes: 4, witness_changes: 4 } persistent_requested=800136 metadata_requested=265968 native_requested=663768
- `b-cont1194_partitioned_rolling_n4096_directory`: CONT1194_REDUCTION_ROLLING_N4096 mode=0 n=4096 attempts=3 build_ms=1024.059 migration_ms=118169.681 initial_work=ReductionWork1194 { full_builds: 2, full_classes: 16390, patches: 0, diff_callbacks: 0, changed_classes: 0, affected_fibers: 0, output_changes: 0, witness_changes: 0 } migration_persistent_requested=122316664 migration_metadata_requested=95399040 migration_native_requested=3347597896 PASS
- `bp-cont1194_partitioned_rolling_n4096_encrypted`: test tests::cont1194_partitioned_rolling_n4096_encrypted ... CONT1194_REDUCTION_EDIT mode=2 tx=2462020 ms=808.155 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 4, output_changes: 4, witness_changes: 8 } persistent_requested=1598616 metadata_requested=10232288 native_requested=24395600
- `bp-cont1194_partitioned_rolling_n4096_encrypted`: CONT1194_REDUCTION_CAPTURE mode=2 attempt=0 ms=1206.521 scan_rows=16388 work=ReductionWork1194 { full_builds: 2, full_classes: 16390, patches: 0, diff_callbacks: 0, changed_classes: 0, affected_fibers: 0, output_changes: 0, witness_changes: 0 } persistent_requested=117559336 metadata_requested=1346208 native_requested=12813024
- `bp-cont1194_partitioned_rolling_n4096_encrypted`: CONT1194_REDUCTION_EDIT mode=2 tx=2462031 ms=697.399 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 8, output_changes: 8, witness_changes: 8 } persistent_requested=1577736 metadata_requested=9706304 native_requested=24139568
- `bp-cont1194_partitioned_rolling_n4096_encrypted`: CONT1194_REDUCTION_CAPTURE mode=2 attempt=1 ms=86.280 scan_rows=4 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, changed_classes: 4, affected_fibers: 4, output_changes: 4, witness_changes: 4 } persistent_requested=787432 metadata_requested=265672 native_requested=666176
- `bp-cont1194_partitioned_rolling_n4096_encrypted`: CONT1194_REDUCTION_EDIT mode=2 tx=2462032 ms=818.765 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 8, output_changes: 8, witness_changes: 8 } persistent_requested=1591096 metadata_requested=9704416 native_requested=24127568
- `bp-cont1194_partitioned_rolling_n4096_encrypted`: CONT1194_REDUCTION_CAPTURE mode=2 attempt=2 ms=88.862 scan_rows=4 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, changed_classes: 4, affected_fibers: 4, output_changes: 4, witness_changes: 4 } persistent_requested=800136 metadata_requested=265968 native_requested=663768
- `bp-cont1194_partitioned_rolling_n4096_encrypted`: CONT1194_REDUCTION_ROLLING_N4096 mode=2 n=4096 attempts=3 build_ms=1149.554 migration_ms=120465.774 initial_work=ReductionWork1194 { full_builds: 2, full_classes: 16390, patches: 0, diff_callbacks: 0, changed_classes: 0, affected_fibers: 0, output_changes: 0, witness_changes: 0 } migration_persistent_requested=122316664 migration_metadata_requested=95399040 migration_native_requested=3347597896 PASS
- `bp-cont1194_partitioned_rolling_n4096_single_file`: test tests::cont1194_partitioned_rolling_n4096_single_file ... CONT1194_REDUCTION_EDIT mode=1 tx=2461020 ms=852.277 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 4, output_changes: 4, witness_changes: 8 } persistent_requested=1598616 metadata_requested=10232288 native_requested=24395600
- `bp-cont1194_partitioned_rolling_n4096_single_file`: CONT1194_REDUCTION_CAPTURE mode=1 attempt=0 ms=1073.748 scan_rows=16388 work=ReductionWork1194 { full_builds: 2, full_classes: 16390, patches: 0, diff_callbacks: 0, changed_classes: 0, affected_fibers: 0, output_changes: 0, witness_changes: 0 } persistent_requested=117559336 metadata_requested=1346208 native_requested=12813024
- `bp-cont1194_partitioned_rolling_n4096_single_file`: CONT1194_REDUCTION_EDIT mode=1 tx=2461031 ms=696.285 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 8, output_changes: 8, witness_changes: 8 } persistent_requested=1577736 metadata_requested=9706304 native_requested=24139568
- `bp-cont1194_partitioned_rolling_n4096_single_file`: CONT1194_REDUCTION_CAPTURE mode=1 attempt=1 ms=102.950 scan_rows=4 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, changed_classes: 4, affected_fibers: 4, output_changes: 4, witness_changes: 4 } persistent_requested=787432 metadata_requested=265672 native_requested=666176
- `bp-cont1194_partitioned_rolling_n4096_single_file`: CONT1194_REDUCTION_EDIT mode=1 tx=2461032 ms=752.445 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, changed_classes: 8, affected_fibers: 8, output_changes: 8, witness_changes: 8 } persistent_requested=1591096 metadata_requested=9704416 native_requested=24127568
- `bp-cont1194_partitioned_rolling_n4096_single_file`: CONT1194_REDUCTION_CAPTURE mode=1 attempt=2 ms=133.028 scan_rows=4 work=ReductionWork1194 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, changed_classes: 4, affected_fibers: 4, output_changes: 4, witness_changes: 4 } persistent_requested=800136 metadata_requested=265968 native_requested=663768
- `bp-cont1194_partitioned_rolling_n4096_single_file`: CONT1194_REDUCTION_ROLLING_N4096 mode=1 n=4096 attempts=3 build_ms=1114.749 migration_ms=117577.243 initial_work=ReductionWork1194 { full_builds: 2, full_classes: 16390, patches: 0, diff_callbacks: 0, changed_classes: 0, affected_fibers: 0, output_changes: 0, witness_changes: 0 } migration_persistent_requested=122316664 migration_metadata_requested=95399040 migration_native_requested=3347597896 PASS

### Ordinary N4096 regression scope

CONT1193 report's native cumulative requested on typed ordering and shared rank was 11,529,096 and 25,218,688 bytes; A in CONT1194 reports 11,529,432 and 26,929,216 bytes, respectively. The shared-rank increase is 1,710,528 bytes (+6.78%). Timing is uncontrolled. The witness representation now clones full stable order labels in general contraction annotations; investigate borrowing labels for the duration of a contraction, or an exact compact immutable label owner, to reduce this cost without restoring positional identities. The allocation attribution to this representation is a hypothesis, not an isolated profile. No ABBA run completed in this iteration. A and B have identical active production source; B adds only the new rolling test fixture. A's regression exits are production-source evidence, not reruns on B.

Directory rolling passed cold recovery and compaction. Retry captures each visit 4 Scan rows and 4 fibers over two materializations; 0 full classes versus 16390 in initial capture. Capture 1/2 cumulative requested: persistent 787432/800136; metadata 265672/265968; native 666176/663768 bytes. The entire migration clock and domain allocation census include test callback finite oracles, full output checks, signed delta visits and concurrent commits: Directory 118169.681 ms and 3347597896 native bytes are NOT isolated production costs. Separate those phases in the next cycle, particularly the expensive output/coordinate verification path. The redundant sequential SingleFile run was stopped after starting because an independent SingleFile run was already in progress; it is not counted.


## Limits and next cutover

The partitioned contract does not cover arbitrary crossing, key variables absent from some roles, or nonfixed shared eliminated variables. General `reduce_weights1178` still rebuilds factor tables; TopK/Rank/Witness/Anti derived roles still require exact affected-support propagation. Need separator-conditioned support messages with a certified boundary for partial retained incidence, avoiding enumeration of unaffected group products. Do not retain obsolete positional state or add a second raw owner. The first-witness external coordinate boundary remains positional by contract. Test repeated fractional label growth/rebalance; quantify persistent retention, Global scratch including event-map overhead, allocation live/peak, visited-node counts and cumulative migration budget. Graph changed support contraction, dictionary and historical pruning, raw_last_varying, nonstructural keyless quotient and uniform producer remain. No workspace full suite or SQLite comparison. Do not promote #14 from scoped support tests; arbitrary typed crossing/rank and aggregate scratch/touched-key/output-sensitive production work remain. Then #15 mixed/object/inverse/cascade groups and cumulative credit/FIFO parking; #16 integrated crash recertification; #17 bounded writer pause/progress. All original acceptance retained. No unrelated H expansion.
