# CONT1192 — physical provenance and persistent projected control deltas

Canonical input CONT1191 C; canonical output CONT1192 C. First observed UTC 2026-12-01T00:14:11+00:00, evidence cutoff UTC 2026-12-01T00:34:11.263009+00:00, elapsed 0:20:00.263009 (excludes final packaging). Rust 1.100.0 (0ef1bc386 2026-11-09), offline locked, check jobs 2 and test jobs 1; test debug 0, codegen-units 256, incremental off; cgroup 4 GiB. Input manifest exit 0. PASS653 6/7; ZDM 13/17; I strict 2/10; H scoped 5/10. No broad gate promotion.

## Active cutover

`PayloadOccurrence1130.handle` is now optional physical B1 provenance. Synthetic SemanticKey/Mux, reduction/rank/control and neutral occurrences have no physical handle. Genuine physical slices preserve their source handles; physical active Scan branches require a handle and inactive neutral branches forbid one. Stable order labels remain local. Shared structural physical-leaf contract is used in the qualified B1 consumer and independent validation. Durable history stores only physical Scan roles; generated roles are independently reconstructed. Fixed-width history record uses reserved u64::MAX slot and generation zero for absent handle; absent active, noncanonical generation and nonzero neutral class rejected. Old fabricated neutral handles are not accepted as a compatibility path. No old reader; outer magic unchanged. The optional in-memory handle can increase row footprint.

SemanticKey/Mux now use an exact sparse persistent `projection_excess1192` map (extra distinct active source class witnesses beyond the first; row+posting is existing presence owner), canonical sorted control rows, coalesced exact presence events from persistent class-map diff, and sparse count/row changes. Same-source arms are processed consistently; the last witness removes the projected class. Count-only edits retain primary row roots; net zero reuses role; new class insertion uses canonical raw order (Mux left/right then neutral). Equality includes excess metadata; full initial and cold construction independently derive it from source roles. TreeRole source-issued patch consumes the changed control owner; exact weighted support from CONT1191 retained. No duplicate persistent row owner, fallback, old reader, guard weakening, SQL route or factor limit raise. No unrelated Legacy/vendor edits.

Changed source paths (before packaging metadata):
- `crates/kernel-plan/src/runtime_impl/causal_aligned_bilateral1145.rs`
- `crates/kernel-plan/src/runtime_impl/causal_bilateral_difference1138.rs`
- `crates/kernel-plan/src/runtime_impl/causal_key_product1127.rs`
- `crates/kernel-plan/src/runtime_impl/causal_payload_product1130.rs`
- `crates/kernel-plan/src/runtime_impl/causal_rank_difference1136.rs`
- `crates/kernel-plan/src/runtime_impl/causal_reduction1171.rs`
- `crates/kernel-plan/src/runtime_impl/causal_structural_product1134.rs`
- `crates/kernel-plan/src/runtime_impl/causal_tree_rank1131.rs`
- `crates/kernel-plan/src/test_parts/cont1171_native_reduction.rs`

## Independent oracles and rolling N4096

Direct oracle: 384 checks against independent full construction, 508/515 shared primary pages; 192 unchanged roles, 31 count-only transitions. Measured three role patches: 29160 persistent requested bytes, 640 metadata, 336 native; eight exact class changes/eight control row changes, no full producer build. Counters are test-only, count callbacks and changes, not all visited nodes or whole-operation complexity. Codec oracle verifies physical and neutral roundtrip, copy and four forged records rejected. Previous full role and durable admission checks retained.

New actual durable rolling query joins projected Union with projected Scan on folded text; fixture checks plan contains both Mux and SemanticKey, 4096 rows in main relation, concurrent source edits, independent physical B1/signed coordinate delta, pinned old view, cold checkpoint/compaction/reopen. Candidate B failed all three rolling tests with UnknownTargetRelation because fixture omitted identity rewrite for two untouched relations. Candidate C changes only that fixture to include all three rewrites; production code is identical to B. C rolling passes all three profiles, three capture attempts each, two edits during migration and six structural roles. First two edits: four patch calls, eight diff/presence callbacks, eight row changes, zero full builds. Third: six row changes, two count-only; no full builds. **Every target capture still performs two full producer builds and visits 8198 classes.** Thus scoped ordinary patch does not close rolling incremental work. Each migration cumulative requested persistent 157715480 bytes, metadata 165046120, native 57006368 (includes concurrent edits and capture, not peak or total RSS; no Global scratch census). Migration time ~7.1s, concurrent edits ~1s each, not writer pause and not controlled ABBA.

## Exact completed exits

