# CONT1275 1434: source-shaped cold Eq/Order, eager TopK и архив со streaming

UTC 2026-12-03T08:09:33Z → 2026-12-03T08:29:33Z. Elapsed 20:00. **Scoped verified. ZDM 15/17, PASS653 6/7. #14, #17 OPEN, #16 final pending.** Не все пробные изменения вошли в выбранный исходник.

## Production cut

- #14: actual cold relation recipe/index/placement layout admitted before reserve; old known-recipe and duplicate semantics independently checked against original BTreeMap. Fixed scalar comparisons counted with a checked finite heapsort envelope and independent exact cap / one-byte-short.
- #14: native cold eager Eq key for Join/Anti/Group/Union/Difference/Distinct runs original semantic construction and actual typed sorting/folds. Structural domain is validated without materializing a completely expanded throwaway tree; admitted validation stacks, original guarded rule checks. Similar cold Order key including case-fold-then-binary on TopK paths. Cardinality and byte metrics remain separate.
- #14: eager small TopK now uses one bounded shared heap/ordinal ties, moves the existing selected row Vec storage without shallow cloning whole results; old stable Ascending/Descending order and complete boundary ties independently verified. Ordered Output retains previous exact occupancy bounds.
- #17: actual detached archive pin while a new unpublished streaming snapshot is mirrored, retaining original active WAL end and generation across concurrent source commit/finalize. Both direct non-streaming and replay publication guards retain prior strict no-stream check; 3 profile original byte authority and cold reopen.
- #14: cold OrderConst/Range uses same measured Order key. Independent recursive physical type verification reserves one source-shaped binder roster and bounds actual dispatch/lookup rather than cloning unrelated BTreeMap on each Mu. Exact byte/count and invalid/one-short tested.

## Verification

PROCESS_GROUP_RSS_SAMPLED_PEAK плюс RLIMIT_DATA 4 GiB; shell/cloud без cgroup, это не строгая 4 GiB сертификация. Флаги cargo offline --locked check -j2 / test -j1 (CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256). Scope kernel-plan оставляет неизменные bodies воркеров/физических тестов, полная типизация проверяет оригинальную регистрацию.

```text
CHECK:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 28s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3164209152 ELAPSED=88.343s EXIT=0
PHYSICAL HARNESS:
    Finished `test` profile [unoptimized] target(s) in 3m 22s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1322/debug/build/kernel-plan/19f013edcb8034ce/out/kernel_plan-19f013edcb8034ce)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3281264640 ELAPSED=202.309s EXIT=0
UNIT/DOC:
    Finished `test` profile [unoptimized] target(s) in 1m 54s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.14s
test result: ok. 83 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.57s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 450 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 129.37s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.89s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1337729024 ELAPSED=265.202s EXIT=0
```

43 физических точных тестов, batch exit 0 (включая 72 прежних crash, 18 rolling, 18 hostile mixed, физический N4096 и 3/3 exact heavy revoke). Наблюдавшийся максимум держателя в 18 hostile Q/I/H: 19644879 ns, не доказательство задержки или отсутствия starvation. #16 не финальная: реальный rerun по закрытому коду ещё обязателен.

