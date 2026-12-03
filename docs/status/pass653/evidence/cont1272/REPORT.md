# CONT1272 1400: нативные cold RowLocal, payload и manifest вне writer lock

UTC 2026-12-03T07:09:33Z → 2026-12-03T07:29:33Z. Elapsed 20:00. **Scoped verified. ZDM 15/17, PASS653 6/7. #14, #17 OPEN, #16 final pending.** Не все пробные изменения вошли в выбранный исходник.

## Production cut

- #14: cold ordinary RowLocal/Passthrough verifies original stable source handles and target physical FIFO using one reusable checked source/target row instead of full source and target copies. Native B1 and layout publication still check exact original topology and semantics. One verified borrowed RowLocal converter per relation is consumed in bootstrap, retry and cold; original 32768-row noninjective cold oracle passes.
- #14: physical decoded Text/Value payload allocations are admitted at the same actual constructor before reading large bytes or allocating nested containers. Exact slot/codec arrays, actual Row/Column Arc owners and typed representation changes account retiring replaced scratch after mutation. Independent layout covers all 3 codecs, including specialized→General typed columns, exact wire and one-short. The source ASCII pass used to estimate canonical backing is admitted before text inspection without increasing the old bound.
- #14/#17: independently re-encode native physical chunk bytes into a streaming SHA-256 sink instead of materializing a second whole serialized extent. Full body length checked; the old native published digest remains authoritative, and its verification still re-encodes actual decoded data. Isolated body-size oracle 307238 B and forged both sides.
- #17: Directory active, archived and published-relative generation capture pins the exact already-published owner and original namespace, then verifies immutable manifest/issuer/metadata outside writer lock. No highest-generation disk enumeration or active manifest payload read inside the pin. Native missing-file and rotation/GC proof, 3-profile original backups and physical exact next writer. Remaining closed-phase and supported service are not proven by a detached archive.

## Verification

PROCESS_GROUP_RSS_SAMPLED_PEAK плюс RLIMIT_DATA 4 GiB; shell/cloud без cgroup, это не строгая 4 GiB сертификация. Флаги cargo offline --locked check -j2 / test -j1 (CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256). Scope kernel-plan оставляет неизменные bodies воркеров/физических тестов, полная типизация проверяет оригинальную регистрацию.

```text
CHECK:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 45.64s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1756622848 ELAPSED=45.770s EXIT=0
PHYSICAL HARNESS:
    Finished `test` profile [unoptimized] target(s) in 2m 47s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1326/debug/build/kernel-plan/19f013edcb8034ce/out/kernel_plan-19f013edcb8034ce)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3282591744 ELAPSED=167.184s EXIT=0
UNIT/DOC:
    Finished `test` profile [unoptimized] target(s) in 1m 46s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.18s
test result: ok. 81 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.67s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 445 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 120.16s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 110 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.86s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1329459200 ELAPSED=247.995s EXIT=0
```

33 физических точных тестов, batch exit 0 (включая 72 прежних crash, 18 rolling, 18 hostile mixed, физический N4096 и 3/3 exact heavy revoke). Наблюдавшийся максимум держателя в 18 hostile Q/I/H: 7139948 ns, не доказательство задержки или отсутствия starvation. #16 не финальная: реальный rerun по закрытому коду ещё обязателен.