- `install1192` exit 0 — completed
- `manifest1192` exit 0 — completed
- `check1192a` exit 101 — error: could not compile `kernel-plan` (lib test) due to 1 previous error; 41 warnings emitted
- `check1192b` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 28.36s
- `check1192c` exit 0 — Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.99s
- `build1192a` exit 0 — Finished `test` profile [unoptimized] target(s) in 2m 22s
- `build1192b` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 31s
- `build1192c` exit 0 — Finished `test` profile [unoptimized] target(s) in 1m 36s

Initial check A failed from an unconverted handle consumer in causal_key_product1127; fixed before successful B/C.

### Candidate A: 7 nonempty successes, 0 nonzero exits, 0 empty, 8 passed, 0 ignored

- `a-cont1129_history_copy` exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1632 filtered out; finished in 0.55s | WALL=0.55 CPU=0.53 RSS=58064
- `a-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1633 filtered out; finished in 8.74s | WALL=8.74 CPU=8.50 RSS=85336
- `a-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1633 filtered out; finished in 24.22s | WALL=24.22 CPU=24.00 RSS=86892
- `a-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1633 filtered out; finished in 2.81s | WALL=2.81 CPU=2.65 RSS=79984
- `a-cont1187_zero_column_composed_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1633 filtered out; finished in 2.48s | WALL=2.48 CPU=2.36 RSS=77792
- `a-cont1192_control_provenance_codec` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1633 filtered out; finished in 0.00s | WALL=0.01 CPU=0.00 RSS=34144
- `a-cont1192_projected_control_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1633 filtered out; finished in 12.51s | WALL=12.51 CPU=12.42 RSS=57708

### Candidate B: 24 nonempty successes, 3 nonzero exits, 0 empty, 25 passed, 0 ignored

- `b-cont1129_history_copy` exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.56s | WALL=0.55 CPU=0.51 RSS=58260
- `b-cont1131_tree_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 3.72s | WALL=3.72 CPU=3.70 RSS=46672
- `b-cont1132_graph_signed_fifo_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 2.39s | WALL=2.40 CPU=2.39 RSS=45780
- `b-cont1145_aligned_bilateral_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 16.10s | WALL=16.10 CPU=15.85 RSS=79052
- `b-cont1147_overlap_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 4.42s | WALL=4.42 CPU=4.33 RSS=77728
- `b-cont1148_fusion_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 7.11s | WALL=7.11 CPU=6.99 RSS=78188
- `b-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 8.08s | WALL=8.08 CPU=7.86 RSS=85292
- `b-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 22.44s | WALL=22.44 CPU=22.16 RSS=87592
- `b-cont1177_physical_set_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 2.58s | WALL=2.58 CPU=2.45 RSS=79444
- `b-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 4.45s | WALL=4.45 CPU=4.22 RSS=79884
- `b-cont1179_shared_rank_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 66.88s | WALL=66.88 CPU=66.33 RSS=89188
- `b-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 7.01s | WALL=7.01 CPU=6.86 RSS=117108
- `b-cont1185_order_predicate_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 89.48s | WALL=89.48 CPU=88.86 RSS=83576
- `b-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 4.10s | WALL=4.10 CPU=3.97 RSS=96928
- `b-cont1187_zero_column_composed_migration` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 2.35s | WALL=2.35 CPU=2.24 RSS=77172
- `b-cont1188_zero_column_crash_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 3.39s | WALL=3.40 CPU=3.06 RSS=74492
- `b-cont1188_zero_column_crash_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 3.25s | WALL=3.25 CPU=3.04 RSS=74408
- `b-cont1188_zero_column_crash_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 3.26s | WALL=3.27 CPU=3.05 RSS=74092
- `b-cont1191_active_class_support_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.42s | WALL=0.42 CPU=0.41 RSS=34892
- `b-cont1191_branch_transition_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=29160
- `b-cont1191_persistent_support_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.09s | WALL=0.09 CPU=0.08 RSS=41864
- `b-cont1191_support_mass_reuse_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.01s | WALL=0.00 CPU=0.00 RSS=34616
- `b-cont1192_control_provenance_codec` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.00s | WALL=0.00 CPU=0.00 RSS=34300
- `b-cont1192_projected_control_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 14.12s | WALL=14.12 CPU=13.85 RSS=57772
- `b-cont1192_projected_control_rolling_n4096_directory` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 4.01s | WALL=4.02 CPU=3.92 RSS=125612
- `b-cont1192_projected_control_rolling_n4096_encrypted` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 4.35s | WALL=4.35 CPU=4.20 RSS=131204
- `b-cont1192_projected_control_rolling_n4096_single_file` exit 101 — test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 5.00s | WALL=5.01 CPU=4.78 RSS=125588

### Candidate C: 19 nonempty successes, 0 nonzero exits, 0 empty, 20 passed, 0 ignored