```text
START cont1224_epoch_group_storage_acceptance 2026-12-03T08:09:26Z names=1
tests::cont1224_epoch_group_storage_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 1.38s PROCESS_GROUP_RSS_SAMPLED_PEAK=62431232 ELAPSED=1.398s EXIT=0
START cont1224_epoch_group_lease_acceptance 2026-12-03T08:09:27Z names=1
tests::cont1224_epoch_group_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 2.93s PROCESS_GROUP_RSS_SAMPLED_PEAK=63340544 ELAPSED=2.963s EXIT=0
START cont1224_epoch_group_field_lease_acceptance 2026-12-03T08:09:30Z names=1
tests::cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 3.10s PROCESS_GROUP_RSS_SAMPLED_PEAK=63823872 ELAPSED=3.178s EXIT=0
START cont1224_epoch_group_suffix_acceptance 2026-12-03T08:09:33Z names=1
tests::cont1224_epoch_group_suffix_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 1.09s PROCESS_GROUP_RSS_SAMPLED_PEAK=62644224 ELAPSED=1.150s EXIT=0
START cont1273_mixed_query_history_rolling_writers_matrix 2026-12-03T08:09:34Z names=1
tests::cont1273_mixed_query_history_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 20.88s PROCESS_GROUP_RSS_SAMPLED_PEAK=78467072 ELAPSED=21.068s EXIT=0
START cont1237_group_off_turn_retry_matrix 2026-12-03T08:09:56Z names=1
tests::cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.28s PROCESS_GROUP_RSS_SAMPLED_PEAK=61063168 ELAPSED=0.308s EXIT=0
START cont1213_exact_group_retry_matrix 2026-12-03T08:09:56Z names=1
tests::cont1213_exact_group_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.27s PROCESS_GROUP_RSS_SAMPLED_PEAK=62132224 ELAPSED=0.307s EXIT=0
START cont1253_graph_successor_exact_admission 2026-12-03T08:09:56Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.078s EXIT=0
START cont1263_initial_migration_class_formed_off_turn 2026-12-03T08:09:57Z names=1
tests::cont1263_initial_migration_class_formed_off_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 10.80s PROCESS_GROUP_RSS_SAMPLED_PEAK=70492160 ELAPSED=10.865s EXIT=0
START cont1267_pinned_retry_suffix_does_not_hold_writer_turn 2026-12-03T08:10:07Z names=1
tests::cont1267_pinned_retry_suffix_does_not_hold_writer_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 8.09s PROCESS_GROUP_RSS_SAMPLED_PEAK=74661888 ELAPSED=8.120s EXIT=0
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T08:10:16Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.45s PROCESS_GROUP_RSS_SAMPLED_PEAK=47853568 ELAPSED=0.457s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T08:10:16Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 154.53s PROCESS_GROUP_RSS_SAMPLED_PEAK=142721024 ELAPSED=154.573s EXIT=0
START cont1104_filter_query_positive_credit_all_profiles 2026-12-03T08:12:51Z names=1
tests::cont1104_filter_query_positive_credit_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 18.39s PROCESS_GROUP_RSS_SAMPLED_PEAK=79605760 ELAPSED=18.430s EXIT=0
START cont1116_variable_pointwise_lease 2026-12-03T08:13:09Z names=1
tests::cont1116_variable_pointwise_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 2.58s PROCESS_GROUP_RSS_SAMPLED_PEAK=64311296 ELAPSED=2.595s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T08:13:12Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 7.95s PROCESS_GROUP_RSS_SAMPLED_PEAK=80396288 ELAPSED=8.054s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T08:13:20Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 7.03s PROCESS_GROUP_RSS_SAMPLED_PEAK=73641984 ELAPSED=7.115s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T08:13:27Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 9.25s PROCESS_GROUP_RSS_SAMPLED_PEAK=127254528 ELAPSED=9.265s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T08:13:36Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 12.68s PROCESS_GROUP_RSS_SAMPLED_PEAK=129773568 ELAPSED=12.688s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T08:13:49Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 10.47s PROCESS_GROUP_RSS_SAMPLED_PEAK=76201984 ELAPSED=10.477s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T08:14:00Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 2.59s PROCESS_GROUP_RSS_SAMPLED_PEAK=67383296 ELAPSED=2.655s EXIT=0
START cont1231_compound_rank_one_survivor_query 2026-12-03T08:14:02Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 46.45s PROCESS_GROUP_RSS_SAMPLED_PEAK=92655616 ELAPSED=46.480s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T08:14:49Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 48.28s PROCESS_GROUP_RSS_SAMPLED_PEAK=92635136 ELAPSED=48.302s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T08:15:37Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 52.86s PROCESS_GROUP_RSS_SAMPLED_PEAK=96202752 ELAPSED=52.958s EXIT=0
START cont1306_holder_diagnostic_never_allocates_during_a_turn 2026-12-03T08:16:30Z names=1
runtime_impl::cont1306_holder_diagnostic_never_allocates_during_a_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
BATCH_EXIT=0

START cont1251_building_exact_physical_revoke 2026-12-03T08:09:26Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 528.51s PROCESS_GROUP_RSS_SAMPLED_PEAK=367751168 ELAPSED=528.544s EXIT=0
BATCH_EXIT=0

ADDITIONAL NATIVE REGRESSIONS:
START cont1048_migrate_after_relation_cut 2026-12-03T08:09:26Z names=1
tests::cont1048_migrate_after_relation_cut exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 6.65s PROCESS_GROUP_RSS_SAMPLED_PEAK=62377984 ELAPSED=6.724s EXIT=0
START cont1049_backup_retained_relation_archive_all_profiles 2026-12-03T08:09:32Z names=1
tests::cont1049_backup_retained_relation_archive_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 7.82s PROCESS_GROUP_RSS_SAMPLED_PEAK=61419520 ELAPSED=7.840s EXIT=0
START cont1096_rowlocal_32768_delta_cold_oracle 2026-12-03T08:09:40Z names=1
tests::cont1096_rowlocal_32768_delta_cold_oracle exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 8.31s PROCESS_GROUP_RSS_SAMPLED_PEAK=112840704 ELAPSED=8.338s EXIT=0
START cont393_source_native_schema_migration_pass_through 2026-12-03T08:09:49Z names=1
tests::cont393_source_native_schema_migration_pass_through_gamma_reopens exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.04s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1323_open_fifo_holder_interleaves_at_most_once_per_head_ticket 2026-12-03T08:09:49Z names=1
runtime_impl::cont1323_open_fifo_holder_interleaves_at_most_once_per_head_ticket exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.077s EXIT=0
START cont1326_relative_archive_pins_old_authority_while_next_writer_commits 2026-12-03T08:09:49Z names=1
tests::cont1326_relative_archive_pins_old_authority_while_next_writer_commits exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 3.39s PROCESS_GROUP_RSS_SAMPLED_PEAK=63086592 ELAPSED=3.459s EXIT=0
START cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide 2026-12-03T08:09:52Z names=1
runtime_impl::cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1377_native_physical_cold_staging_same_wire_and_one_short 2026-12-03T08:09:52Z names=1
rnd_cont62_chunk_authority::cont1377_native_physical_cold_staging_same_wire_and_one_short exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.05s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1389_typed_column_observed_transition_accounts_actual_native_layout 2026-12-03T08:09:53Z names=1
rnd_cont62_chunk_authority::cont1389_typed_column_observed_transition_accounts_actual_native_layout exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.077s EXIT=0
START cont1406_cold_passthrough_matches_exact_original_wire_with_one_native_decode 2026-12-03T08:09:53Z names=1
rnd_cont62_chunk_authority::cont1406_cold_passthrough_matches_exact_original_wire_with_one_native_decode exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 4.53s PROCESS_GROUP_RSS_SAMPLED_PEAK=91680768 ELAPSED=4.608s EXIT=0
START cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes 2026-12-03T08:09:57Z names=1
rnd_cont62_chunk_authority::cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.04s PROCESS_GROUP_RSS_SAMPLED_PEAK=1466368 ELAPSED=0.078s EXIT=0
START ingress_i0013_incidence_permutation_rolling_lease 2026-12-03T08:09:57Z names=1
tests::ingress_i0013_incidence_permutation_rolling_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 10.14s PROCESS_GROUP_RSS_SAMPLED_PEAK=66867200 ELAPSED=10.215s EXIT=0
START ingress_i0013_nonincidence_rolling_lease 2026-12-03T08:10:08Z names=1
tests::ingress_i0013_nonincidence_rolling_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 9.82s PROCESS_GROUP_RSS_SAMPLED_PEAK=66662400 ELAPSED=9.842s EXIT=0
START cont1416_actual_publication_owner_is_private_before_fifo 2026-12-03T08:10:18Z names=1
tests::cont1416_actual_publication_owner_is_private_before_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 11.68s PROCESS_GROUP_RSS_SAMPLED_PEAK=72609792 ELAPSED=11.700s EXIT=0
START cont1418_detached_archive_proof_declines_advanced_writer_and_same_head_rotation 2026-12-03T08:10:29Z names=1
tests::cont1418_detached_archive_proof_declines_advanced_writer_and_same_head_rotation exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.69s PROCESS_GROUP_RSS_SAMPLED_PEAK=60928000 ELAPSED=0.763s EXIT=0
START cont877_original_archived_bag_history_uses_canonical_rowlocal_wal 2026-12-03T08:10:30Z names=1
tests::cont877_original_archived_bag_history_uses_canonical_rowlocal_wal exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.47s PROCESS_GROUP_RSS_SAMPLED_PEAK=63389696 ELAPSED=0.531s EXIT=0
START cont723_joint_query_rowlocal_checkpoint_compaction_cold_provenance 2026-12-03T08:10:31Z names=1
tests::cont723_joint_query_rowlocal_checkpoint_compaction_cold_provenance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 4.15s PROCESS_GROUP_RSS_SAMPLED_PEAK=63897600 ELAPSED=4.215s EXIT=0
START cont1422_native_cold_recipe_owner_matches_original_map_exact_and_one_short 2026-12-03T08:10:35Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1422_native_cold_recipe_owner_matches_original_map_exact_and_one_short exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.078s EXIT=0
BATCH_EXIT=0
```

