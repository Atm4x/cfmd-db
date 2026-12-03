# CONT1265 1290: retained lifetime, detached native authority и conditional IO

UTC 2026-12-03T04:49:33Z → 2026-12-03T05:09:33Z. Elapsed 20:00. **Scoped verified. ZDM 15/17, PASS653 6/7. #14, #17 OPEN, #16 final pending.** Не все пробные изменения вошли в выбранный исходник.

## Production cut

- #14: реальная COW-таблица существующих query State и новые Arc State-узлы наблюдаются общим backing fund; отдельная точная проверка output leaves, state и row при последнем владельце.
- #14: placement COW pages пользуются тем же счётом фактического backing. #17: Arc retained semantic epoch, exact Arc CFNA COMMIT receipt binding, старый cold независимый decoder; exact migration retry сравнивается по завершённой pinned записи после освобождения turn. Final binding остаётся под прежней властью.
- #14: generic cold projection резервирует сам source-shaped outer/cell arrays и Set roster, включая совместное время жизни исходного и целевого владельца. Primitive Text Eq/ASCII order/tie проверяют точное запрошенное число байтов до сравнения без фальшивых аллокаций. Это отдельные размеры/счётчики, не общий budget всех операций.
- #17: superseded ordinary query/source-count/replay ACK owners покидают writer turn до финального Drop; pool не освобождается до смерти последнего владельца.
- #17: фактически инструментированы успешные reserve/reference/commit writes, extension geometry и все payload writes последнего residual CFNA. Условная формула одного успешного native tail: 9 + ceil(stored_extent/64 KiB) вызовов write_all, 4 sync_data, 1 sync_all, 1 set_len. Резервный fsync до выставления отверстия и fsync геометрии сохранены. Повторные attempts, внешняя freshness/transport, kernel latency, device flush и bounded wait не доказывались.

## Verification

PROCESS_GROUP_RSS_SAMPLED_PEAK плюс RLIMIT_DATA 4 GiB; shell/cloud без cgroup, это не строгая 4 GiB сертификация. Флаги cargo offline --locked check -j2 / test -j1 (CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256). Scope kernel-plan оставляет неизменные bodies воркеров/физических тестов, полная типизация проверяет оригинальную регистрацию.

```text
CHECK:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1902481408 ELAPSED=47.971s EXIT=0
PHYSICAL HARNESS:
    Finished `test` profile [unoptimized] target(s) in 2m 47s
  Executable unittests src/lib.rs (../target1290/debug/build/kernel-plan/19f013edcb8034ce/out/kernel_plan-19f013edcb8034ce)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3119017984 ELAPSED=168.030s EXIT=0
UNIT/DOC:
    Finished `test` profile [unoptimized] target(s) in 1m 52s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.40s
test result: ok. 78 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.41s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 424 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 53.79s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 109 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.55s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1285484544 ELAPSED=176.724s EXIT=0
```

24 физических точных тестов, основной batch exit 1 из-за 2 отсутствующих регистраций; изолированный повтор этих двух без изменения source exit 0; все запущенные tests exit 0 (включая 72 прежних crash, 18 rolling, 18 hostile mixed, физический N4096 и 3/3 exact heavy revoke). Наблюдавшийся максимум держателя в 18 hostile Q/I/H: 4250687 ns, не доказательство задержки или отсутствия starvation. #16 не финальная: реальный rerun по закрытому коду ещё обязателен.

