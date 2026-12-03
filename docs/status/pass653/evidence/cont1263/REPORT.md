# CONT1263 T: жизненный цикл COW output, холодные callbacks, off-turn миграция

UTC 2026-12-03T04:09:33Z → 2026-12-03T04:29:33Z; фактический интервал 20:00. Изолированная подготовка частей шла параллельно с предыдущей физикой; в CONT1262 этих изменений не было. **ZDM 15/17, PASS653 6/7**, I strict 2/10, H scoped 5/10. Статус: проверены выбранные source-aware COW/cold и off-turn срезы (не закрывают #14/#17).

## #14: exactly retained output и независимый cold

- Два фактически используемых Output индекса (id/order) под наблюдаемым allocator-aware persistent COW в существующем preview/replay fund; не зеркало. Только изменённые пути несут новые backing charges, старые страницы живут до последнего graph pin, конфигурация allocator очищается без отсоединения живых страниц. Без signed fund сохраняются прежние локальные envelope/settlement. Hot output consistency сохраняет metered raw row equality R. Независимые 2-leaf oracle и старый integrated graph/prefix/debt oracle отдельно проверяют исходную страницу, alias, incremental new graph, one-short, возврат debt и последнего output pin. N4096 прежних стыков не уменьшен.
- Cold native eager Scan резервирует точный count × shallow descriptor + cell layout из pinned Physical/B1 row_count и typed width перед visit; расхождение числа либо ширины не принимается. Text payload не клонируется заново. Предыдущий Query root и сканирующие временные массивы снимаются из scoped ledger после потребления. Глобальный finite cold cap и proof совместимости hot→cold не заявлены.
- Cold pointwise сверка B1 placements использует те же проверенные predicate/projection coordinates, но сравнивает заимствованные source cells с независимым target row результатом без построчного projected Vec. Сравнение Text допускается отдельно по expected shape. Cold image FIFO и semantic check остаются независимыми; два прохода проверяют разные отношения между источником, результатом и образом. Filter/pointwise migration проходит свой физический entrance.
- Начальная отдельная Query suite A дала 422+4 PASS, но doctest E0463 (exit 1) при общей директории артефактов. В T полный повтор с отдельным Cargo target: ниже итоговое доказательство. Не выдавать A за check T.

## #17: точные immutable cut pins вместо тяжёлых статических операций под writer turn

- Initial admission classification перед FIFO. При сдвиге immutable source root старая private классификация выбрасывается вне FIFO и формируется заново в пределах bounded policy; повтор на том же вызове проверен. Перед каким-либо lease debit / reserve / staging recheck полного root/physical cut. Не proof starvation-free при неограниченном конкурирующем advance.
- Один causal frontier leaf pin, не клонирование BTreeSet под turn; source prerequisite version привязана к exact migration sealer, остаточный limit проверяется перед copy. Rejected pin сбрасывается до idempotency turn. Persistent oracle фиксирует отсутствие копирования payload 4096 элементов при pin, прежний лист читается после divergent edit.
- Retry suffix закрепляет существующий COW causal history плюс witness из до 256 scalar charge coordinates. Off-turn проверяется authoritative exact page один раз, с точной длиной, цепочкой ids и source/target. Публикация независимо перепроверяет source/B1/WAL authority. На fenced остатке writer всё ещё ждёт, даже когда payload больше не перечитывается под lane mutex. Controlled test: в unfenced retry writer реально публикует второй record между pin и validation; stale attempt не публикуется, следующая догоняет, exact cold на трёх профилях. Первый test candidate был не собран из-за i64/u64 в новом fixture; исправлен до T.
- Static PREPARE semantic registry/context/complement validation перенесена в staged descriptor. Final PREPARE всё равно валидирует точный live registry epoch, durable complement chain и прежнюю causal/WAL authority. Native publication/append/sync не обойдены.
- Добавлена связанная hostile Q/I/H матрица: по две синхронные волны 1/4/16 writers × Building/Staged × 3 backend, guarded mixed atomic groups, настоящая Filter/Union миграция + Join/Count материализация, exact scalar inverse/Γ history, покогортный credit и idempotent retry, no FIFO ticket loss, холод/компактификация. Максимум отмеченного migration holder 1157630 ns, закрытый lease max 1043648 ns. Это наблюдения интерфейса, не безусловный SLA, не все области FIFO и не предел I/O.

## Проверки T

Rust/Cargo 1.100.0. Full исходный typecheck --offline --locked -j2. Физические harness и unit/doc --offline --locked -j1, exact tests --test-threads=1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. Scope и сохранение crash children только во временной копии. Основной physical harness T и дополнительный Q/I/H harness собраны на байт-в-байт одинаковых production sources; дополнительный source изменяет только тестовый модуль, обе версии typecheck. 4 GiB RLIMIT_DATA и монитор RSS process group, cloud cgroup отсутствует; не сертификация cgroup.

```text
CHECK:
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 13s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2360274944 ELAPSED=73.780s EXIT=0
BUILD:
Finished `test` profile [unoptimized] target(s) in 3m 14s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1270/debug/build/kernel-plan/50a1c75443a51cee/out/kernel_plan-50a1c75443a51cee)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3148070912 ELAPSED=194.185s EXIT=0
QUERY/MODEL/SEMANTICS/PERSISTENT:
Finished `test` profile [unoptimized] target(s) in 1m 42s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.09s
test result: ok. 77 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.42s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 422 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 135.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 108 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.78s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1279156224 ELAPSED=259.282s EXIT=0
HOSTILE HARNESS:
Finished `test` profile [unoptimized] target(s) in 3m 28s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1273/debug/build/kernel-plan/50a1c75443a51cee/out/kernel_plan-50a1c75443a51cee)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3160748032 ELAPSED=208.378s EXIT=0
```

Физика T: 18 exact filters PASS, 0 FAIL, 0 отсутствующих. Основной batch exit 0, отдельно hostile batch exit 0. Heavy revoke 3/3 по маркерам, принимается только полный exit 0. Не отмечать незаконченные проверки PASS.

```text
START cont1253_graph_successor_exact_admission 2026-12-03T04:12:17Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.077s EXIT=0
START cont1263_initial_migration_class_formed_off_turn 2026-12-03T04:12:17Z names=1
tests::cont1263_initial_migration_class_formed_off_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 7.56s PROCESS_GROUP_RSS_SAMPLED_PEAK=68694016 ELAPSED=7.586s EXIT=0
START cont1267_pinned_retry_suffix_does_not_hold_writer_turn 2026-12-03T04:12:24Z names=1
tests::cont1267_pinned_retry_suffix_does_not_hold_writer_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 10.73s PROCESS_GROUP_RSS_SAMPLED_PEAK=72241152 ELAPSED=10.757s EXIT=0
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T04:12:35Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 0.64s PROCESS_GROUP_RSS_SAMPLED_PEAK=47919104 ELAPSED=0.685s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T04:12:36Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 136.57s PROCESS_GROUP_RSS_SAMPLED_PEAK=140054528 ELAPSED=136.632s EXIT=0
START cont1104_filter_query_positive_credit_all_profiles 2026-12-03T04:14:53Z names=1
tests::cont1104_filter_query_positive_credit_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 14.77s PROCESS_GROUP_RSS_SAMPLED_PEAK=76193792 ELAPSED=14.847s EXIT=0
START cont1116_variable_pointwise_lease 2026-12-03T04:15:08Z names=1
tests::cont1116_variable_pointwise_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 2.32s PROCESS_GROUP_RSS_SAMPLED_PEAK=60870656 ELAPSED=2.364s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T04:15:10Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 7.91s PROCESS_GROUP_RSS_SAMPLED_PEAK=77373440 ELAPSED=7.947s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T04:15:18Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 7.66s PROCESS_GROUP_RSS_SAMPLED_PEAK=70537216 ELAPSED=7.682s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T04:15:26Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 7.70s PROCESS_GROUP_RSS_SAMPLED_PEAK=121774080 ELAPSED=7.757s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T04:15:33Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 10.58s PROCESS_GROUP_RSS_SAMPLED_PEAK=123138048 ELAPSED=10.637s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T04:15:44Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 7.82s PROCESS_GROUP_RSS_SAMPLED_PEAK=72294400 ELAPSED=7.875s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T04:15:52Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 2.18s PROCESS_GROUP_RSS_SAMPLED_PEAK=64077824 ELAPSED=2.192s EXIT=0
START cont1231_compound_rank_one_survivor_query 2026-12-03T04:15:54Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 49.22s PROCESS_GROUP_RSS_SAMPLED_PEAK=90398720 ELAPSED=49.298s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T04:16:44Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 50.11s PROCESS_GROUP_RSS_SAMPLED_PEAK=89755648 ELAPSED=50.159s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T04:17:34Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 48.08s PROCESS_GROUP_RSS_SAMPLED_PEAK=92942336 ELAPSED=48.142s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T04:18:22Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 143 filtered out; finished in 507.42s PROCESS_GROUP_RSS_SAMPLED_PEAK=357908480 ELAPSED=507.528s EXIT=0
BATCH_EXIT=0

START cont1273_mixed_query_history_rolling_writers_matrix 2026-12-03T04:14:18Z names=1
tests::cont1273_mixed_query_history_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 142 filtered out; finished in 12.59s PROCESS_GROUP_RSS_SAMPLED_PEAK=74616832 ELAPSED=12.660s EXIT=0
BATCH_EXIT=0
```

```text
PROCESS_GROUP_RSS_SAMPLED_PEAK=76193792 ELAPSED=14.847s EXIT=0
CONT1116_POINTWISE mode=0 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=1 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=2 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60870656 ELAPSED=2.364s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=64077824 ELAPSED=2.192s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=90398720 ELAPSED=49.298s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89755648 ELAPSED=50.159s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=92942336 ELAPSED=48.142s EXIT=0
cont1236_integrated_migration_crash_matrix: 42 PASS markers
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1237_group_rolling_writers_matrix: 18 PASS markers
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=48503.418 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=36751.471 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=43649.427 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=140054528 ELAPSED=136.632s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=357908480 ELAPSED=507.528s EXIT=0
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=271952 committed=135976 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=636944 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=271952 committed=135976 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=636944 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=271952 committed=135976 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=636944 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=77373440 ELAPSED=7.947s EXIT=0
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=407720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=407720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=407720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=70537216 ELAPSED=7.682s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=216 retained_output=928 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=3112 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=140104 stale_peak=140296 fresh_peak=140104 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=140104 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.077s EXIT=0
CONT1262_COLD_FIFO_ORACLE kind=RowStore rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=ValueColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=TypedColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=47919104 ELAPSED=0.685s EXIT=0
CONT1263_OFFTURN_CLASS mode=0 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=1 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=2 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=68694016 ELAPSED=7.586s EXIT=0
CONT1267_OFFTURN_SUFFIX mode=0 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=1 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=2 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=72241152 ELAPSED=10.757s EXIT=0
CONT1273_QIH_COHORT mode=0 staged=false writers=1 groups=2 stale=0 cohort_ms=18.400 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=0 staged=false writers=4 groups=8 stale=12 cohort_ms=228.112 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=0 staged=false writers=16 groups=32 stale=217 cohort_ms=395.827 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=0 staged=true writers=1 groups=2 stale=0 cohort_ms=11.735 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=0 staged=true writers=4 groups=8 stale=12 cohort_ms=44.468 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=0 staged=true writers=16 groups=32 stale=213 cohort_ms=411.723 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=1 staged=false writers=1 groups=2 stale=0 cohort_ms=66.364 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=1 staged=false writers=4 groups=8 stale=12 cohort_ms=39.643 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=1 staged=false writers=16 groups=32 stale=210 cohort_ms=366.841 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=1 staged=true writers=1 groups=2 stale=0 cohort_ms=10.357 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=1 staged=true writers=4 groups=8 stale=12 cohort_ms=47.227 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=1 staged=true writers=16 groups=32 stale=219 cohort_ms=599.268 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=1 groups=2 stale=0 cohort_ms=7.985 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=4 groups=8 stale=12 cohort_ms=43.877 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=16 groups=32 stale=224 cohort_ms=399.634 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=1 groups=2 stale=0 cohort_ms=10.126 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=4 groups=8 stale=12 cohort_ms=47.631 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=16 groups=32 stale=212 cohort_ms=417.758 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=74616832 ELAPSED=12.660s EXIT=0
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352914 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14399296 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11791616 residual_message_peak=0
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352914 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14399296 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11791616 residual_message_peak=0
```

## Реальные остатки

- #14 OPEN: общий source-aware finite cap для всех resident/transient/overlap/Global owners; оставшаяся canonical key heap, typed predicates и actual comparison/ordering/B-tree work; eager/intermediate/callback ресурсы, общий hot→cold proof. Scoped native Scan / pointwise verification, в отличие от fixed signed scratch, не верхняя граница всей независимой recovery.
- #17 OPEN: archive read + transport, оставшаяся causal PREPARE/COMMIT проверка, fenced residual encode/seal/native append/sync conditional service, retry live authority и задержки destruction. Новая full Q/I/H cohort матрица не превращает измерение в доказательство отсутствия starvation или абсолютный wall bound.
- #16: scoped 72-case PASS, но только финальная перепроверка после закрытия #14/#17 завершает обязательство. Остальные первоначальные критерии без изменений. No new grammar, no fallback/SQL, no compatibility or higher caps.

Changed source: 14, complete verified input hashes: 5302.
- crates/kernel-durability/src/store/prepare_validation.rs
- crates/kernel-durability/src/store/transition.rs
- crates/kernel-persistent/src/lib.rs
- crates/kernel-persistent/src/ordered.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/cont1168_relation_group.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/differential_program/tree_group1216.rs
- crates/kernel-query/src/linear_island.rs
- crates/kernel-query/src/rel_eval.rs
- crates/kernel-transport/src/typed.rs
