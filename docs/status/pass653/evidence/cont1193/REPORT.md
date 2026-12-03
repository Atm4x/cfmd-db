# CONT1193 — certified incremental rolling target capture

Canonical input CONT1192 C; canonical output CONT1193 C. First observed UTC 2026-12-01T00:35:07+00:00, evidence cutoff UTC 2026-12-01T00:54:34.439626+00:00, elapsed 0:19:27.439626 (excludes final packaging). Rust 1.100.0 (0ef1bc386 2026-11-09), offline locked, check jobs 2 and test jobs 1; test debug 0, codegen-units 256, incremental off; cgroup 4 GiB. Input manifest SHA256 checked against retained source directory (all entries OK). PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

The prior private target's payload chronology was discarded by `advance_migration1119` -> `seed_lazy_bag1123`, even when the admitted physical target delta was already exact. Replace it with direct prior-target transition. `CertifiedMigrationTargetTransition1193` is issued from `CertifiedMigrationReuse1086::semantic_delta_from_prior1089`, holding exact prior and new `Arc<DirectRelationSetRoot>` and per-relation net edits. Binding is pointer identity of both root owners, not digest. The retained observer's old leaf must share immutable passthrough content with the certified prior; new leaf must be the exact certified target leaf. The issuer validates common transport and target context, advancing source and target revisions, contiguous source-effect suffix, exact touched physical handles, row removal/birth counts, and graph placement. No visible edit may still advance the certified frontier. Row-local/passthrough/partial Bag rewrites preserve untouched relative order, graph rewrites can reorder touched stable handles.

`PayloadSourceTransition1193` admits either a Carrier edge or this private migration transition. Ordinary commit path unchanged in meaning. Structural Scan uses exact target touched handles; for graph order changes remove all touched selected survivors (including equal raw/class) in old order then reinsert by new rank, so stable B1 provenance and the untouched relative order remain authoritative. No scan of survivors for position translation. SemanticKey/Mux consume exact persistent source-class changes as in CONT1192. `capture_migration1193` accepts only a pristine private single-epoch payload chronology (frontier zero, matching revision/projection/mass, no baseline or published ordering maps), advances the payload endpoint and then creates a fresh private seed. Published passthrough chronology rebind remains separate and takes precedence; do not transfer published FIFO history into an unrelated target seed. NativeSet shares the same typed transition. First capture and independent cold import retain full construction/validation. Uniform and nonstructural producers remain distinct active contracts; changed derived roles beyond SemanticKey/Mux can still fully rebuild. No disk format change, no compatibility reader, second persistent row owner, SQL route, guard weakening or factor-limit increase. No unrelated Legacy/vendor edits.

Changed source paths before packaging metadata:
- `crates/kernel-plan/src/direct_relation_root.rs`
- `crates/kernel-plan/src/runtime_impl/bundle/gamma_pair.rs`
- `crates/kernel-plan/src/runtime_impl/bundle/revision_build.rs`
- `crates/kernel-plan/src/runtime_impl/causal_key_product1127.rs`
- `crates/kernel-plan/src/runtime_impl/causal_payload_product1130.rs`
- `crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs`
- `crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`
- `crates/kernel-plan/src/runtime_impl/owner_types.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`

## Independent oracles and rolling N4096

The inherited folded-text projected Union + projected Scan query exercises SemanticKey and Mux. New per-capture counters separate initial capture from later attempts. Final C: each initial capture 4104 Scan rows and 8198 control classes, two full producers. Each retry two Scan rows, zero full control producers/classes, two patches, four diff/presence callbacks, four then three row changes and one count-only on second retry. Across Directory/SingleFile/Encrypted, 3 attempts each, two concurrent source edits, independent physical B1/signed coordinate delta, pinned old view and cold checkpoint/compaction/reopen. The new order-only target test rewrites A through projected TopK over Join(A,B); edit B's order key while retaining A's target row values and handle set. Three stable rows move; exact independent order coordinates and native Set result, both cold and compaction, checked. Hidden-frontier test uses a partial Bag filter and creates an excluded row: B1 next slot advances 2->3, all six roles and tree root shared, zero Scan rows, exact independent cold result. No proof of arbitrary derived-control incremental work from these finite tests.