```text
START cont1224_epoch_group_storage_acceptance 2026-12-03T04:52:25Z names=1
tests::cont1224_epoch_group_storage_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 1.35s PROCESS_GROUP_RSS_SAMPLED_PEAK=59785216 ELAPSED=1.403s EXIT=0
START cont1224_epoch_group_lease_acceptance 2026-12-03T04:52:26Z names=1
tests::cont1224_epoch_group_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 2.64s PROCESS_GROUP_RSS_SAMPLED_PEAK=60706816 ELAPSED=2.657s EXIT=0
START cont1224_epoch_group_field_lease_acceptance 2026-12-03T04:52:29Z names=1
tests::cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 3.10s PROCESS_GROUP_RSS_SAMPLED_PEAK=60948480 ELAPSED=3.168s EXIT=0
START cont1224_epoch_group_suffix_acceptance 2026-12-03T04:52:32Z names=1
tests::cont1224_epoch_group_suffix_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 0.46s PROCESS_GROUP_RSS_SAMPLED_PEAK=59228160 ELAPSED=0.534s EXIT=0
START cont1273_mixed_query_history_rolling_writers_matrix 2026-12-03T04:52:33Z names=1
tests::cont1273_mixed_query_history_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 18.19s PROCESS_GROUP_RSS_SAMPLED_PEAK=75116544 ELAPSED=18.258s EXIT=0
START cont1237_group_off_turn_retry_matrix 2026-12-03T04:52:51Z names=1
tests::cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 0.18s PROCESS_GROUP_RSS_SAMPLED_PEAK=58560512 ELAPSED=0.230s EXIT=0
START cont1213_exact_group_retry_matrix 2026-12-03T04:52:52Z names=1
tests::cont1213_exact_group_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 0.17s PROCESS_GROUP_RSS_SAMPLED_PEAK=59686912 ELAPSED=0.232s EXIT=0
START cont1253_graph_successor_exact_admission 2026-12-03T04:52:52Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.077s EXIT=0
START cont1263_initial_migration_class_formed_off_turn 2026-12-03T04:52:52Z names=1
tests::cont1263_initial_migration_class_formed_off_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 8.12s PROCESS_GROUP_RSS_SAMPLED_PEAK=68935680 ELAPSED=8.145s EXIT=0
START cont1267_pinned_retry_suffix_does_not_hold_writer_turn 2026-12-03T04:53:00Z names=1
tests::cont1267_pinned_retry_suffix_does_not_hold_writer_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 8.04s PROCESS_GROUP_RSS_SAMPLED_PEAK=72540160 ELAPSED=8.121s EXIT=0
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T04:53:08Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 0.60s PROCESS_GROUP_RSS_SAMPLED_PEAK=47218688 ELAPSED=0.686s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T04:53:09Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 170.90s PROCESS_GROUP_RSS_SAMPLED_PEAK=140804096 ELAPSED=170.914s EXIT=0
START cont1104_filter_query_positive_credit_all_profiles 2026-12-03T04:56:00Z names=0
cont1104_filter_query_positive_credit_all_profiles MISSING
START cont1116_variable_pointwise_lease 2026-12-03T04:56:00Z names=0
cont1116_variable_pointwise_lease MISSING
START cont1251_building_exact_single_flight_matrix 2026-12-03T04:56:00Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 9.10s PROCESS_GROUP_RSS_SAMPLED_PEAK=77537280 ELAPSED=9.145s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T04:56:09Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 7.85s PROCESS_GROUP_RSS_SAMPLED_PEAK=70701056 ELAPSED=7.933s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T04:56:17Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 5.25s PROCESS_GROUP_RSS_SAMPLED_PEAK=122953728 ELAPSED=5.328s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T04:56:23Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 7.99s PROCESS_GROUP_RSS_SAMPLED_PEAK=123568128 ELAPSED=8.003s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T04:56:31Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 7.41s PROCESS_GROUP_RSS_SAMPLED_PEAK=72347648 ELAPSED=7.441s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T04:56:38Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 2.35s PROCESS_GROUP_RSS_SAMPLED_PEAK=64049152 ELAPSED=2.414s EXIT=0
START cont1231_compound_rank_one_survivor_query 2026-12-03T04:56:41Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 46.39s PROCESS_GROUP_RSS_SAMPLED_PEAK=90468352 ELAPSED=46.443s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T04:57:27Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 48.79s PROCESS_GROUP_RSS_SAMPLED_PEAK=90390528 ELAPSED=48.842s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T04:58:16Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 49.40s PROCESS_GROUP_RSS_SAMPLED_PEAK=92979200 ELAPSED=49.448s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T04:59:06Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 152 filtered out; finished in 584.04s PROCESS_GROUP_RSS_SAMPLED_PEAK=348803072 ELAPSED=584.115s EXIT=0
BATCH_EXIT=1

SUPPLEMENTARY EXACT SCOPE:
START cont1104_filter_query_positive_credit_all_profiles 2026-12-03T05:06:58Z names=1
tests::cont1104_filter_query_positive_credit_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 23.86s PROCESS_GROUP_RSS_SAMPLED_PEAK=76398592 ELAPSED=23.941s EXIT=0
START cont1116_variable_pointwise_lease 2026-12-03T05:07:22Z names=1
tests::cont1116_variable_pointwise_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 4.27s PROCESS_GROUP_RSS_SAMPLED_PEAK=61374464 ELAPSED=4.280s EXIT=0
BATCH_EXIT=0
```

