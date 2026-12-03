# CONT1277 1483: native Query owners и off-turn CFCP staging

UTC 2026-12-03T08:49:33Z → 2026-12-03T09:09:33Z. Elapsed 20:00. **Scoped verified. ZDM 15/17, PASS653 6/7. #14, #17 OPEN, #16 final pending.** Не все пробные изменения вошли в выбранный исходник.

## Production cut

- #14: ordered Query target now borrows already issued graph Row owners for both B1 and native TypedColumns, removing the full shallow copy; independent byte-for-byte native images with 97 rows, mixed nested payloads, and four physical chunks across three original codecs.
- #17: one exact native source suffix/replay rank proof shared across target relations. Preformed verified transport uses the original source dependency sets by reference and reuses a compiled Bag classifier instead of preparing each under the final fence.
- #14: retained exact Query catalogue now shares the persistent original map on no-op retries rather than copying all graph roots, uses existing observed bootstrap backing for actual pages. Exact independent owner lifetime: 488 B graph map, 6,888 B total scoped shared resident, old/new same root, still charged after first owner dies, zero on last drop.
- #17: Directory historic checkpoint writes and fsyncs its actual native CFCP chunked Physical/B1 root in the original reserved generation outside writer guards. Publishing checks same captured authority, generation and file identities, then still uses original single manifest/WAL publisher and unchanged seven crash points. Real same-head WAL seal succeeded while newer CFCP was already on disk but unpublished; stale stage rejected and reservation unlinked, old/fresh cold recovery exact.
- Typecheck / unit proof may come from the byte-for-byte identical full source tree labeled 1472, verified for every member. The mixed-cache physical phase is never used; all physical tests on the candidate ran the separately pinned 1483 executable.
- #14: private placement window admits pending map, removal grow overlap and sorted net allocation with preexisting requested-layout work. Exact measured 9,936 B at window peak; one byte short rejects, and original source stays unchanged. Independently compare exact B1 and native wire against sequential physical publication.
- Additional exact historical checkpoint acceptance: 4 original scenarios × 7 actual SIGKILL plus fail-closed expiring Query. These do not replace the original 72-case matrix or final #16.

## Verification

PROCESS_GROUP_RSS_SAMPLED_PEAK плюс RLIMIT_DATA 4 GiB; shell/cloud без cgroup, это не строгая 4 GiB сертификация. Флаги cargo offline --locked check -j2 / test -j1 (CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256). Scope kernel-plan оставляет неизменные bodies воркеров/физических тестов, полная типизация проверяет оригинальную регистрацию.

```text
CHECK:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9m 09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2841206784 ELAPSED=550.152s EXIT=0
PHYSICAL HARNESS:
    Finished `test` profile [unoptimized] target(s) in 3m 54s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1336/debug/build/kernel-plan/19f013edcb8034ce/out/kernel_plan-19f013edcb8034ce)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3216228352 ELAPSED=234.282s EXIT=0
UNIT/DOC:
    Finished `test` profile [unoptimized] target(s) in 2m 29s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 3.02s
test result: ok. 83 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.42s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 450 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 185.07s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.68s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1333862400 ELAPSED=360.858s EXIT=0
```

58 физических точных тестов, batch exit 0 (включая 72 прежних crash, 18 rolling, 18 hostile mixed, физический N4096 и 3/3 exact heavy revoke). Наблюдавшийся максимум держателя в 18 hostile Q/I/H: 13009594 ns, не доказательство задержки или отсутствия starvation. #16 не финальная: реальный rerun по закрытому коду ещё обязателен.