### N4096 allocation scope

All three C profiles report whole migration cumulative PersistentAllocation 86083336, MetadataAllocation 164523496, NativeAllocation 44026176 bytes. CONT1192 C report baseline 157715480 / 165046120 / 57006368. Reductions 45.42% persistent, 0.32% metadata and 22.77% native. These are requested bytes (not live, peak, RSS or aggregate Global scratch), including concurrent edits; same fixture and deterministic counters, time runs overlap other tests and are not a controlled ABBA unless explicitly indicated. Initial capture 85858880 / 1774328 / 7139480; retry 1 65904 / 1347552 / 11648; retry 2 16040 / 1347152 / 2888. Combined retry cumulative persistent 81944 bytes; metadata 2694704; native 14536. Baseline CONT1192 rerun Directory: same exact requested bytes and 8198 classes on each attempt; migration_ms=7609.021 (uncontrolled). C Directory/SingleFile/Encrypted migration_ms=6515.847/6492.969/6069.120 (uncontrolled). Native runtime requested for unrelated order-predicate and shared-rank N4096 remains 11529096 and 25218688 as in CONT1192 B; no claim that this cutover resolves earlier ordinary HEAD allocation growth. No general complexity claim. Note nontrivial metadata still consumed in each retry; further isolate actual derivative/capture/scratch costs rather than count only control producer visits.

## Exact completed exits

- `check1193a` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.67s
- `build1193a` exit 101 — error: could not compile `kernel-plan` (lib test) due to 7 previous errors; 41 warnings emitted
- `build1193b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 34s
- `check1193c` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.39s
- `build1193c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 35s

A test build failed only from an omitted `DeferredPhysicalObservation413` test import; fixed before B. B validates scoped rolling and order-only, C additionally strengthens transition binding and adds hidden-frontier test. Only final C exits count for final source (cx is the exact same C binary, parallel independent encrypted crash filter).

### A1192: 1 nonempty successes, 0 nonzero exits, 0 empty, 1 passed, 0 ignored

- `a1192-cont1192_projected_control_rolling_n4096_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 29.46s | WALL=29.51 CPU=26.63 RSS=128064

### ABBAA1: 2 nonempty successes, 0 nonzero exits, 0 empty, 2 passed, 0 ignored

- `abbaA1-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 6.77s | WALL=6.77 CPU=6.58 RSS=113040
- `abbaA1-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 4.21s | WALL=4.23 CPU=4.04 RSS=96996

### ABBAA2: 2 nonempty successes, 0 nonzero exits, 0 empty, 2 passed, 0 ignored

- `abbaA2-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 6.85s | WALL=6.85 CPU=6.73 RSS=113436
- `abbaA2-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 3.97s | WALL=3.97 CPU=3.84 RSS=96680

### ABBAB1: 2 nonempty successes, 0 nonzero exits, 0 empty, 2 passed, 0 ignored

- `abbaB1-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 6.76s | WALL=6.76 CPU=6.61 RSS=116580
- `abbaB1-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 3.98s | WALL=3.98 CPU=3.87 RSS=100720

### ABBAB2: 2 nonempty successes, 0 nonzero exits, 0 empty, 2 passed, 0 ignored

- `abbaB2-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 6.73s | WALL=6.73 CPU=6.58 RSS=116808
- `abbaB2-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 4.09s | WALL=4.09 CPU=3.97 RSS=100384

### B: 2 nonempty successes, 0 nonzero exits, 0 empty, 2 passed, 0 ignored

- `b-cont1192_projected_control_rolling_n4096_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1637 filtered out; finished in 26.15s | WALL=26.15 CPU=25.80 RSS=126420
- `b-cont1193_rolling_order_only_target` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1637 filtered out; finished in 0.25s | WALL=0.25 CPU=0.21 RSS=75532

### C: 51 nonempty successes, 0 nonzero exits, 0 empty, 85 passed, 2 ignored