```text
CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=59785216 ELAPSED=1.403s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60706816 ELAPSED=2.657s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60948480 ELAPSED=3.168s EXIT=0
CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=59228160 ELAPSED=0.534s EXIT=0
CONT1273_QIH_COHORT mode=1 staged=true writers=16 groups=32 stale=224 cohort_ms=968.623 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=1 groups=2 stale=0 cohort_ms=21.560 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=4 groups=8 stale=11 cohort_ms=68.959 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=16 groups=32 stale=214 cohort_ms=563.087 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=1 groups=2 stale=0 cohort_ms=9.012 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=4 groups=8 stale=11 cohort_ms=58.954 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=16 groups=32 stale=221 cohort_ms=687.593 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=75116544 ELAPSED=18.258s EXIT=0
test tests::cont1237_group_off_turn_retry_matrix ... CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=58560512 ELAPSED=0.230s EXIT=0
CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=59686912 ELAPSED=0.232s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=216 retained_output=1872 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=4056 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=140264 stale_peak=140456 fresh_peak=140264 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=140264 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.077s EXIT=0
CONT1263_OFFTURN_CLASS mode=0 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=1 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=2 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=68935680 ELAPSED=8.145s EXIT=0
CONT1267_OFFTURN_SUFFIX mode=0 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=1 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=2 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=72540160 ELAPSED=8.121s EXIT=0
CONT1262_COLD_FIFO_ORACLE kind=RowStore rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=ValueColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=TypedColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=47218688 ELAPSED=0.686s EXIT=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=72944.881 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=44685.124 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=43798.567 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=140804096 ELAPSED=170.914s EXIT=0
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=272096 committed=136048 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=638696 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=272096 committed=136048 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=638696 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=272096 committed=136048 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=638696 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=77537280 ELAPSED=9.145s EXIT=0
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=408944 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=408944 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=408944 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=70701056 ELAPSED=7.933s EXIT=0
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1236_integrated_migration_crash_matrix: 42 PASS markers
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=114 elapsed_ms=233.577 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=4.816 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=5 elapsed_ms=25.933 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=112 elapsed_ms=221.371 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=5.151 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=28.462 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=109 elapsed_ms=235.848 credit=(224, 3936, 8370640, 1041312) PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=72347648 ELAPSED=7.441s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=64049152 ELAPSED=2.414s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=90468352 ELAPSED=46.443s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=90390528 ELAPSED=48.842s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=92979200 ELAPSED=49.448s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=348803072 ELAPSED=584.115s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=76398592 ELAPSED=23.941s EXIT=0
CONT1116_POINTWISE mode=0 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=1 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=2 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61374464 ELAPSED=4.280s EXIT=0
1282 baseline: State graph backing exact scoped
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 443 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.078s EXIT=0
1284 same CFNA live COMMIT source, module suite
CONT1153_CARRY profile=0 seeded=true PASS
CONT1153_CARRY profile=1 seeded=false PASS
CONT1153_CARRY profile=1 seeded=true PASS
CONT1153_CARRY profile=2 seeded=false PASS
CONT1153_CARRY profile=2 seeded=true PASS
CONT1155 scratch budget profile=1 count_bound=true reservations=64 bytes=517365 PASS
CONT1155 scratch budget profile=2 count_bound=false reservations=1 bytes=268443369 PASS
CONT1155 scratch budget profile=2 count_bound=true reservations=64 bytes=513047 PASS
CONT1238_LARGE_WAL profile=1 bytes=1327645 seal_ns=524209087 append_ns=552029 PASS
CONT1238_LARGE_WAL profile=2 bytes=1327679 seal_ns=780736851 append_ns=483653 PASS
CONT1238_GROUP_WAL profile=1 bytes=593 stale=true foreign=true cold=true PASS
CONT1238_GROUP_WAL profile=2 bytes=627 stale=true foreign=true cold=true PASS
CONT1284_NATIVE_COMMIT mode=1 shared_receipt=true reject_no_wal_change=true cold_independent=true PASS
CONT1284_NATIVE_COMMIT mode=2 shared_receipt=true reject_no_wal_change=true cold_independent=true PASS
test result: ok. 32 passed; 0 failed; 1 ignored; 0 measured; 693 filtered out; finished in 13.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1645649920 ELAPSED=57.383s EXIT=0
1289 primitive predicate typed text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 444 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35663872 ELAPSED=0.153s EXIT=0
1289 cold projection source-backing
CONT1265_COLD_SCAN layout=144 exact=true one_short_before_visit=true source_text=307200 shared=true lying_counts_rejected=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 444 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1253376 ELAPSED=0.077s EXIT=0
1290 same CFNA residual IO source, three profiles
CONT1290_RESIDUAL_CFNA_IO profile=0 extent=67122 writes=11 bytes=67381 sync_data=4 sync_all=1 extend=1 PASS
CONT1290_RESIDUAL_CFNA_IO profile=1 extent=67122 writes=11 bytes=67381 sync_data=4 sync_all=1 extend=1 PASS
CONT1290_RESIDUAL_CFNA_IO profile=2 extent=67156 writes=11 bytes=67517 sync_data=4 sync_all=1 extend=1 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 725 filtered out; finished in 2.28s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1633005568 ELAPSED=122.040s EXIT=0
```