```text
START cont1224_epoch_group_storage_acceptance 2026-12-03T09:02:24Z names=1
tests::cont1224_epoch_group_storage_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 1.20s PROCESS_GROUP_RSS_SAMPLED_PEAK=67198976 ELAPSED=1.232s EXIT=0
START cont1224_epoch_group_lease_acceptance 2026-12-03T09:02:25Z names=1
tests::cont1224_epoch_group_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 2.07s PROCESS_GROUP_RSS_SAMPLED_PEAK=67915776 ELAPSED=2.177s EXIT=0
START cont1224_epoch_group_field_lease_acceptance 2026-12-03T09:02:27Z names=1
tests::cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 2.28s PROCESS_GROUP_RSS_SAMPLED_PEAK=67928064 ELAPSED=2.298s EXIT=0
START cont1224_epoch_group_suffix_acceptance 2026-12-03T09:02:30Z names=1
tests::cont1224_epoch_group_suffix_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 1.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=66408448 ELAPSED=1.051s EXIT=0
START cont1273_mixed_query_history_rolling_writers_matrix 2026-12-03T09:02:31Z names=1
tests::cont1273_mixed_query_history_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 18.23s PROCESS_GROUP_RSS_SAMPLED_PEAK=81829888 ELAPSED=18.350s EXIT=0
START cont1237_group_off_turn_retry_matrix 2026-12-03T09:02:49Z names=1
tests::cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.33s PROCESS_GROUP_RSS_SAMPLED_PEAK=61583360 ELAPSED=0.387s EXIT=0
START cont1213_exact_group_retry_matrix 2026-12-03T09:02:50Z names=1
tests::cont1213_exact_group_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.34s PROCESS_GROUP_RSS_SAMPLED_PEAK=66502656 ELAPSED=0.388s EXIT=0
START cont1253_graph_successor_exact_admission 2026-12-03T09:02:50Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=8876032 ELAPSED=0.089s EXIT=0
START cont1263_initial_migration_class_formed_off_turn 2026-12-03T09:02:50Z names=1
tests::cont1263_initial_migration_class_formed_off_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 6.74s PROCESS_GROUP_RSS_SAMPLED_PEAK=75333632 ELAPSED=6.763s EXIT=0
START cont1267_pinned_retry_suffix_does_not_hold_writer_turn 2026-12-03T09:02:57Z names=1
tests::cont1267_pinned_retry_suffix_does_not_hold_writer_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 6.18s PROCESS_GROUP_RSS_SAMPLED_PEAK=78827520 ELAPSED=6.252s EXIT=0
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T09:03:04Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.61s PROCESS_GROUP_RSS_SAMPLED_PEAK=53075968 ELAPSED=0.625s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T09:03:04Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 121.81s PROCESS_GROUP_RSS_SAMPLED_PEAK=150106112 ELAPSED=121.849s EXIT=0
START cont1104_filter_query_positive_credit_all_profiles 2026-12-03T09:05:06Z names=1
tests::cont1104_filter_query_positive_credit_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 14.24s PROCESS_GROUP_RSS_SAMPLED_PEAK=83243008 ELAPSED=14.274s EXIT=0
START cont1116_variable_pointwise_lease 2026-12-03T09:05:20Z names=1
tests::cont1116_variable_pointwise_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 1.46s PROCESS_GROUP_RSS_SAMPLED_PEAK=67600384 ELAPSED=1.510s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T09:05:22Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 8.20s PROCESS_GROUP_RSS_SAMPLED_PEAK=83767296 ELAPSED=8.255s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T09:05:30Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 7.67s PROCESS_GROUP_RSS_SAMPLED_PEAK=77717504 ELAPSED=7.734s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T09:05:38Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 6.17s PROCESS_GROUP_RSS_SAMPLED_PEAK=135454720 ELAPSED=6.215s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T09:05:44Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 8.48s PROCESS_GROUP_RSS_SAMPLED_PEAK=135704576 ELAPSED=8.487s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T09:05:53Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 6.47s PROCESS_GROUP_RSS_SAMPLED_PEAK=79155200 ELAPSED=6.541s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T09:05:59Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 2.23s PROCESS_GROUP_RSS_SAMPLED_PEAK=69931008 ELAPSED=2.317s EXIT=0
START cont1231_compound_rank_one_survivor_query 2026-12-03T09:06:02Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 30.24s PROCESS_GROUP_RSS_SAMPLED_PEAK=99549184 ELAPSED=30.245s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T09:06:32Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 42.02s PROCESS_GROUP_RSS_SAMPLED_PEAK=99323904 ELAPSED=42.074s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T09:07:14Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 32.35s PROCESS_GROUP_RSS_SAMPLED_PEAK=102346752 ELAPSED=32.422s EXIT=0
START cont1306_holder_diagnostic_never_allocates_during_a_turn 2026-12-03T09:07:47Z names=1
runtime_impl::cont1306_holder_diagnostic_never_allocates_during_a_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
BATCH_EXIT=0

START cont1251_building_exact_physical_revoke 2026-12-03T09:02:24Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 330.62s PROCESS_GROUP_RSS_SAMPLED_PEAK=351174656 ELAPSED=330.659s EXIT=0
BATCH_EXIT=0

START cont721_rowlocal_seven_real_sigkill_checkpoint_and_compaction 2026-12-03T09:03:24Z names=1
tests::cont721_rowlocal_seven_real_sigkill_checkpoint_and_compaction exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 1.75s PROCESS_GROUP_RSS_SAMPLED_PEAK=129613824 ELAPSED=1.826s EXIT=0
START cont722_query_seven_real_sigkill_checkpoint_and_compaction 2026-12-03T09:03:26Z names=1
tests::cont722_query_seven_real_sigkill_checkpoint_and_compaction exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 1.67s PROCESS_GROUP_RSS_SAMPLED_PEAK=128094208 ELAPSED=1.677s EXIT=0
START cont722_query_expiring_retention_remains_fail_closed_for_checkpoint 2026-12-03T09:03:28Z names=1
tests::cont722_query_expiring_retention_remains_fail_closed_for_checkpoint exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.35s PROCESS_GROUP_RSS_SAMPLED_PEAK=64688128 ELAPSED=0.382s EXIT=0
START cont724_mixed_mode16_seven_real_sigkill_checkpoint_and_compaction 2026-12-03T09:03:28Z names=1
tests::cont724_mixed_mode16_seven_real_sigkill_checkpoint_and_compaction exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 2.11s PROCESS_GROUP_RSS_SAMPLED_PEAK=129740800 ELAPSED=2.130s EXIT=0
START cont726_complex_mixed_mode16_seven_real_sigkill_checkpoint_and_compaction 2026-12-03T09:03:31Z names=1
tests::cont726_complex_mixed_mode16_seven_real_sigkill_checkpoint_and_compaction exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 14.14s PROCESS_GROUP_RSS_SAMPLED_PEAK=133971968 ELAPSED=14.226s EXIT=0
BATCH_EXIT=0

ADDITIONAL NATIVE REGRESSIONS:
START cont1048_migrate_after_relation_cut 2026-12-03T09:02:24Z names=1
tests::cont1048_migrate_after_relation_cut exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 6.29s PROCESS_GROUP_RSS_SAMPLED_PEAK=65683456 ELAPSED=6.378s EXIT=0
START cont1049_backup_retained_relation_archive_all_profiles 2026-12-03T09:02:30Z names=1
tests::cont1049_backup_retained_relation_archive_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 7.14s PROCESS_GROUP_RSS_SAMPLED_PEAK=65536000 ELAPSED=7.227s EXIT=0
START cont1096_rowlocal_32768_delta_cold_oracle 2026-12-03T09:02:37Z names=1
tests::cont1096_rowlocal_32768_delta_cold_oracle exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 9.35s PROCESS_GROUP_RSS_SAMPLED_PEAK=117080064 ELAPSED=9.436s EXIT=0
START cont393_source_native_schema_migration_pass_through 2026-12-03T09:02:47Z names=1
tests::cont393_source_native_schema_migration_pass_through_gamma_reopens exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.14s PROCESS_GROUP_RSS_SAMPLED_PEAK=52908032 ELAPSED=0.154s EXIT=0
START cont1323_open_fifo_holder_interleaves_at_most_once_per_head_ticket 2026-12-03T09:02:47Z names=1
runtime_impl::cont1323_open_fifo_holder_interleaves_at_most_once_per_head_ticket exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.02s PROCESS_GROUP_RSS_SAMPLED_PEAK=8982528 ELAPSED=0.082s EXIT=0
START cont1326_relative_archive_pins_old_authority_while_next_writer_commits 2026-12-03T09:02:47Z names=1
tests::cont1326_relative_archive_pins_old_authority_while_next_writer_commits exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 4.75s PROCESS_GROUP_RSS_SAMPLED_PEAK=66523136 ELAPSED=4.817s EXIT=0
START cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide 2026-12-03T09:02:52Z names=1
runtime_impl::cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.086s EXIT=0
START cont1377_native_physical_cold_staging_same_wire_and_one_short 2026-12-03T09:02:52Z names=1
rnd_cont62_chunk_authority::cont1377_native_physical_cold_staging_same_wire_and_one_short exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.05s PROCESS_GROUP_RSS_SAMPLED_PEAK=9039872 ELAPSED=0.082s EXIT=0
START cont1389_typed_column_observed_transition_accounts_actual_native_layout 2026-12-03T09:02:52Z names=1
rnd_cont62_chunk_authority::cont1389_typed_column_observed_transition_accounts_actual_native_layout exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1406_cold_passthrough_matches_exact_original_wire_with_one_native_decode 2026-12-03T09:02:53Z names=1
rnd_cont62_chunk_authority::cont1406_cold_passthrough_matches_exact_original_wire_with_one_native_decode exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 5.55s PROCESS_GROUP_RSS_SAMPLED_PEAK=96976896 ELAPSED=5.634s EXIT=0
START cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes 2026-12-03T09:02:58Z names=1
rnd_cont62_chunk_authority::cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.09s PROCESS_GROUP_RSS_SAMPLED_PEAK=28811264 ELAPSED=0.153s EXIT=0
START ingress_i0013_incidence_permutation_rolling_lease 2026-12-03T09:02:58Z names=1
tests::ingress_i0013_incidence_permutation_rolling_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 7.85s PROCESS_GROUP_RSS_SAMPLED_PEAK=70352896 ELAPSED=7.923s EXIT=0
START ingress_i0013_nonincidence_rolling_lease 2026-12-03T09:03:06Z names=1
tests::ingress_i0013_nonincidence_rolling_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 6.41s PROCESS_GROUP_RSS_SAMPLED_PEAK=67485696 ELAPSED=6.452s EXIT=0
START cont1416_actual_publication_owner_is_private_before_fifo 2026-12-03T09:03:13Z names=1
tests::cont1416_actual_publication_owner_is_private_before_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 5.13s PROCESS_GROUP_RSS_SAMPLED_PEAK=75837440 ELAPSED=5.180s EXIT=0
START cont1418_detached_archive_proof_declines_advanced_writer_and_same_head_rotation 2026-12-03T09:03:18Z names=1
tests::cont1418_detached_archive_proof_declines_advanced_writer_and_same_head_rotation exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.36s PROCESS_GROUP_RSS_SAMPLED_PEAK=64675840 ELAPSED=0.381s EXIT=0
START cont877_original_archived_bag_history_uses_canonical_rowlocal_wal 2026-12-03T09:03:19Z names=1
tests::cont877_original_archived_bag_history_uses_canonical_rowlocal_wal exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.30s PROCESS_GROUP_RSS_SAMPLED_PEAK=66707456 ELAPSED=0.380s EXIT=0
START cont723_joint_query_rowlocal_checkpoint_compaction_cold_provenance 2026-12-03T09:03:19Z names=1
tests::cont723_joint_query_rowlocal_checkpoint_compaction_cold_provenance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 1.50s PROCESS_GROUP_RSS_SAMPLED_PEAK=67063808 ELAPSED=1.513s EXIT=0
START cont1422_native_cold_recipe_owner_matches_original_map_exact_and_one_short 2026-12-03T09:03:21Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1422_native_cold_recipe_owner_matches_original_map_exact_and_one_short exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.094s EXIT=0
START cont1436_full_cph1_query_source_proof_detaches_before_writer_and_rechecks_cut 2026-12-03T09:03:21Z names=1
tests::cont1436_full_cph1_query_source_proof_detaches_before_writer_and_rechecks_cut exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.33s PROCESS_GROUP_RSS_SAMPLED_PEAK=65228800 ELAPSED=0.379s EXIT=0
START cont1442_native_migration_reuses_exact_issued_materialization_spec_roots 2026-12-03T09:03:21Z names=1
tests::cont1442_native_migration_reuses_exact_issued_materialization_spec_roots exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.35s PROCESS_GROUP_RSS_SAMPLED_PEAK=64602112 ELAPSED=0.416s EXIT=0
START cont1443_detached_cph1_rejects_same_head_original_wal_advance 2026-12-03T09:03:22Z names=1
tests::cont1443_detached_cph1_rejects_same_head_original_wal_advance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.11s PROCESS_GROUP_RSS_SAMPLED_PEAK=61194240 ELAPSED=0.153s EXIT=0
START cont1445_migration_layout_direct_source_matches_external_recipe_oracle 2026-12-03T09:03:22Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1445_migration_layout_direct_source_matches_external_recipe_oracle exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=286720 ELAPSED=0.077s EXIT=0
START cont1447_detached_physical_head_image_no_writer_lock_exact_stale 2026-12-03T09:03:22Z names=1
tests::cont1447_detached_physical_head_image_no_writer_lock_exact_stale exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.18s PROCESS_GROUP_RSS_SAMPLED_PEAK=65110016 ELAPSED=0.228s EXIT=0
START cont1467_staged_directory_checkpoint_is_unpublished_while_original_wal_serves 2026-12-03T09:03:22Z names=1
tests::cont1467_staged_directory_checkpoint_is_unpublished_while_original_wal_serves exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.13s PROCESS_GROUP_RSS_SAMPLED_PEAK=65208320 ELAPSED=0.153s EXIT=0
START cont1459_borrowed_chunk_install_matches_owned_wire_and_keeps_source_rows 2026-12-03T09:03:22Z names=1
rnd_cont62_chunk_authority::cont1459_borrowed_chunk_install_matches_owned_wire_and_keeps_source_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.18s PROCESS_GROUP_RSS_SAMPLED_PEAK=30953472 ELAPSED=0.228s EXIT=0
START cont1465_retained_graph_catalog_shares_and_retires_original_backing 2026-12-03T09:03:23Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1465_retained_graph_catalog_shares_and_retires_original_backing exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1472_placement_window_exact_requested_layout_one_short 2026-12-03T09:03:23Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1472_placement_window_exact_requested_layout_one_short exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.078s EXIT=0
START cont1106_private_graph_stable_placement_and_cold_fifo 2026-12-03T09:03:23Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1106_private_graph_stable_placement_and_cold_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 190 filtered out; finished in 1.36s PROCESS_GROUP_RSS_SAMPLED_PEAK=48148480 ELAPSED=1.444s EXIT=0
BATCH_EXIT=0
```