- `c-cont1104_filter_lease_staging_wal_crash_all_profiles` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 10.00s | WALL=10.00 CPU=9.44 RSS=77704
- `c-cont1104_filter_query_two_optimistic_retries` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.39s | WALL=0.39 CPU=0.33 RSS=73432
- `c-cont1105_ordered_query_changed_dependencies` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.83s | WALL=0.83 CPU=0.68 RSS=73204
- `c-cont1105_union_optimistic_staging_wal_crash` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 17.99s | WALL=17.99 CPU=17.30 RSS=82868
- `c-cont1106_nonlinear_middle_delete_reorder_durable` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.56s | WALL=1.56 CPU=1.37 RSS=72876
- `c-cont1106_private_graph_stable_placement_and_cold_fifo` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.06s | WALL=1.06 CPU=1.04 RSS=51492
- `c-cont1107_nonlinear_middle_delete_reorder_positive_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.51s | WALL=1.51 CPU=1.28 RSS=72932
- `c-cont1107_nonlinear_multi_query_concurrent_writers` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.18s | WALL=1.18 CPU=1.23 RSS=78936
- `c-cont1107_nonlinear_residual_staging_wal_crash` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 8.74s | WALL=8.74 CPU=8.17 RSS=80224
- `c-cont1109_chained_nonmonotone_unary_and_rowlocal` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 3.53s | WALL=3.53 CPU=3.36 RSS=74860
- `c-cont1118_independent_deferred_materializations` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.23s | WALL=1.23 CPU=1.13 RSS=73904
- `c-cont1118_live_lifecycle_query_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 17.23s | WALL=17.23 CPU=15.39 RSS=75684
- `c-cont1118_mixed_prepared_candidate_races` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.55s | WALL=1.55 CPU=1.37 RSS=74736
- `c-cont1119_field_lifecycle_query_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 10.58s | WALL=10.58 CPU=9.68 RSS=75428
- `c-cont1119_graph_lifecycle_query_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 11.50s | WALL=11.51 CPU=10.58 RSS=75600
- `c-cont1119_large_transformed_count_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 17.38s | WALL=17.38 CPU=15.35 RSS=111920
- `c-cont1119_transformed_gamma_primary_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.83s | WALL=1.83 CPU=1.66 RSS=77104
- `c-cont1119_transformed_observation_lease` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 2.58s | WALL=2.58 CPU=1.81 RSS=76632
- `c-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 4.21s | WALL=4.21 CPU=4.12 RSS=47392
- `c-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 2.53s | WALL=2.53 CPU=2.43 RSS=46744
- `c-cont1133_union_passthrough` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.77s | WALL=1.77 CPU=1.54 RSS=77448
- `c-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 8.48s | WALL=8.48 CPU=8.21 RSS=84992
- `c-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 22.70s | WALL=22.71 CPU=22.40 RSS=86592
- `c-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 2.93s | WALL=2.94 CPU=2.81 RSS=78880
- `c-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 5.35s | WALL=5.35 CPU=5.15 RSS=79768
- `c-cont1179_exact_wide_rank_and_support_budget` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.08s | WALL=0.08 CPU=0.07 RSS=45456
- `c-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 70.06s | WALL=70.06 CPU=67.67 RSS=88208
- `c-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 7.72s | WALL=7.72 CPU=7.27 RSS=116748
- `c-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 94.12s | WALL=94.12 CPU=92.66 RSS=82936
- `c-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 4.17s | WALL=4.18 CPU=3.99 RSS=100040
- `c-cont1185_recursive_order_predicate` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.47s | WALL=0.47 CPU=0.38 RSS=73572
- `c-cont1187_order_crash_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 150.07s | WALL=150.07 CPU=146.48 RSS=81612
- `c-cont1187_order_crash_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 143.41s | WALL=143.41 CPU=143.10 RSS=81488
- `c-cont1187_zero_column_composed_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 2.55s | WALL=2.55 CPU=2.43 RSS=76872
- `c-cont1188_sparse_scan_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 1.19s | WALL=1.19 CPU=1.09 RSS=81232
- `c-cont1188_zero_column_crash_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 3.78s | WALL=3.78 CPU=3.32 RSS=75368
- `c-cont1188_zero_column_crash_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 3.30s | WALL=3.30 CPU=3.07 RSS=76164
- `c-cont1188_zero_column_crash_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 3.27s | WALL=3.27 CPU=3.09 RSS=75432
- `c-cont1191_active_class_support_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.41s | WALL=0.41 CPU=0.40 RSS=34956
- `c-cont1191_branch_transition_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=29472
- `c-cont1191_persistent_support_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.06s | WALL=0.06 CPU=0.05 RSS=42588
- `c-cont1191_support_mass_reuse_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=35280
- `c-cont1192_control_provenance_codec` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=34244
- `c-cont1192_projected_control_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 13.35s | WALL=13.35 CPU=13.18 RSS=58116
- `c-cont1192_projected_control_rolling_n4096_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 25.73s | WALL=25.73 CPU=25.34 RSS=125408
- `c-cont1192_projected_control_rolling_n4096_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 24.28s | WALL=24.28 CPU=23.93 RSS=125876
- `c-cont1192_projected_control_rolling_n4096_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 21.19s | WALL=21.19 CPU=20.96 RSS=125600
- `c-cont1193_rolling_hidden_target_frontier` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.06s | WALL=0.06 CPU=0.04 RSS=72896
- `c-cont1193_rolling_order_only_target` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 0.26s | WALL=0.26 CPU=0.22 RSS=74440
- `c-ingress_i0019` exit 0 — test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 1629 filtered out; finished in 27.23s | WALL=27.25 CPU=23.61 RSS=80036
- `c-parallel_history_` exit 0 — test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1611 filtered out; finished in 36.18s | WALL=36.19 CPU=28.30 RSS=78844

### CX: 1 nonempty successes, 0 nonzero exits, 0 empty, 1 passed, 0 ignored

- `cx-cont1187_order_crash_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1638 filtered out; finished in 148.96s | WALL=148.96 CPU=145.85 RSS=81624