Состояние других изолированных вариантов на отметке: 1289: 24 exact passed, batch EXIT=0; 1291: 10 exact passed, batch EXIT=0; 1294: 23 exact passed, не принят на срезе. Отдельные прямые scoped эксперименты не подменяют эту матрицу; evidence сборочных ошибок и повторов есть в локальных логах, исходный ZIP их не содержит.

## Remaining

- #14: остались retained Order/canonical/прочие payload owner, generic map mutation/rank/sort probes, неохваченные eager/contraction/limbs и реальный aggregate hot→cold resident/candidate/scratch contract. Сохранить admitted grammar, N4096, >2^64 и 31×300 KiB physical revoke.
- #17: conditional supported-service progress ещё не закрыт: remaining composed/portable-in-memory archive, transport и полный paved residual checkpoint/fairness bound. Не считать CFNA syscall count или scoped cohort matrix дедлайном. Не откладывать #16 после настоящего закрытия.
- No SQL routing/fallback, new grammar, cap raise or weaker guarantee.

Delta to prior ZIP: 18 files.
- crates/kernel-durability/src/native_causal_journal.rs
- crates/kernel-durability/src/store/commit_authority.rs
- crates/kernel-durability/src/store/publication_io_h0009.rs
- crates/kernel-durability/src/store/transition.rs
- crates/kernel-durability/src/wal/runtime.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/runtime_impl/bundle/history_index.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/durable/runtime_open.rs
- crates/kernel-plan/src/runtime_impl/durable/schema_walker.rs
- crates/kernel-plan/src/runtime_impl/owner_types.rs
- crates/kernel-plan/src/runtime_impl/types.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/differential_program/tree_group1216.rs
- crates/kernel-query/src/rel_eval.rs
- crates/kernel-semantics/src/equivalence.rs
- crates/kernel-semantics/src/ordering.rs