```text
CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=67198976 ELAPSED=1.232s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=67915776 ELAPSED=2.177s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=67928064 ELAPSED=2.298s EXIT=0
CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=66408448 ELAPSED=1.051s EXIT=0
CONT1273_QIH_COHORT mode=1 staged=true writers=16 groups=32 stale=218 cohort_ms=979.423 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=1 groups=2 stale=0 cohort_ms=19.061 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=4 groups=8 stale=12 cohort_ms=116.756 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=16 groups=32 stale=231 cohort_ms=1136.073 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=1 groups=2 stale=0 cohort_ms=26.034 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=4 groups=8 stale=12 cohort_ms=95.272 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=16 groups=32 stale=232 cohort_ms=845.490 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=81829888 ELAPSED=18.350s EXIT=0
test tests::cont1237_group_off_turn_retry_matrix ... CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61583360 ELAPSED=0.387s EXIT=0
CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=66502656 ELAPSED=0.388s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=568 retained_output=1872 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=5112 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=140328 stale_peak=140520 fresh_peak=140328 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=140328 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=8876032 ELAPSED=0.089s EXIT=0
CONT1263_OFFTURN_CLASS mode=0 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=1 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=2 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=75333632 ELAPSED=6.763s EXIT=0
CONT1267_OFFTURN_SUFFIX mode=0 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=1 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=2 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=78827520 ELAPSED=6.252s EXIT=0
CONT1262_COLD_FIFO_ORACLE kind=RowStore rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=ValueColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=TypedColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=53075968 ELAPSED=0.625s EXIT=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=31950.129 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=32210.989 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=47403.451 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=150106112 ELAPSED=121.849s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=83243008 ELAPSED=14.274s EXIT=0
CONT1116_POINTWISE mode=0 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=1 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=2 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=67600384 ELAPSED=1.510s EXIT=0
CONT1332_RUNTIME_POOLS mode=1 bootstrap=179264 residual=512 last_drop=0 PASS
CONT1311_BUILDING_B1_RESIDENT mode=1 bytes=512 pin_exact=true last_drop=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=272160 committed=136080 discarded_loser=true PASS
CONT1332_RUNTIME_POOLS mode=2 bootstrap=179264 residual=512 last_drop=0 PASS
CONT1311_BUILDING_B1_RESIDENT mode=2 bytes=512 pin_exact=true last_drop=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=83767296 ELAPSED=8.255s EXIT=0
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=409328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1311_PRESSURE_B1_RESIDENT mode=1 bytes=1536 pin_exact=true last_drop=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=409328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1311_PRESSURE_B1_RESIDENT mode=2 bytes=1536 pin_exact=true last_drop=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=77717504 ELAPSED=7.734s EXIT=0
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1236_integrated_migration_crash_matrix: 48 PASS markers
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=107 elapsed_ms=265.904 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=5.676 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=39.903 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=117 elapsed_ms=355.863 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=8.287 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=5 elapsed_ms=37.569 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=118 elapsed_ms=283.205 credit=(224, 3936, 8370640, 1041312) PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=79155200 ELAPSED=6.541s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69931008 ELAPSED=2.317s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=99549184 ELAPSED=30.245s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=99323904 ELAPSED=42.074s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=102346752 ELAPSED=32.422s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=351174656 ELAPSED=330.659s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=129613824 ELAPSED=1.826s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=128094208 ELAPSED=1.677s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=64688128 ELAPSED=0.382s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=129740800 ELAPSED=2.130s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=133971968 ELAPSED=14.226s EXIT=0
CONT1048_MIGRATION profile=1 inserted=0 PASS
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1048_MIGRATION profile=1 inserted=2 PASS
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1048_MIGRATION profile=2 inserted=0 PASS
CONT1048_REPEAT profile=2 inserted=2 PASS
CONT1048_MIGRATION profile=2 inserted=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=65683456 ELAPSED=6.378s EXIT=0
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1049_IMMEDIATE_BACKUP profile=2 inserted=0 PASS
CONT1049_BACKUP profile=2 inserted=0 PASS independent archive, subsequent cut, cold reopen and source unchanged
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1049_IMMEDIATE_BACKUP profile=2 inserted=2 PASS
CONT1049_BACKUP profile=2 inserted=2 PASS independent archive, subsequent cut, cold reopen and source unchanged
CONT1048_REPEAT profile=2 inserted=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=65536000 ELAPSED=7.227s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=117080064 ELAPSED=9.436s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=52908032 ELAPSED=0.154s EXIT=0
CONT1323_OPEN_FIFO queued=1 max_one_holder_per_head=true exact_ticket_order=true PASS
CONT1323_OPEN_FIFO queued=4 max_one_holder_per_head=true exact_ticket_order=true PASS
CONT1323_OPEN_FIFO queued=16 max_one_holder_per_head=true exact_ticket_order=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=8982528 ELAPSED=0.082s EXIT=0
CONT1326_RELATIVE_ARCHIVE profile=1 inserted=0 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1326_RELATIVE_ARCHIVE profile=1 inserted=2 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1326_RELATIVE_ARCHIVE profile=2 inserted=0 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=2 inserted=2 PASS
CONT1326_RELATIVE_ARCHIVE profile=2 inserted=2 writer=true cold=true old_exact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=66523136 ELAPSED=4.817s EXIT=0
test runtime_impl::cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide ... CONT1333_RUNTIME_CLASSES bootstrap=16777216 residual=16777216 exact_overlap=true one_short_unchanged=true all_released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.086s EXIT=0
test rnd_cont62_chunk_authority::cont1377_native_physical_cold_staging_same_wire_and_one_short ... CONT1377_PHYSICAL_STAGING codec=RowMajorV1 rows=66 peak=327529 retained_headers=325360 same_wire=true one_short=true PASS
CONT1377_PHYSICAL_STAGING codec=ColumnMajorV2 rows=66 peak=327913 retained_headers=325744 same_wire=true one_short=true PASS
CONT1377_PHYSICAL_STAGING codec=TypedColumnsV3 rows=66 peak=321817 retained_headers=319648 same_wire=true one_short=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=9039872 ELAPSED=0.082s EXIT=0
test rnd_cont62_chunk_authority::cont1389_typed_column_observed_transition_accounts_actual_native_layout ... CONT1389_NATIVE_TYPED_COLUMN retired_specialized=768 final_resident=448 peak=1152 exact_owner=true one_short=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=96976896 ELAPSED=5.634s EXIT=0
test rnd_cont62_chunk_authority::cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes ... CONT1413_OPAQUE_NATIVE plan=314671 retained_chunks=311125 paired_peak=635576 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=28811264 ELAPSED=0.153s EXIT=0
ingress_i0013_incidence_permutation_rolling_lease: 36 PASS markers
ingress_i0013_nonincidence_rolling_lease: 36 PASS markers
CONT1416_PUBLICATION_ARC mode=0 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
CONT1416_PUBLICATION_ARC mode=1 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
CONT1416_PUBLICATION_ARC mode=2 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=75837440 ELAPSED=5.180s EXIT=0
CONT1418_ROWLOCAL_ARCHIVE append=false competing_activity_served=true stale_refused=true exact_cold=true PASS
CONT1418_ROWLOCAL_ARCHIVE append=true competing_activity_served=true stale_refused=true exact_cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=64675840 ELAPSED=0.381s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=66707456 ELAPSED=0.380s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=67063808 ELAPSED=1.513s EXIT=0
test direct_relation_root::cont1106_private_placement_tests::cont1422_native_cold_recipe_owner_matches_original_map_exact_and_one_short ... CONT1422_COLD_RECIPES rows=257 requested_layout=16448 exact_scalar_sort_probes=3118 one_short=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.094s EXIT=0
CONT1436_DETACHED_CPH1 append=false writer_served=true exact_stale_refusal=true fresh_retry_cold=true PASS
CONT1436_DETACHED_CPH1 append=true writer_served=true exact_stale_refusal=true fresh_retry_cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=65228800 ELAPSED=0.379s EXIT=0
CONT1442_ISSUED_SPECS mode=0 exact_3_persistent_roots=true materializations=2 cold=true PASS
CONT1442_ISSUED_SPECS mode=1 exact_3_persistent_roots=true materializations=2 cold=true PASS
CONT1442_ISSUED_SPECS mode=2 exact_3_persistent_roots=true materializations=2 cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=64602112 ELAPSED=0.416s EXIT=0
CONT1443_ARCHIVE_SAME_HEAD_WAL exact_seal_advance=true stale_refused=true cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61194240 ELAPSED=0.153s EXIT=0
CONT1445_DIRECT_LAYOUT kind=RowStore independent_wire_equal=true duplicate_refused=true exact_cold=true PASS
CONT1445_DIRECT_LAYOUT kind=ValueColumnar independent_wire_equal=true duplicate_refused=true exact_cold=true PASS
CONT1445_DIRECT_LAYOUT kind=TypedColumnar independent_wire_equal=true duplicate_refused=true exact_cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=286720 ELAPSED=0.077s EXIT=0
CONT1447_DETACHED_HEAD_IMAGE physical_formed=true same_head_seal_served=true stale_refused=true cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=65110016 ELAPSED=0.228s EXIT=0
CONT1467_STAGED_CFCP actual_file=true unpublished=true same_head_seal_served=true stale_reservation_released=true cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=65208320 ELAPSED=0.153s EXIT=0
test rnd_cont62_chunk_authority::cont1459_borrowed_chunk_install_matches_owned_wire_and_keeps_source_rows ... CONT1459_BORROWED_CHUNK codec=RowMajorV1 rows=97 owned_wires_identical=true no_input_move=true invalid_width_refused=true PASS
CONT1459_BORROWED_CHUNK codec=ColumnMajorV2 rows=97 owned_wires_identical=true no_input_move=true invalid_width_refused=true PASS
CONT1459_BORROWED_CHUNK codec=TypedColumnsV3 rows=97 owned_wires_identical=true no_input_move=true invalid_width_refused=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=30953472 ELAPSED=0.228s EXIT=0
CONT1465_GRAPH_CATALOG graph_map_layout=488 resident=6888 shared_old_pin=true final_zero=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
CONT1472_WINDOW_LAYOUT measured_peak=9936 exact_b1_wire=true one_byte_short=true original_unchanged=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.078s EXIT=0
test direct_relation_root::cont1106_private_placement_tests::cont1106_private_graph_stable_placement_and_cold_fifo ... CONT1114_PAGE_ORACLE transitions=210 native_pages=261 window_pages=136 PASS
CONT1112_PLACEMENT_ORACLE transitions=210 windows=74 barriers=39 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=48148480 ELAPSED=1.444s EXIT=0
Six exact preformed COMMIT roots and true same-head stale refusal
CONT1299_CAUSAL_PREPARE mode=0 same_head_foreign_root_reject=true zero_prepare_append=true zero_wrong_commit_append=true exact_shared_cold=true PASS
CONT1482_CAUSAL_EXACT_SWAP mode=1 six_exact_roots=true original_stale_guards=true PASS
CONT1299_CAUSAL_PREPARE mode=1 same_head_foreign_root_reject=true zero_prepare_append=true zero_wrong_commit_append=true exact_shared_cold=true PASS
CONT1482_CAUSAL_EXACT_SWAP mode=2 six_exact_roots=true original_stale_guards=true PASS
CONT1299_CAUSAL_PREPARE mode=2 same_head_foreign_root_reject=true zero_prepare_append=true zero_wrong_commit_append=true exact_shared_cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 739 filtered out; finished in 0.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1702055936 ELAPSED=196.215s EXIT=0
Detached GHG1/CPH1 parity against original live reference in active/published cuts in all profiles; pinned old bytes after mirror+rotation
CONT1449_CAPSULE_PIN mode=1 exact_active_and_published_bytes=true pins_released=true stale_read_only=true cold=true PASS
CONT1449_CAPSULE_PIN mode=2 exact_active_and_published_bytes=true pins_released=true stale_read_only=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 739 filtered out; finished in 0.38s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1699479552 ELAPSED=168.687s EXIT=0
Exact checked GHG1 token denies actual same-HEAD WAL seal advance, separately denies later idempotency epoch, rejects forged bytes
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 738 filtered out; finished in 0.20s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1693425664 ELAPSED=144.461s EXIT=0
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

Candidate cut: immutable executable 1483 preferred; exact 1471 forward-only fallback. The mixed-cache batch of isolated 1472 is not claimed or used to select the source. Exact bundled production bytes proved by its independent full typecheck, unit/doc and scoped physical harness. Original physical test bodies were not altered. Heavy exact 31×300 KiB is an exact registered test in a separate sandbox/batch using the same linked binary. No late isolated code used as gate evidence.

## Remaining

- #14: остались неохваченные nested canonical и прочие payload owners, generic map mutation/rank/sort probes, неохваченные eager/contraction/limbs и реальный aggregate hot→cold resident/candidate/scratch contract. Сохранить admitted grammar, N4096, >2^64 и 31×300 KiB physical revoke.
- #17: conditional supported-service progress ещё не закрыт: remaining lower capsule/publication validation, durable manifest/WAL I/O и полный residual/fairness bound. Не считать CFNA syscall count или scoped cohort matrix дедлайном. Не откладывать #16 после настоящего закрытия.
- 24 исходных полных I0013 archive/checkpoint probes остаются явно BLOCKED: 12 для combined field+Query и 12 для exact occurrence Γ за пределами migration-only chronology. Scoped I0013 live/cold проходит; не заменять им исторический gate.
- No SQL routing/fallback, new grammar, cap raise or weaker guarantee.

Delta to prior ZIP: 12 files.
- crates/kernel-durability/src/lib.rs
- crates/kernel-durability/src/store.rs
- crates/kernel-durability/src/store/checkpoint_publication.rs
- crates/kernel-durability/src/store/directory_stage_h0010.rs
- crates/kernel-durability/src/store/replay_cut_h0001.rs
- crates/kernel-durability/src/store/retention_cut748.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-transport/src/typed.rs