Final C (including cx) 52 nonempty successful filters, 0 nonzero exits, 0 empty. Rolling 3/3; ordering SIGKILL 3/3 profiles (15/15 killpoints); zero-column 3/3 (15/15). Pending at cutoff (not counted): none.

## Measured markers (N4096, oracles and crash)

- `a1192-cont1192_projected_control_rolling_n4096_directory`: test tests::cont1192_projected_control_rolling_n4096_directory ... CONT1192_ROLLING_EDIT mode=0 tx=2449020 ms=1067.991 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=112328 metadata_requested=30908848 native_requested=17361488
- `a1192-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=0 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `a1192-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_EDIT mode=0 tx=2449031 ms=1175.640 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=110648 metadata_requested=30910032 native_requested=17353648
- `a1192-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=1 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `a1192-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_EDIT mode=0 tx=2449032 ms=1446.051 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 6, count_only: 2 } persistent_requested=30936 metadata_requested=30909888 native_requested=17607008
- `a1192-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=2 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `a1192-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_N4096 mode=0 n=4096 roots=6 attempts=3 build_ms=559.902 migration_ms=7609.021 initial_work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } migration_persistent_requested=157715480 migration_metadata_requested=165046120 migration_native_requested=57006368 PASS
- `abbaA1-cont1179_shared_rank_runtime_n4096`: CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=754.226 commit_ms=403.493 native_requested=25218688 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- `abbaA1-cont1185_order_predicate_runtime_n4096`: test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=570.743 commit_ms=11.600 native_requested=11529096 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
- `abbaA2-cont1179_shared_rank_runtime_n4096`: CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=741.984 commit_ms=398.099 native_requested=25218688 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- `abbaA2-cont1185_order_predicate_runtime_n4096`: test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=508.407 commit_ms=10.837 native_requested=11529096 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
- `abbaB1-cont1179_shared_rank_runtime_n4096`: CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=755.531 commit_ms=393.924 native_requested=25218688 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- `abbaB1-cont1185_order_predicate_runtime_n4096`: test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=522.689 commit_ms=10.390 native_requested=11529096 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
- `abbaB2-cont1179_shared_rank_runtime_n4096`: CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=770.504 commit_ms=455.193 native_requested=25218688 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- `abbaB2-cont1185_order_predicate_runtime_n4096`: test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=514.616 commit_ms=10.012 native_requested=11529096 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
- `b-cont1192_projected_control_rolling_n4096_directory`: test tests::cont1192_projected_control_rolling_n4096_directory ... CONT1192_ROLLING_EDIT mode=0 tx=2449020 ms=1011.198 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=112328 metadata_requested=30908848 native_requested=17361488
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1193_CAPTURE mode=0 attempt=0 ms=583.549 scan_rows=4104 persistent_requested=85858880 metadata_requested=1774328 native_requested=7139480
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=0 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_EDIT mode=0 tx=2449031 ms=1177.774 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=110648 metadata_requested=30910032 native_requested=17353648
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1193_CAPTURE mode=0 attempt=1 ms=65.290 scan_rows=2 persistent_requested=65904 metadata_requested=1347552 native_requested=11648
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=1 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, presence_changes: 4, row_changes: 4, count_only: 0 }
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_EDIT mode=0 tx=2449032 ms=1187.873 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 6, count_only: 2 } persistent_requested=30936 metadata_requested=30909888 native_requested=17607008
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1193_CAPTURE mode=0 attempt=2 ms=67.204 scan_rows=2 persistent_requested=16040 metadata_requested=1347152 native_requested=2888
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=2 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, presence_changes: 4, row_changes: 3, count_only: 1 }
- `b-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_N4096 mode=0 n=4096 roots=6 attempts=3 build_ms=421.536 migration_ms=6590.075 initial_work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } migration_persistent_requested=86083336 migration_metadata_requested=164523496 migration_native_requested=44026176 PASS
- `b-cont1193_rolling_order_only_target`: test tests::cont1193_rolling_order_only_target ... CONT1193_ORDER_ONLY stable_rows=3 moved=3 scan_rows=8 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 7, diff_callbacks: 10, presence_changes: 0, row_changes: 0, count_only: 0 } set_reuse=(1, 2, 6) PASS
- `c-cont1179_shared_rank_runtime_n4096`: CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=845.221 commit_ms=475.478 native_requested=25218688 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- `c-cont1185_order_predicate_runtime_n4096`: test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=600.242 commit_ms=11.168 native_requested=11529096 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_reserved PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_staged PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=before_prepare PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_prepare PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_commit PASS
- `c-cont1187_order_crash_single_file`: CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_reserved PASS
- `c-cont1187_order_crash_single_file`: CONT1178_TOP_K_CRASH mode=1 extended_order=true point=extent_staged PASS
- `c-cont1187_order_crash_single_file`: CONT1178_TOP_K_CRASH mode=1 extended_order=true point=before_prepare PASS
- `c-cont1187_order_crash_single_file`: CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_prepare PASS
- `c-cont1187_order_crash_single_file`: CONT1178_TOP_K_CRASH mode=1 extended_order=true point=after_commit PASS
- `c-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=extent_reserved PASS
- `c-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=extent_staged PASS
- `c-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=before_prepare PASS
- `c-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=after_prepare PASS
- `c-cont1188_zero_column_crash_directory`: CONT1188_ZERO_COLUMN_CRASH mode=0 point=after_commit PASS
- `c-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=extent_reserved PASS
- `c-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=extent_staged PASS
- `c-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=before_prepare PASS
- `c-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=after_prepare PASS
- `c-cont1188_zero_column_crash_encrypted`: CONT1188_ZERO_COLUMN_CRASH mode=2 point=after_commit PASS
- `c-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=extent_reserved PASS
- `c-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=extent_staged PASS
- `c-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=before_prepare PASS
- `c-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=after_prepare PASS
- `c-cont1188_zero_column_crash_single_file`: CONT1188_ZERO_COLUMN_CRASH mode=1 point=after_commit PASS
- `c-cont1191_persistent_support_delta_n4096`: test runtime_impl::cont1191_persistent_support_delta_n4096 ... CONT1191_SUPPORT_N4096 n=4096 all_shared=132/139 group_shared=132/139 persistent_requested=8696 raw_root_reuse=1 cross_group_root_reuse=1 PASS
- `c-cont1192_projected_control_rolling_n4096_directory`: test tests::cont1192_projected_control_rolling_n4096_directory ... CONT1192_ROLLING_EDIT mode=0 tx=2449020 ms=1115.484 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=112328 metadata_requested=30908848 native_requested=17361488
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1193_CAPTURE mode=0 attempt=0 ms=575.944 scan_rows=4104 persistent_requested=85858880 metadata_requested=1774328 native_requested=7139480
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=0 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_EDIT mode=0 tx=2449031 ms=1319.205 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=110648 metadata_requested=30910032 native_requested=17353648
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1193_CAPTURE mode=0 attempt=1 ms=127.534 scan_rows=2 persistent_requested=65904 metadata_requested=1347552 native_requested=11648
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=1 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, presence_changes: 4, row_changes: 4, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_EDIT mode=0 tx=2449032 ms=1037.425 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 6, count_only: 2 } persistent_requested=30936 metadata_requested=30909888 native_requested=17607008
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1193_CAPTURE mode=0 attempt=2 ms=57.761 scan_rows=2 persistent_requested=16040 metadata_requested=1347152 native_requested=2888
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=2 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, presence_changes: 4, row_changes: 3, count_only: 1 }
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_N4096 mode=0 n=4096 roots=6 attempts=3 build_ms=414.988 migration_ms=6515.847 initial_work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } migration_persistent_requested=86083336 migration_metadata_requested=164523496 migration_native_requested=44026176 PASS
- `c-cont1192_projected_control_rolling_n4096_encrypted`: test tests::cont1192_projected_control_rolling_n4096_encrypted ... CONT1192_ROLLING_EDIT mode=2 tx=2451020 ms=1023.495 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=112296 metadata_requested=30908848 native_requested=17361488
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1193_CAPTURE mode=2 attempt=0 ms=730.831 scan_rows=4104 persistent_requested=85858880 metadata_requested=1774328 native_requested=7139480
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_CAPTURE mode=2 attempt=0 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_EDIT mode=2 tx=2451031 ms=1085.703 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=110648 metadata_requested=30910032 native_requested=17353648
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1193_CAPTURE mode=2 attempt=1 ms=58.876 scan_rows=2 persistent_requested=65904 metadata_requested=1347552 native_requested=11648
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_CAPTURE mode=2 attempt=1 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, presence_changes: 4, row_changes: 4, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_EDIT mode=2 tx=2451032 ms=989.688 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 6, count_only: 2 } persistent_requested=30936 metadata_requested=30909888 native_requested=17607008
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1193_CAPTURE mode=2 attempt=2 ms=56.021 scan_rows=2 persistent_requested=16040 metadata_requested=1347152 native_requested=2888
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_CAPTURE mode=2 attempt=2 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, presence_changes: 4, row_changes: 3, count_only: 1 }
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_N4096 mode=2 n=4096 roots=6 attempts=3 build_ms=513.223 migration_ms=6069.120 initial_work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } migration_persistent_requested=86083336 migration_metadata_requested=164523496 migration_native_requested=44026176 PASS
- `c-cont1192_projected_control_rolling_n4096_single_file`: test tests::cont1192_projected_control_rolling_n4096_single_file ... CONT1192_ROLLING_EDIT mode=1 tx=2450020 ms=1123.563 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=112296 metadata_requested=30908848 native_requested=17361488
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1193_CAPTURE mode=1 attempt=0 ms=635.168 scan_rows=4104 persistent_requested=85858880 metadata_requested=1774328 native_requested=7139480
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_CAPTURE mode=1 attempt=0 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_EDIT mode=1 tx=2450031 ms=1063.313 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=110648 metadata_requested=30910032 native_requested=17353648
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1193_CAPTURE mode=1 attempt=1 ms=59.418 scan_rows=2 persistent_requested=65904 metadata_requested=1347552 native_requested=11648
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_CAPTURE mode=1 attempt=1 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, presence_changes: 4, row_changes: 4, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_EDIT mode=1 tx=2450032 ms=1119.862 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 6, count_only: 2 } persistent_requested=30936 metadata_requested=30909888 native_requested=17607008
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1193_CAPTURE mode=1 attempt=2 ms=79.342 scan_rows=2 persistent_requested=16040 metadata_requested=1347152 native_requested=2888
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_CAPTURE mode=1 attempt=2 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 4, presence_changes: 4, row_changes: 3, count_only: 1 }
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_N4096 mode=1 n=4096 roots=6 attempts=3 build_ms=460.106 migration_ms=6492.969 initial_work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } migration_persistent_requested=86083336 migration_metadata_requested=164523496 migration_native_requested=44026176 PASS
- `c-cont1193_rolling_hidden_target_frontier`: test tests::cont1193_rolling_hidden_target_frontier ... CONT1193_HIDDEN_FRONTIER before=2 after=3 scan_rows=0 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 2, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } reuse=(6, 6, true) PASS
- `c-cont1193_rolling_order_only_target`: test tests::cont1193_rolling_order_only_target ... CONT1193_ORDER_ONLY stable_rows=3 moved=3 scan_rows=8 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 7, diff_callbacks: 10, presence_changes: 0, row_changes: 0, count_only: 0 } set_reuse=(1, 2, 6) PASS
- `cx-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_reserved PASS
- `cx-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_staged PASS
- `cx-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=before_prepare PASS
- `cx-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_prepare PASS
- `cx-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_commit PASS