```text
START cont1224_epoch_group_storage_acceptance 2026-12-03T07:10:20Z names=1
tests::cont1224_epoch_group_storage_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.48s PROCESS_GROUP_RSS_SAMPLED_PEAK=62410752 ELAPSED=0.529s EXIT=0
START cont1224_epoch_group_lease_acceptance 2026-12-03T07:10:20Z names=1
tests::cont1224_epoch_group_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 1.84s PROCESS_GROUP_RSS_SAMPLED_PEAK=63188992 ELAPSED=1.895s EXIT=0
START cont1224_epoch_group_field_lease_acceptance 2026-12-03T07:10:22Z names=1
tests::cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 2.37s PROCESS_GROUP_RSS_SAMPLED_PEAK=63156224 ELAPSED=2.449s EXIT=0
START cont1224_epoch_group_suffix_acceptance 2026-12-03T07:10:25Z names=1
tests::cont1224_epoch_group_suffix_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.69s PROCESS_GROUP_RSS_SAMPLED_PEAK=61902848 ELAPSED=0.761s EXIT=0
START cont1273_mixed_query_history_rolling_writers_matrix 2026-12-03T07:10:25Z names=1
tests::cont1273_mixed_query_history_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 14.90s PROCESS_GROUP_RSS_SAMPLED_PEAK=78155776 ELAPSED=14.922s EXIT=0
START cont1237_group_off_turn_retry_matrix 2026-12-03T07:10:40Z names=1
tests::cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.20s PROCESS_GROUP_RSS_SAMPLED_PEAK=59912192 ELAPSED=0.228s EXIT=0
START cont1213_exact_group_retry_matrix 2026-12-03T07:10:41Z names=1
tests::cont1213_exact_group_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.19s PROCESS_GROUP_RSS_SAMPLED_PEAK=61804544 ELAPSED=0.227s EXIT=0
START cont1253_graph_successor_exact_admission 2026-12-03T07:10:41Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
START cont1263_initial_migration_class_formed_off_turn 2026-12-03T07:10:41Z names=1
tests::cont1263_initial_migration_class_formed_off_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 6.42s PROCESS_GROUP_RSS_SAMPLED_PEAK=69971968 ELAPSED=6.497s EXIT=0
START cont1267_pinned_retry_suffix_does_not_hold_writer_turn 2026-12-03T07:10:48Z names=1
tests::cont1267_pinned_retry_suffix_does_not_hold_writer_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 6.59s PROCESS_GROUP_RSS_SAMPLED_PEAK=74584064 ELAPSED=6.635s EXIT=0
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T07:10:54Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.50s PROCESS_GROUP_RSS_SAMPLED_PEAK=47947776 ELAPSED=0.529s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T07:10:55Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 136.79s PROCESS_GROUP_RSS_SAMPLED_PEAK=143179776 ELAPSED=136.872s EXIT=0
START cont1104_filter_query_positive_credit_all_profiles 2026-12-03T07:13:12Z names=1
tests::cont1104_filter_query_positive_credit_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 13.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=78835712 ELAPSED=13.054s EXIT=0
START cont1116_variable_pointwise_lease 2026-12-03T07:13:25Z names=1
tests::cont1116_variable_pointwise_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 2.12s PROCESS_GROUP_RSS_SAMPLED_PEAK=63631360 ELAPSED=2.196s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T07:13:27Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 8.23s PROCESS_GROUP_RSS_SAMPLED_PEAK=79724544 ELAPSED=8.253s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T07:13:35Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 8.07s PROCESS_GROUP_RSS_SAMPLED_PEAK=72916992 ELAPSED=8.126s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T07:13:44Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 8.08s PROCESS_GROUP_RSS_SAMPLED_PEAK=128278528 ELAPSED=8.161s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T07:13:52Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 12.16s PROCESS_GROUP_RSS_SAMPLED_PEAK=128004096 ELAPSED=12.200s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T07:14:04Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 7.70s PROCESS_GROUP_RSS_SAMPLED_PEAK=74866688 ELAPSED=7.774s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T07:14:12Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 2.18s PROCESS_GROUP_RSS_SAMPLED_PEAK=66613248 ELAPSED=2.191s EXIT=0
START cont1231_compound_rank_one_survivor_query 2026-12-03T07:14:14Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 40.98s PROCESS_GROUP_RSS_SAMPLED_PEAK=92930048 ELAPSED=41.025s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T07:14:55Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 39.86s PROCESS_GROUP_RSS_SAMPLED_PEAK=92512256 ELAPSED=39.885s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T07:15:35Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 47.90s PROCESS_GROUP_RSS_SAMPLED_PEAK=95981568 ELAPSED=47.940s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T07:16:23Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 568.51s PROCESS_GROUP_RSS_SAMPLED_PEAK=360361984 ELAPSED=568.550s EXIT=0
START cont1306_holder_diagnostic_never_allocates_during_a_turn 2026-12-03T07:25:52Z names=1
runtime_impl::cont1306_holder_diagnostic_never_allocates_during_a_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=524288 ELAPSED=0.081s EXIT=0
BATCH_EXIT=0

ADDITIONAL NATIVE REGRESSIONS:
START cont1048_migrate_after_relation_cut 2026-12-03T07:10:20Z names=1
tests::cont1048_migrate_after_relation_cut exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 3.39s PROCESS_GROUP_RSS_SAMPLED_PEAK=61788160 ELAPSED=3.404s EXIT=0
START cont1326_relative_archive_pins_old_authority 2026-12-03T07:10:23Z names=1
tests::cont1326_relative_archive_pins_old_authority_while_next_writer_commits exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 2.59s PROCESS_GROUP_RSS_SAMPLED_PEAK=62337024 ELAPSED=2.662s EXIT=0
START cont1323_open_fifo_holder_interleaves 2026-12-03T07:10:26Z names=1
runtime_impl::cont1323_open_fifo_holder_interleaves_at_most_once_per_head_ticket exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.077s EXIT=0
START cont1333_bootstrap_and_residual 2026-12-03T07:10:26Z names=1
runtime_impl::cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T07:10:26Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.55s PROCESS_GROUP_RSS_SAMPLED_PEAK=46948352 ELAPSED=0.625s EXIT=0
START cont1377_native_physical_cold_staging 2026-12-03T07:10:27Z names=1
rnd_cont62_chunk_authority::cont1377_native_physical_cold_staging_same_wire_and_one_short exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.06s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.078s EXIT=0
START cont1389_typed_column_observed_transition 2026-12-03T07:10:27Z names=1
rnd_cont62_chunk_authority::cont1389_typed_column_observed_transition_accounts_actual_native_layout exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.078s EXIT=0
START cont1096_rowlocal_32768_delta_cold_oracle 2026-12-03T07:10:27Z names=1
tests::cont1096_rowlocal_32768_delta_cold_oracle exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 6.57s PROCESS_GROUP_RSS_SAMPLED_PEAK=111296512 ELAPSED=6.644s EXIT=0
START cont1049_backup_retained 2026-12-03T07:10:34Z names=1
tests::cont1049_backup_retained_relation_archive_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 4.84s PROCESS_GROUP_RSS_SAMPLED_PEAK=60776448 ELAPSED=4.864s EXIT=0
BATCH_EXIT=0
```