```text
CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62431232 ELAPSED=1.398s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63340544 ELAPSED=2.963s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63823872 ELAPSED=3.178s EXIT=0
CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62644224 ELAPSED=1.150s EXIT=0
CONT1273_QIH_COHORT mode=1 staged=true writers=16 groups=32 stale=236 cohort_ms=778.020 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=1 groups=2 stale=0 cohort_ms=18.711 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=4 groups=8 stale=12 cohort_ms=61.482 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=16 groups=32 stale=236 cohort_ms=658.095 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=1 groups=2 stale=0 cohort_ms=15.862 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=4 groups=8 stale=12 cohort_ms=84.689 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=16 groups=32 stale=231 cohort_ms=683.637 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=78467072 ELAPSED=21.068s EXIT=0
test tests::cont1237_group_off_turn_retry_matrix ... CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61063168 ELAPSED=0.308s EXIT=0
CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62132224 ELAPSED=0.307s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=568 retained_output=1872 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=5112 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=140328 stale_peak=140520 fresh_peak=140328 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=140328 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.078s EXIT=0
CONT1263_OFFTURN_CLASS mode=0 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=1 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=2 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=70492160 ELAPSED=10.865s EXIT=0
CONT1267_OFFTURN_SUFFIX mode=0 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=1 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=2 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=74661888 ELAPSED=8.120s EXIT=0
CONT1262_COLD_FIFO_ORACLE kind=RowStore rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=ValueColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=TypedColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=47853568 ELAPSED=0.457s EXIT=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=66534.601 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=34131.592 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=44995.080 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=142721024 ELAPSED=154.573s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=79605760 ELAPSED=18.430s EXIT=0
CONT1116_POINTWISE mode=0 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=1 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=2 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=64311296 ELAPSED=2.595s EXIT=0
CONT1332_RUNTIME_POOLS mode=1 bootstrap=179264 residual=512 last_drop=0 PASS
CONT1311_BUILDING_B1_RESIDENT mode=1 bytes=512 pin_exact=true last_drop=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=272160 committed=136080 discarded_loser=true PASS
CONT1332_RUNTIME_POOLS mode=2 bootstrap=179264 residual=512 last_drop=0 PASS
CONT1311_BUILDING_B1_RESIDENT mode=2 bytes=512 pin_exact=true last_drop=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=80396288 ELAPSED=8.054s EXIT=0
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=409328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1311_PRESSURE_B1_RESIDENT mode=1 bytes=1536 pin_exact=true last_drop=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=409328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1311_PRESSURE_B1_RESIDENT mode=2 bytes=1536 pin_exact=true last_drop=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=73641984 ELAPSED=7.115s EXIT=0
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1236_integrated_migration_crash_matrix: 48 PASS markers
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=120 elapsed_ms=293.708 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=7.296 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=25.013 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=113 elapsed_ms=209.757 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=7.108 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=5 elapsed_ms=105.310 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=108 elapsed_ms=410.076 credit=(224, 3936, 8370640, 1041312) PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=76201984 ELAPSED=10.477s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=67383296 ELAPSED=2.655s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=92655616 ELAPSED=46.480s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=92635136 ELAPSED=48.302s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=96202752 ELAPSED=52.958s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=367751168 ELAPSED=528.544s EXIT=0
CONT1048_MIGRATION profile=1 inserted=0 PASS
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1048_MIGRATION profile=1 inserted=2 PASS
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1048_MIGRATION profile=2 inserted=0 PASS
CONT1048_REPEAT profile=2 inserted=2 PASS
CONT1048_MIGRATION profile=2 inserted=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62377984 ELAPSED=6.724s EXIT=0
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1049_IMMEDIATE_BACKUP profile=2 inserted=0 PASS
CONT1049_BACKUP profile=2 inserted=0 PASS independent archive, subsequent cut, cold reopen and source unchanged
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1049_IMMEDIATE_BACKUP profile=2 inserted=2 PASS
CONT1049_BACKUP profile=2 inserted=2 PASS independent archive, subsequent cut, cold reopen and source unchanged
CONT1048_REPEAT profile=2 inserted=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61419520 ELAPSED=7.840s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=112840704 ELAPSED=8.338s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
CONT1323_OPEN_FIFO queued=1 max_one_holder_per_head=true exact_ticket_order=true PASS
CONT1323_OPEN_FIFO queued=4 max_one_holder_per_head=true exact_ticket_order=true PASS
CONT1323_OPEN_FIFO queued=16 max_one_holder_per_head=true exact_ticket_order=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.077s EXIT=0
CONT1326_RELATIVE_ARCHIVE profile=1 inserted=0 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1326_RELATIVE_ARCHIVE profile=1 inserted=2 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1326_RELATIVE_ARCHIVE profile=2 inserted=0 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=2 inserted=2 PASS
CONT1326_RELATIVE_ARCHIVE profile=2 inserted=2 writer=true cold=true old_exact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63086592 ELAPSED=3.459s EXIT=0
test runtime_impl::cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide ... CONT1333_RUNTIME_CLASSES bootstrap=16777216 residual=16777216 exact_overlap=true one_short_unchanged=true all_released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
test rnd_cont62_chunk_authority::cont1377_native_physical_cold_staging_same_wire_and_one_short ... CONT1377_PHYSICAL_STAGING codec=RowMajorV1 rows=66 peak=327529 retained_headers=325360 same_wire=true one_short=true PASS
CONT1377_PHYSICAL_STAGING codec=ColumnMajorV2 rows=66 peak=327913 retained_headers=325744 same_wire=true one_short=true PASS
CONT1377_PHYSICAL_STAGING codec=TypedColumnsV3 rows=66 peak=321817 retained_headers=319648 same_wire=true one_short=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
test rnd_cont62_chunk_authority::cont1389_typed_column_observed_transition_accounts_actual_native_layout ... CONT1389_NATIVE_TYPED_COLUMN retired_specialized=768 final_resident=448 peak=1152 exact_owner=true one_short=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.077s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=91680768 ELAPSED=4.608s EXIT=0
test rnd_cont62_chunk_authority::cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes ... CONT1413_OPAQUE_NATIVE plan=314671 retained_chunks=311125 paired_peak=635576 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=1466368 ELAPSED=0.078s EXIT=0
ingress_i0013_incidence_permutation_rolling_lease: 36 PASS markers
ingress_i0013_nonincidence_rolling_lease: 36 PASS markers
CONT1416_PUBLICATION_ARC mode=0 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
CONT1416_PUBLICATION_ARC mode=1 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
CONT1416_PUBLICATION_ARC mode=2 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=72609792 ELAPSED=11.700s EXIT=0
CONT1418_ROWLOCAL_ARCHIVE append=false competing_activity_served=true stale_refused=true exact_cold=true PASS
CONT1418_ROWLOCAL_ARCHIVE append=true competing_activity_served=true stale_refused=true exact_cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60928000 ELAPSED=0.763s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=63389696 ELAPSED=0.531s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=63897600 ELAPSED=4.215s EXIT=0
test direct_relation_root::cont1106_private_placement_tests::cont1422_native_cold_recipe_owner_matches_original_map_exact_and_one_short ... CONT1422_COLD_RECIPES rows=257 requested_layout=16448 exact_scalar_sort_probes=3118 one_short=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.078s EXIT=0
Recursive physical shape actual bytes/repeated typed visits and one-short
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 470 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1347682304 ELAPSED=136.334s EXIT=0
Exact original historical stream mirror archive in all profiles; read-only does not waive replay publication guard
CONT1430_STREAM_ARCHIVE mode=1 exact_head_before_mirror=true cold_source_preserved=true PASS
CONT1430_STREAM_ARCHIVE mode=2 exact_head_before_mirror=true cold_source_preserved=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 737 filtered out; finished in 0.12s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1672798208 ELAPSED=127.214s EXIT=0
Cold eager small TopK stable ties match independent and move same owned row addresses
CONT1428_COLD_EAGER_TOPK direction=Descending tied_output=15 peak=6808 scalar_sort_probes=227 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 468 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1337200640 ELAPSED=178.557s EXIT=0
Original kernel Query and Semantics cohorts, observed cold key normalization
test result: ok. 447 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 110.83s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.86s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1336135680 ELAPSED=289.994s EXIT=0
Actual cold Γ consumer admits nested finite requested text, wrong canonical class refused
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 466 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1336188928 ELAPSED=82.677s EXIT=0
Immutable independently certified incidence coordinate permutation and same-semantic-address drift rejection
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=967122944 ELAPSED=51.355s EXIT=0
Whole kernel-semantics suite, exact Set/Bag/Map sort and early budget cutoff
CONT1408_COLD_SORT id=SemanticId(14083) requested_read_bytes=106496 atoms=29
CONT1408_COLD_SORT id=SemanticId(14084) requested_read_bytes=155648 atoms=35
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.97s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=478687232 ELAPSED=26.011s EXIT=0
Old exhaustive Γ differential, independent exact raw typed large Text comparison, forged extra class and admitted allocation
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 465 filtered out; finished in 0.07s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1331204096 ELAPSED=78.387s EXIT=0
Original issued durable suffix Arc fidelity and misplaced/missing/extra frontier-coordinate rejection
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 736 filtered out; finished in 0.24s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1693245440 ELAPSED=125.548s EXIT=0
No Directory manifest I/O in pin, absent file fails detached read, and original prefix/rotation/GC
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 732 filtered out; finished in 0.04s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1663037440 ELAPSED=127.950s EXIT=0
Exact decoded native nested payload requested before allocation and before first large cell
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 734 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1675571200 ELAPSED=131.935s EXIT=0
Canonical backing estimator real requested independent probe without a hidden scan
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 110 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=457256960 ELAPSED=17.775s EXIT=0
Independent materialized bytes vs canonical streaming SHA, bytes forgery rejected
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 735 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1687769088 ELAPSED=126.422s EXIT=0
Exact physical radix allocation boundaries and independently reproduced Patricia root/geometry
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 81 filtered out; finished in 0.76s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=354844672 ELAPSED=10.139s EXIT=0
Cold eager Anti exact left FIFO, requested canonical reads and one-short
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 464 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1331036160 ELAPSED=112.646s EXIT=0
Cold gamma nested typed proof, exact original class/FIFO and retained layout/one-short
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 465 filtered out; finished in 0.04s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1335787520 ELAPSED=63.825s EXIT=0
Residual native preimage independent bytes and semantic target proof owner
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 732 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1657933824 ELAPSED=180.076s EXIT=0
Direct cold borrowed ordered Filter: independently certified source and output length with one-short bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 460 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1308876800 ELAPSED=104.656s EXIT=0
Generic eager cold Group Count/Sum exact first FIFO and huge-F64 cancellation
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 461 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1315381248 ELAPSED=74.292s EXIT=0
Verified persistent map layout physical measured over 0..65536
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 79 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=348155904 ELAPSED=7.739s EXIT=0
Cold explicit B1 three maps and typed class probes; exact old oracle and one-short
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 462 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1309757440 ELAPSED=65.979s EXIT=0
Cold B1 posting exact native bytes/FIFO after lifetime transfer
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 463 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1318793216 ELAPSED=71.333s EXIT=0
Actual aggregate signed F64 limb layout, cancellation and survivor ownership
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 457 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1314267136 ELAPSED=60.021s EXIT=0
Actual hot TopK typed comparator, byte admission and retained old/new trees
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 458 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1322393600 ELAPSED=79.260s EXIT=0
Typed COW in both published Output trees with independently checked live pin
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 459 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1303793664 ELAPSED=88.499s EXIT=0
Cold direct Eq independent requested output extent
CONT1265_COLD_SCAN layout=144 exact=true one_short_before_visit=true source_text=307200 shared=true lying_counts_rejected=true PASS
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 0.09s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1305083904 ELAPSED=80.309s EXIT=0
Immutable native schema program 4096 pointer identity and exact mismatch
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=945360896 ELAPSED=45.999s EXIT=0
Native selected Query package suite
test result: ok. 37 passed; 0 failed; 1 ignored; 0 measured; 694 filtered out; finished in 13.51s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1666338816 ELAPSED=147.352s EXIT=0
Published original archive differential, three physical profiles
CONT1292_PUBLISHED_ARCHIVE mode=0 generation=1 exact_old_head=RevisionId(2280001) writer_head=RevisionId(2280011) detached_original=true revoked_live=true compaction=true cold=true PASS
CONT1292_PUBLISHED_ARCHIVE mode=1 generation=1 exact_old_head=RevisionId(2280001) writer_head=RevisionId(2280011) detached_original=true revoked_live=true compaction=true cold=true PASS
CONT1292_PUBLISHED_ARCHIVE mode=2 generation=1 exact_old_head=RevisionId(2280001) writer_head=RevisionId(2280011) detached_original=true revoked_live=true compaction=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 726 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=56283136 ELAPSED=89.420s EXIT=0
Actual hot typed structural Order finite normalization, independent cold canonical key
CONT1293_TYPED_ORDER dispatches=3 comparisons=3 atoms=3 text_bytes=3686400 hot_cold_equal=true exact_one_short=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 445 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1367625728 ELAPSED=88.046s EXIT=0
Live shared portable capsule lifetime, 3/3
CONT1296_PORTABLE_HISTORY mode=0 generation=1 exact_old_head=RevisionId(2280001) writer_head=RevisionId(2280011) shared_capsule_exact=true revoked_live=true last_drop=true cold=true PASS
CONT1296_PORTABLE_HISTORY mode=1 generation=1 exact_old_head=RevisionId(2280001) writer_head=RevisionId(2280011) shared_capsule_exact=true revoked_live=true last_drop=true cold=true PASS
CONT1296_PORTABLE_HISTORY mode=2 generation=1 exact_old_head=RevisionId(2280001) writer_head=RevisionId(2280011) shared_capsule_exact=true revoked_live=true last_drop=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 727 filtered out; finished in 0.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1633202176 ELAPSED=122.763s EXIT=0
Directory original nonrelative early composed chain; single-file supplied no early-frame fixture
CONT1297_COMPOSED_ARCHIVE mode=0 frames=2 commits=3 old_exact=true later_writer=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 728 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1656012800 ELAPSED=47.444s EXIT=0
Single route mutation and COW pre-admission independent BTree parity
CONT1298_EDIT_ROUTE calls=228 independent_btree=true exact_cow_layout=true refusal_unchanged=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=347246592 ELAPSED=11.961s EXIT=0
Exact causal PREPARE root recheck, no rejected WAL mutation, all three profiles
CONT1299_CAUSAL_PREPARE mode=0 same_head_foreign_root_reject=true zero_prepare_append=true exact_shared_cold=true PASS
CONT1299_CAUSAL_PREPARE mode=1 same_head_foreign_root_reject=true zero_prepare_append=true exact_shared_cold=true PASS
CONT1299_CAUSAL_PREPARE mode=2 same_head_foreign_root_reject=true zero_prepare_append=true exact_shared_cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 729 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1568677888 ELAPSED=136.580s EXIT=0
Native exact staged COMMIT Arc refusal and cold reconstruction, 3/3
CONT1290_RESIDUAL_CFNA_IO profile=0 extent=67122 writes=11 bytes=67381 sync_data=4 sync_all=1 extend=1 exact_live_owner=true PASS
CONT1290_RESIDUAL_CFNA_IO profile=1 extent=67122 writes=11 bytes=67381 sync_data=4 sync_all=1 extend=1 exact_live_owner=true PASS
CONT1290_RESIDUAL_CFNA_IO profile=2 extent=67156 writes=11 bytes=67517 sync_data=4 sync_all=1 extend=1 exact_live_owner=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 729 filtered out; finished in 2.39s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1657782272 ELAPSED=169.982s EXIT=0
Exact shared immutable tuple requested layout and observer lifecycle
CONT1301_PAYLOAD_BLOCK header_trailer_bytes=64 cross_thread_release=true error_release=true immutable_edit_detaches=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s
CONT1301_CANONICAL_TUPLE tuple=144 fund=64 retained=208 same_backing=true borrowed_source=true one_short=true last_drop=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 446 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1292873728 ELAPSED=56.359s EXIT=0
Observed primitive fold privately canonicalizes 300 KiB, from retained source
CONT1302_FOLDED_TEXT payload=307200 exact_owned=307240 requested_bytes=614400 one_short_before_copy=true borrowed_unchanged=true Eq_Order_cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 447 filtered out; finished in 0.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1280524288 ELAPSED=41.085s EXIT=0
Shared staged causal receipt reaches exact native COMMIT
CONT1299_CAUSAL_PREPARE mode=0 same_head_foreign_root_reject=true zero_prepare_append=true zero_wrong_commit_append=true exact_shared_cold=true PASS
CONT1299_CAUSAL_PREPARE mode=1 same_head_foreign_root_reject=true zero_prepare_append=true zero_wrong_commit_append=true exact_shared_cold=true PASS
CONT1299_CAUSAL_PREPARE mode=2 same_head_foreign_root_reject=true zero_prepare_append=true zero_wrong_commit_append=true exact_shared_cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 729 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1891237888 ELAPSED=97.969s EXIT=0
Scoped actual nested Eq/Order and finite canonical emission owners
CONT1242_NORMALIZATION capture=112 nested_sort=1328 combined=12424 signed_combined=13016 exact=true one_short=true signed_retry=true pinned_unchanged=true PASS
CONT1305_NESTED_ORDER peak=307800 retained=307672 compounds=3 folded_buffers=1 borrowed_raw_tie=true exact_one_short=true original_cold=true last_owner=true PASS
CONT1304_NESTED_CANONICAL peak=308120 retained=307864 compounds=5 folded_buffers=1 exact_one_short=true original_cold=true last_owner=true PASS
test result: ok. 10 passed; 0 failed; 1 ignored; 0 measured; 439 filtered out; finished in 0.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=52789248 ELAPSED=53.634s EXIT=0
Checked cold eager Join index, spans and exact output
CONT1307_COLD_JOIN source=600 roster=272 output=864 exact_short=true claimed_count_3_5_rejected=true typed_fifo_differential=true payload_shared=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 450 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1287749632 ELAPSED=51.546s EXIT=0
Cold Filter input reuse and direct ordered borrowed collector
CONT1307_COLD_JOIN source=600 roster=272 output=864 exact_short=true claimed_count_3_5_rejected=true typed_fifo_differential=true payload_shared=true PASS
CONT1277_COLD_OUTPUT direct=3 union=7 one_short_before_rank_callbacks=true PASS
CONT1287_COLD_PROJECT source=144 output=240 exact=true one_short_before_allocation=true payload_aliased=true PASS
CONT1265_COLD_SCAN layout=144 exact=true one_short_before_visit=true source_text=307200 shared=true lying_counts_rejected=true PASS
CONT1244_COLD_CONTRACTION classes=64 peak=120008 visits=1152 exact=true one_short=true retry=true PASS
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 447 filtered out; finished in 0.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1292800000 ELAPSED=52.369s EXIT=0
Dense cold TopK exact ties and canonical comparison
CONT1310_COLD_DENSE_TOPK source_project=1200 sort=480 output=96 exact_short=true tied_fifo=true claimed_extent_checked=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 452 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1301286912 ELAPSED=48.520s EXIT=0
Actual 1025-bit retained natural limb owner with exact layout/refund
CONT1312_DEBT_LIMBS magnitude_bits=1025 actual_layout=264 exact_arithmetic=true last_pin_zero=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 453 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1311035392 ELAPSED=35.745s EXIT=0
Encrypted packed migration uses original JournalAllocation envelope and independent cold readback
CONT1290_RESIDUAL_CFNA_IO profile=0 extent=67122 writes=11 bytes=67381 sync_data=4 sync_all=1 extend=1 exact_live_owner=true PASS
CONT1290_RESIDUAL_CFNA_IO profile=1 extent=67122 writes=11 bytes=67381 sync_data=4 sync_all=1 extend=1 exact_live_owner=true PASS
CONT1290_RESIDUAL_CFNA_IO profile=2 extent=67156 writes=11 bytes=67517 sync_data=4 sync_all=1 extend=1 exact_live_owner=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 729 filtered out; finished in 2.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1642954752 ELAPSED=126.950s EXIT=0
Cold eager Set/Bag Union, Distinct, Difference, one-short independent old query
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 454 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1294278656 ELAPSED=81.960s EXIT=0
Cold direct TopK: 30 exact independently sorted outcomes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 455 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1293250560 ELAPSED=68.635s EXIT=0
Cold borrowed Eq independent exact layout and byte admission
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 456 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1304092672 ELAPSED=86.218s EXIT=0
Three profiles: measured residual CFNA geometry and I/O
CONT1290_RESIDUAL_CFNA_IO profile=1 extent=67122 writes=11 bytes=67381 sync_data=4 sync_all=1 extend=1 exact_live_owner=true PASS
CONT1290_RESIDUAL_CFNA_IO profile=2 extent=67156 writes=11 bytes=67517 sync_data=4 sync_all=1 extend=1 exact_live_owner=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 730 filtered out; finished in 2.82s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1658650624 ELAPSED=144.686s EXIT=0
Owned AEAD exact wire oracle, seven sizes and same pre-reserved owner
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 731 filtered out; finished in 0.24s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1674993664 ELAPSED=137.533s EXIT=0
```