## Controlled sequential ABBA — ordinary HEAD N4096

After the rolling, crash and regression filters finished, baseline CONT1192 C and final CONT1193 C binaries were run sequentially A1/B1/B2/A2 on each unchanged N4096 fixture. No concurrent test or compile was scheduled. This compares ordinary HEAD, not rolling target capture.

- `cont1185_order_predicate_runtime_n4096` A median: {'build_ms': 539.575, 'commit_ms': 11.218499999999999, 'native_requested': 11529096.0, 'WALL': 4.1000000000000005, 'CPU': 3.94, 'RSS': 96838.0}
- `cont1185_order_predicate_runtime_n4096` B median: {'build_ms': 518.6524999999999, 'commit_ms': 10.201, 'native_requested': 11529096.0, 'WALL': 4.035, 'CPU': 3.92, 'RSS': 100552.0}
- `cont1179_shared_rank_runtime_n4096` A median: {'build_ms': 748.105, 'commit_ms': 400.796, 'native_requested': 25218688.0, 'WALL': 6.81, 'CPU': 6.655, 'RSS': 113238.0}
- `cont1179_shared_rank_runtime_n4096` B median: {'build_ms': 763.0174999999999, 'commit_ms': 424.5585, 'native_requested': 25218688.0, 'WALL': 6.745, 'CPU': 6.595000000000001, 'RSS': 116694.0}