```text
CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62410752 ELAPSED=0.529s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63188992 ELAPSED=1.895s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63156224 ELAPSED=2.449s EXIT=0
CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61902848 ELAPSED=0.761s EXIT=0
CONT1273_QIH_COHORT mode=1 staged=true writers=16 groups=32 stale=231 cohort_ms=386.330 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=1 groups=2 stale=0 cohort_ms=13.831 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=4 groups=8 stale=12 cohort_ms=56.636 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=16 groups=32 stale=228 cohort_ms=468.332 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=1 groups=2 stale=0 cohort_ms=11.535 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=4 groups=8 stale=12 cohort_ms=49.677 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=16 groups=32 stale=224 cohort_ms=377.754 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=78155776 ELAPSED=14.922s EXIT=0
test tests::cont1237_group_off_turn_retry_matrix ... CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=59912192 ELAPSED=0.228s EXIT=0
CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61804544 ELAPSED=0.227s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=568 retained_output=1872 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=5112 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=140328 stale_peak=140520 fresh_peak=140328 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=140328 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
CONT1263_OFFTURN_CLASS mode=0 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=1 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=2 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69971968 ELAPSED=6.497s EXIT=0
CONT1267_OFFTURN_SUFFIX mode=0 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=1 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=2 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=74584064 ELAPSED=6.635s EXIT=0
CONT1262_COLD_FIFO_ORACLE kind=RowStore rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=ValueColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=TypedColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=47947776 ELAPSED=0.529s EXIT=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=54511.271 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=34412.970 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=40961.472 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=143179776 ELAPSED=136.872s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=78835712 ELAPSED=13.054s EXIT=0
CONT1116_POINTWISE mode=0 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=1 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=2 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63631360 ELAPSED=2.196s EXIT=0
CONT1332_RUNTIME_POOLS mode=1 bootstrap=179264 residual=512 last_drop=0 PASS
CONT1311_BUILDING_B1_RESIDENT mode=1 bytes=512 pin_exact=true last_drop=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=272160 committed=136080 discarded_loser=true PASS
CONT1332_RUNTIME_POOLS mode=2 bootstrap=179264 residual=512 last_drop=0 PASS
CONT1311_BUILDING_B1_RESIDENT mode=2 bytes=512 pin_exact=true last_drop=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=79724544 ELAPSED=8.253s EXIT=0
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=409328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1311_PRESSURE_B1_RESIDENT mode=1 bytes=1536 pin_exact=true last_drop=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=409328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1311_PRESSURE_B1_RESIDENT mode=2 bytes=1536 pin_exact=true last_drop=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=72916992 ELAPSED=8.126s EXIT=0
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1236_integrated_migration_crash_matrix: 48 PASS markers
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=114 elapsed_ms=179.372 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=6.024 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=24.129 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=110 elapsed_ms=176.175 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=4.811 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=25.833 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=111 elapsed_ms=173.604 credit=(224, 3936, 8370640, 1041312) PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=74866688 ELAPSED=7.774s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=66613248 ELAPSED=2.191s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=92930048 ELAPSED=41.025s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=92512256 ELAPSED=39.885s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=95981568 ELAPSED=47.940s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=360361984 ELAPSED=568.550s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=524288 ELAPSED=0.081s EXIT=0
CONT1048_MIGRATION profile=1 inserted=0 PASS
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1048_MIGRATION profile=1 inserted=2 PASS
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1048_MIGRATION profile=2 inserted=0 PASS
CONT1048_REPEAT profile=2 inserted=2 PASS
CONT1048_MIGRATION profile=2 inserted=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61788160 ELAPSED=3.404s EXIT=0
CONT1326_RELATIVE_ARCHIVE profile=1 inserted=0 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1326_RELATIVE_ARCHIVE profile=1 inserted=2 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1326_RELATIVE_ARCHIVE profile=2 inserted=0 writer=true cold=true old_exact=true PASS
CONT1048_REPEAT profile=2 inserted=2 PASS
CONT1326_RELATIVE_ARCHIVE profile=2 inserted=2 writer=true cold=true old_exact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62337024 ELAPSED=2.662s EXIT=0
CONT1323_OPEN_FIFO queued=1 max_one_holder_per_head=true exact_ticket_order=true PASS
CONT1323_OPEN_FIFO queued=4 max_one_holder_per_head=true exact_ticket_order=true PASS
CONT1323_OPEN_FIFO queued=16 max_one_holder_per_head=true exact_ticket_order=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.077s EXIT=0
test runtime_impl::cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide ... CONT1333_RUNTIME_CLASSES bootstrap=16777216 residual=16777216 exact_overlap=true one_short_unchanged=true all_released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
test rnd_cont62_chunk_authority::cont1377_native_physical_cold_staging_same_wire_and_one_short ... CONT1377_PHYSICAL_STAGING codec=RowMajorV1 rows=66 peak=323698 retained_headers=323544 same_wire=true one_short=true PASS
CONT1377_PHYSICAL_STAGING codec=ColumnMajorV2 rows=66 peak=324082 retained_headers=323928 same_wire=true one_short=true PASS
CONT1377_PHYSICAL_STAGING codec=TypedColumnsV3 rows=66 peak=317986 retained_headers=317832 same_wire=true one_short=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.078s EXIT=0
test rnd_cont62_chunk_authority::cont1389_typed_column_observed_transition_accounts_actual_native_layout ... CONT1389_NATIVE_TYPED_COLUMN retired_specialized=768 final_resident=448 peak=1152 exact_owner=true one_short=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.078s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=111296512 ELAPSED=6.644s EXIT=0
CONT1048_REPEAT profile=1 inserted=2 PASS
CONT1049_IMMEDIATE_BACKUP profile=2 inserted=0 PASS
CONT1049_BACKUP profile=2 inserted=0 PASS independent archive, subsequent cut, cold reopen and source unchanged
CONT1048_REPEAT profile=2 inserted=0 PASS
CONT1049_IMMEDIATE_BACKUP profile=2 inserted=2 PASS
CONT1049_BACKUP profile=2 inserted=2 PASS independent archive, subsequent cut, cold reopen and source unchanged
CONT1048_REPEAT profile=2 inserted=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60776448 ELAPSED=4.864s EXIT=0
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

Candidate cut: 1401/1397 preferred, 1400/1394 fallback. The exact Rust source difference from the existing physical harness candidate 1394 is inside one omitted unit-test assertion: retain exact independent canonical compare measurement and account additionally for the two newly observed 300 KiB input-probe requests. All production bytes match; original scoped physical test bodies and logic were not modified. Typecheck and unit/doc were reproduced on exact bundled source 1400. Exact results at cut: 1397 1397: 23 exact passed, не принят на срезе; 1394 1394: 25 exact passed, batch EXIT=0. No late isolated code used as gate evidence.

## Remaining

- #14: остались неохваченные nested canonical и прочие payload owners, generic map mutation/rank/sort probes, неохваченные eager/contraction/limbs и реальный aggregate hot→cold resident/candidate/scratch contract. Сохранить admitted grammar, N4096, >2^64 и 31×300 KiB physical revoke.
- #17: conditional supported-service progress ещё не закрыт: оставшийся published-relative composed archive, transport и полный paved residual checkpoint/fairness bound. Не считать CFNA syscall count или scoped cohort matrix дедлайном. Не откладывать #16 после настоящего закрытия.
- No SQL routing/fallback, new grammar, cap raise or weaker guarantee.

Delta to prior ZIP: 15 files.
- crates/cfmd-allocator/src/payload.rs
- crates/kernel-durability/src/binary_codec.rs
- crates/kernel-durability/src/lib.rs
- crates/kernel-durability/src/store/metadata_storage.rs
- crates/kernel-durability/src/store/recovery.rs
- crates/kernel-durability/src/store/tests.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs
- crates/kernel-plan/src/native_storage/direct_physical_checkpoint_codec177.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/rel_eval.rs
- crates/kernel-query/src/rel_eval_group1216.rs
- crates/kernel-query/src/relation_state.rs
- crates/kernel-semantics/src/canonical_key.rs
- crates/kernel-transport/src/typed.rs