Candidate cut: 1434 preferred, 1431 fallback. Exact bundled production bytes proved by its independent full typecheck, unit/doc and scoped physical harness. Original physical test bodies were not altered. Heavy exact 31×300 KiB is an exact registered test in a separate sandbox/batch using the same linked binary. No late isolated code used as gate evidence.

## Remaining

- #14: остались неохваченные nested canonical и прочие payload owners, generic map mutation/rank/sort probes, неохваченные eager/contraction/limbs и реальный aggregate hot→cold resident/candidate/scratch contract. Сохранить admitted grammar, N4096, >2^64 и 31×300 KiB physical revoke.
- #17: conditional supported-service progress ещё не закрыт: оставшийся published-relative composed archive, transport и полный paved residual checkpoint/fairness bound. Не считать CFNA syscall count или scoped cohort matrix дедлайном. Не откладывать #16 после настоящего закрытия.
- No SQL routing/fallback, new grammar, cap raise or weaker guarantee.

Delta to prior ZIP: 11 files.
- crates/kernel-durability/src/store/recovery.rs
- crates/kernel-durability/src/store/tests.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/rel_eval.rs
- crates/kernel-query/src/relation_state.rs
- crates/kernel-query/src/relational_operators.rs
- crates/kernel-semantics/src/canonical_key.rs
- crates/kernel-semantics/src/equivalence.rs
- crates/kernel-semantics/src/ordering.rs