Redundant serial encrypted ordering crash rerun stopped after independently completed exact same C encrypted profile (cx exit 0); not a new successful filter.

## Limits and next cutover

Reduction/Anti/Rank/Witness/TopK still rebuild on any participating change. `capture_structural1134` checks pointer identity for these roles, then re-enters full `structural_control_role1134`. In particular `reduce_weights1178` rebuilds all local tables and factor rows, computes singleton bindings and contracts all groups, and `ReductionWeight1171.first` carries positional witness vectors. Next tackle ReductionCut1171 exact affected support with persistent class/weight deltas and stable order labels/qualified physical handles for witness minima, including changes in first representative even if multiplicity and semantic class stay equal. Do not retain obsolete positional owner or simply memoize full factors. Start with a genuinely exact support-partitioned cut (e.g. group keys whose fibers are separated by a certified join boundary). A candidate count/sum construction uses telescoping old/new factor products with signed exact deltas; the first-witness minimum is not additive and requires exact ordered support (including same-class count-preserving moves). Charge any affected-group enumeration against actual output changes, not merely a local factor cap; keep exact count/sum (nonfinite handling, exact natural), quotient and TopK semantics, test disappearance/appearance, same-class representative reorder, multiple touched roles, dense/cyclic crossing and independent cold/recovery. Must measure actual visited nodes, cumulative requested/live/peak domains and Global scratch in ordinary commits AND rolling target retry. Graph changed support contraction, FirstWitness scan, raw_last_varying scan, nonstructural keyless quotient, uniform producer, dictionary/historical pruning, stable label growth/rebalance remain. No complete workspace suite or SQLite comparison. Do not promote #14 from scoped N4096 success; arbitrary typed crossing/rank and aggregate scratch/touched-key/output-sensitive production work remain. Then #15 mixed/object/inverse/cascade groups and cumulative credit/FIFO parking; #16 integrated crash recertification; #17 bounded writer pause/progress. All original acceptance retained. No unrelated H expansion.