- `c-cont1129_history_copy` exit 0 — test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.55s | WALL=0.55 CPU=0.49 RSS=57804
- `c-cont1170_hidden_witness_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 8.70s | WALL=8.71 CPU=8.47 RSS=85540
- `c-cont1171_reduction_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 24.59s | WALL=24.59 CPU=24.29 RSS=83616
- `c-cont1178_top_k_migration_matrix` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 4.79s | WALL=4.79 CPU=4.55 RSS=80192
- `c-cont1179_shared_rank_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 8.27s | WALL=8.27 CPU=8.00 RSS=117156
- `c-cont1185_order_predicate_runtime_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 4.08s | WALL=4.08 CPU=3.95 RSS=101404
- `c-cont1187_order_crash_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 144.41s | WALL=144.41 CPU=143.92 RSS=82400
- `c-cont1187_order_crash_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 142.52s | WALL=142.52 CPU=141.94 RSS=82352
- `c-cont1187_order_crash_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 142.67s | WALL=142.67 CPU=141.99 RSS=82160
- `c-cont1188_zero_column_crash_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 3.59s | WALL=3.59 CPU=3.16 RSS=75984
- `c-cont1188_zero_column_crash_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 3.69s | WALL=3.69 CPU=3.39 RSS=75988
- `c-cont1188_zero_column_crash_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 3.14s | WALL=3.14 CPU=2.96 RSS=75756
- `c-cont1191_persistent_support_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.06s | WALL=0.06 CPU=0.06 RSS=42444
- `c-cont1191_support_mass_reuse_oracle` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.01s | WALL=0.01 CPU=0.00 RSS=40792
- `c-cont1192_control_provenance_codec` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 0.00s | WALL=0.01 CPU=0.00 RSS=34360
- `c-cont1192_projected_control_delta_n4096` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 12.53s | WALL=12.53 CPU=12.03 RSS=57840
- `c-cont1192_projected_control_rolling_n4096_directory` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 27.31s | WALL=27.31 CPU=26.53 RSS=129876
- `c-cont1192_projected_control_rolling_n4096_encrypted` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 25.22s | WALL=25.23 CPU=24.46 RSS=132740
- `c-cont1192_projected_control_rolling_n4096_single_file` exit 0 — test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1636 filtered out; finished in 21.86s | WALL=21.88 CPU=21.16 RSS=132896

Final C ordering SIGKILL completed profiles 3/3 (15/15 killpoints on completed profiles); zero-column 3/3 (15/15). B zero-column all three profiles exit 0, 15/15. B order and shared-rank matrices passed all profiles. Pending at cutoff (not counted): none.

## Final C measured markers (N4096 and crash)

- `c-cont1179_shared_rank_runtime_n4096`: CONT1179_SHARED_RANK_N4096 input_mass=68719476736 projected_classes=4096 intersection=16 selected=68585259008->68585324544 build_ms=723.080 commit_ms=576.375 native_requested=25218688 before=(35781, 68585259008, 1442968, 68585259008) after=(71561, 68585324544, 1443152, 68585324544) PASS
- `c-cont1185_order_predicate_runtime_n4096`: test tests::cont1185_order_predicate_runtime_n4096 ... CONT1185_ORDER_N4096 filter=true input_mass=68719476736 selected=34359738368->34376515584 build_ms=542.098 commit_ms=10.391 native_requested=11529096 before=(10240, 34359738368, 491748, 34359738368) after=(20481, 34376515584, 491877, 34376515584) PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_reserved PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=extent_staged PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=before_prepare PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_prepare PASS
- `c-cont1187_order_crash_directory`: CONT1178_TOP_K_CRASH mode=0 extended_order=true point=after_commit PASS
- `c-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_reserved PASS
- `c-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=extent_staged PASS
- `c-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=before_prepare PASS
- `c-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_prepare PASS
- `c-cont1187_order_crash_encrypted`: CONT1178_TOP_K_CRASH mode=2 extended_order=true point=after_commit PASS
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
- `c-cont1192_control_provenance_codec`: test runtime_impl::cont1192_control_provenance_codec ... CONT1192_CONTROL_PROVENANCE physical_and_neutral=1 forged_rejected=4 copy=1 PASS
- `c-cont1192_projected_control_delta_n4096`: test runtime_impl::cont1192_projected_control_delta_n4096 ... CONT1192_PROJECTED_CONTROL n=4096 checks=384 shared=508/515 persistent_requested=29160 metadata_requested=640 native_requested=336 unchanged=192 count_only=31 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 3, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } PASS
- `c-cont1192_projected_control_rolling_n4096_directory`: test tests::cont1192_projected_control_rolling_n4096_directory ... CONT1192_ROLLING_EDIT mode=0 tx=2449020 ms=1049.545 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=112328 metadata_requested=30908848 native_requested=17361488
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=0 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_EDIT mode=0 tx=2449031 ms=1128.585 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=110648 metadata_requested=30910032 native_requested=17353648
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=1 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_EDIT mode=0 tx=2449032 ms=1022.640 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 6, count_only: 2 } persistent_requested=30936 metadata_requested=30909888 native_requested=17607008
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_CAPTURE mode=0 attempt=2 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_directory`: CONT1192_ROLLING_N4096 mode=0 n=4096 roots=6 attempts=3 build_ms=534.118 migration_ms=7080.092 initial_work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } migration_persistent_requested=157715480 migration_metadata_requested=165046120 migration_native_requested=57006368 PASS
- `c-cont1192_projected_control_rolling_n4096_encrypted`: test tests::cont1192_projected_control_rolling_n4096_encrypted ... CONT1192_ROLLING_EDIT mode=2 tx=2451020 ms=1032.057 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=112296 metadata_requested=30908848 native_requested=17361488
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_CAPTURE mode=2 attempt=0 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_EDIT mode=2 tx=2451031 ms=1181.320 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=110648 metadata_requested=30910032 native_requested=17353648
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_CAPTURE mode=2 attempt=1 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_EDIT mode=2 tx=2451032 ms=1026.392 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 6, count_only: 2 } persistent_requested=30936 metadata_requested=30909888 native_requested=17607008
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_CAPTURE mode=2 attempt=2 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_encrypted`: CONT1192_ROLLING_N4096 mode=2 n=4096 roots=6 attempts=3 build_ms=522.508 migration_ms=7064.712 initial_work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } migration_persistent_requested=157715480 migration_metadata_requested=165046120 migration_native_requested=57006368 PASS
- `c-cont1192_projected_control_rolling_n4096_single_file`: test tests::cont1192_projected_control_rolling_n4096_single_file ... CONT1192_ROLLING_EDIT mode=1 tx=2450020 ms=1084.547 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=112296 metadata_requested=30908848 native_requested=17361488
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_CAPTURE mode=1 attempt=0 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_EDIT mode=1 tx=2450031 ms=1128.768 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 8, count_only: 0 } persistent_requested=110648 metadata_requested=30910032 native_requested=17353648
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_CAPTURE mode=1 attempt=1 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_EDIT mode=1 tx=2450032 ms=1102.838 work=ProjectedControlWork1192 { full_builds: 0, full_classes: 0, patches: 4, diff_callbacks: 8, presence_changes: 8, row_changes: 6, count_only: 2 } persistent_requested=30936 metadata_requested=30909888 native_requested=17607008
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_CAPTURE mode=1 attempt=2 work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 }
- `c-cont1192_projected_control_rolling_n4096_single_file`: CONT1192_ROLLING_N4096 mode=1 n=4096 roots=6 attempts=3 build_ms=521.261 migration_ms=7132.281 initial_work=ProjectedControlWork1192 { full_builds: 2, full_classes: 8198, patches: 0, diff_callbacks: 0, presence_changes: 0, row_changes: 0, count_only: 0 } migration_persistent_requested=157715480 migration_metadata_requested=165046120 migration_native_requested=57006368 PASS

## Performance caveats — N4096

B order-predicate build 573.225 ms, commit 9.928 ms, native requested 11529096 bytes, total wall 4.10s, RSS 96928 KiB. B shared-rank build 805.318 ms, commit 415.187 ms, native requested 25218688 bytes, wall 7.01s, RSS 117108 KiB. CONT1191 ABBA B medians native requested 10710152 and 22957544 respectively; new single-run native totals increase approximately 7.6% and 9.9%. No controlled ABBA here; do not infer performance improvement or regression in timing from uncontrolled comparisons. Investigate increased allocation (optional handle representation and downstream rebuilds are suspects, not isolated causes). No SQLite comparison, full workspace test, aggregate Global scratch ceiling, stable-label growth/rebalance proof, or universal touched-work bound. No claim of full ZDM #14.

## Next active cutover

First trace `migrate_schema_native1086` → `prepare_source_native_migration_lineage_at1086` (tested via `test_migrate_schema_progress_mode1115`) target capture and replace full retry reconstruction of unchanged/changed projected control roles with source-issued exact prior-target transition. First capture and independently authenticated cold import stay full; subsequent verified rolling transitions must use exact migration target identity, change proof and predecessor, not digest-only reuse. Measure capture 1/2 separately and eliminate measured 8198-class full traversal when logically unnecessary. Ensure changed target source rewrite and changed class multiplicity, reorders, noninjective projection, multiple sources, signed B1 and cold/oracle preservation. Also finish ReductionCut1171/Anti/Rank/Witness/TopK affected support, changed graph mass/contraction, raw_last_varying scan, nonstructural keyless quotient, dictionary/historical pruning, stable label growth/rebalance and aggregate scratch/touched-key proof. Do not spend cycle on unrelated H work. #15 mixed/object/inverse/cascade groups and cumulative credit/FIFO parking; #16 integrated crash recertification; #17 bounded writer pause/progress. All original acceptance retained.
