# CONT1259 B: время жизни счётчиков исходных отношений

Фактический цикл: 2026-12-03T02:49:33Z → 2026-12-03T03:09:33Z UTC, 20:00. Статус: кандидат B ещё не сертифицирован: есть незавершённые проверки. **ZDM 15/17, PASS653 6/7**, I strict 2/10, H scoped 5/10. Ни один gate не повышен.

## Что изменилось

- `NonlinearAdmission1107.counts`, пин превью, подготовленный successor и ACK переведены на существующий allocator-aware persistent map. Запись берёт backing fund текущего превью. После retirement high-water token освобождает только свободный остаток; страницы и route backing, которые реально остались в пине, учитываются до последнего владельца. Старый root проверяется ровно по прежней exact-cut идентичности. Нет второго count index, нового формата или обходного пути.
- Bootstrap фиксирует точный count по immutable physical source для каждого действительно востребованного relation один раз; алиасы читают тот же count. Отдельная начальная граница: число source-schema relations × проверенный insert envelope для такого максимума + layout fund. Это источник-зависимая граница запрашиваемых layouts, **не** фиксированный лимит 16 MiB для resident baseline. Сумма source rows на Query сохраняет прежний порог. Bootstrap не дублирует карту counts по Query.
- Signed preview сохраняет exact Create/Delete/Update и upper = predecessor + creates (удаления не дают преждевременной скидки), включая повторные алиасы и Graph transfer. Временный sparse overlay по-прежнему освобождается. Count allocator конфигурация не удерживает пустой fund: сами страницы/route allocations владеют им. Буфер общего preview high-water и existing physical потолки не подняты.
- Независимая BTreeMap считает исходный и обновлённый count, отдельно проверяет stale pinned predecessor и alias верхнюю оценку; тест в один лист независимо вычисляет размер successor из его единственной страницы и метаданных fund, pin/drop до нуля. Реальные lease tests используют публичный миграционный путь с холодным reopen, там, где конкретный тест это проверяет.

## Проверки (только финальный кандидат B)

Rust 1.100.0. Полный `cargo check --offline --locked -j2 -p kernel-plan --tests -p cfmd-runtime -p kernel-query -p kernel-persistent --features kernel-plan/allocation-probe`; scope build `cargo test --offline --locked -j1 -p kernel-plan --lib --no-run --features allocation-probe`; каждый физический тест через built harness с `--exact --test-threads=1`. Scope менял только регистрации тестов в отдельном временном дереве; оригинальный полный harness в ZIP не режется. `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_TEST_DEBUG=0`, `CARGO_PROFILE_TEST_CODEGEN_UNITS=256`. Cloud cgroup filesystem не доступна. Использованы RLIMIT_DATA 4 GiB для каждого процесса и монитор суммарного RSS группы (75 ms sampling); это не подтверждает строгий cgroup лимит 4 GiB. Исходная попытка GNU time дала exit 127 (отсутствует бинарник), после чего команды повторены с монитором.

```text
CHECK:
Finished `dev` profile [unoptimized + debuginfo] target(s) in 33.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2353852416 ELAPSED=33.869s EXIT=0
BUILD:
Finished `test` profile [unoptimized] target(s) in 2m 36s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target-b/debug/build/kernel-plan/50a1c75443a51cee/out/kernel_plan-50a1c75443a51cee)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3147751424 ELAPSED=156.236s EXIT=0
```

Долгий physical revoke: 2/3 профилей напечатали собственный PASS на момент среза; фильтр целиком считается пройденным только при exit 0.

Фильтры B: 24 PASS; 0 failures; итоговый exit: not finished; выбранные незавершённые: cont1251_building_exact_physical_revoke. A использовался только для ранней разработки, отчёт B не включает A в успешные доказательства. Первый scoped A ошибочно не зарегистрировал внешние child workers, поэтому ранние crash runs A не подтверждают продуктовую гарантию; B сохраняет child worker registration.

```text
START cont1259_source_counts_retained_exact_layout 2026-12-03T03:00:10Z names=1
runtime_impl::cont1259_source_counts_retained_exact_layout exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1255_source_counts_sparse_alias_admission 2026-12-03T03:00:10Z names=1
runtime_impl::cont1255_source_counts_sparse_alias_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.02s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T03:00:10Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.39s PROCESS_GROUP_RSS_SAMPLED_PEAK=76398592 ELAPSED=7.450s EXIT=0
START cont1251_building_group_first 2026-12-03T03:00:18Z names=1
tests::cont1251_building_group_first exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 6.84s PROCESS_GROUP_RSS_SAMPLED_PEAK=69787648 ELAPSED=6.886s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T03:00:25Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 6.59s PROCESS_GROUP_RSS_SAMPLED_PEAK=69681152 ELAPSED=6.642s EXIT=0
START cont1254_stale_replay_after_refund_matrix 2026-12-03T03:00:31Z names=1
tests::cont1254_stale_replay_after_refund_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 8.61s PROCESS_GROUP_RSS_SAMPLED_PEAK=69324800 ELAPSED=8.686s EXIT=0
START cont1255_park_releases_preview_before_wait 2026-12-03T03:00:40Z names=1
runtime_impl::cont1255_park_releases_preview_before_wait exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-03T03:00:40Z names=1
tests::cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.57s PROCESS_GROUP_RSS_SAMPLED_PEAK=60534784 ELAPSED=1.590s EXIT=0
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-03T03:00:42Z names=1
tests::cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.45s PROCESS_GROUP_RSS_SAMPLED_PEAK=61612032 ELAPSED=7.460s EXIT=0
START cont1115_guarded_recursive_query_lease 2026-12-03T03:00:49Z names=1
tests::cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.44s PROCESS_GROUP_RSS_SAMPLED_PEAK=60293120 ELAPSED=0.454s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T03:00:50Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 6.08s PROCESS_GROUP_RSS_SAMPLED_PEAK=120446976 ELAPSED=6.102s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T03:00:56Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 8.76s PROCESS_GROUP_RSS_SAMPLED_PEAK=121266176 ELAPSED=8.825s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T03:01:05Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 6.02s PROCESS_GROUP_RSS_SAMPLED_PEAK=72187904 ELAPSED=6.049s EXIT=0
START cont1126_join_passthrough_migration 2026-12-03T03:01:11Z names=1
tests::cont1126_join_passthrough_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.58s PROCESS_GROUP_RSS_SAMPLED_PEAK=61829120 ELAPSED=1.583s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T03:01:13Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.52s PROCESS_GROUP_RSS_SAMPLED_PEAK=63819776 ELAPSED=1.583s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T03:01:14Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 124.94s PROCESS_GROUP_RSS_SAMPLED_PEAK=142749696 ELAPSED=124.957s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T03:03:19Z names=1

START cont1231_compound_rank_one_survivor_query 2026-12-03T03:04:04Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 39.28s PROCESS_GROUP_RSS_SAMPLED_PEAK=89538560 ELAPSED=39.290s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T03:04:43Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 64.77s PROCESS_GROUP_RSS_SAMPLED_PEAK=89554944 ELAPSED=64.813s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T03:05:48Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 46.20s PROCESS_GROUP_RSS_SAMPLED_PEAK=91942912 ELAPSED=46.250s EXIT=0
START cont1232_nonidentical_query_forest_rolling 2026-12-03T03:06:35Z names=1
tests::cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 39.14s PROCESS_GROUP_RSS_SAMPLED_PEAK=89092096 ELAPSED=39.199s EXIT=0
START cont1231_aggregate_query_forest_budget 2026-12-03T03:07:14Z names=1
tests::cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.70s PROCESS_GROUP_RSS_SAMPLED_PEAK=88981504 ELAPSED=1.781s EXIT=0
START cont1234_payload_lease_history 2026-12-03T03:07:16Z names=1
tests::cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 2.98s PROCESS_GROUP_RSS_SAMPLED_PEAK=61624320 ELAPSED=3.021s EXIT=0
BATCH_EXIT=0

START cont1253_graph_successor_exact_admission 2026-12-03T03:07:08Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=11563008 ELAPSED=0.079s EXIT=0
START cont1254_replay_page_boundaries_and_retirement 2026-12-03T03:07:08Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1254_replay_page_boundaries_and_retirement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=143360 ELAPSED=0.078s EXIT=0
BATCH_EXIT=0
```

```text
PROCESS_GROUP_RSS_SAMPLED_PEAK=60534784 ELAPSED=1.590s EXIT=0
CONT1115_RECURSIVE_QUERY mode=0 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=1 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=2 guarded_list_distinct_union finite_exact cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60293120 ELAPSED=0.454s EXIT=0
CONT1117_LIVE_QUERY mode=2 kind=5 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=11 stable_postings cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61612032 ELAPSED=7.460s EXIT=0
CONT1126_DIRECT_JOIN mode=0 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=0 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=1 staged=true passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=false passthrough=true two_queries retry=2 cold=2 PASS
CONT1126_DIRECT_JOIN mode=2 staged=true passthrough=true two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61829120 ELAPSED=1.583s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63819776 ELAPSED=1.583s EXIT=0
CONT1231_AGGREGATE_FOREST distinct_roots=65 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=88981504 ELAPSED=1.781s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89538560 ELAPSED=39.290s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89554944 ELAPSED=64.813s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89092096 ELAPSED=39.199s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=91942912 ELAPSED=46.250s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=61624320 ELAPSED=3.021s EXIT=0
cont1236_integrated_migration_crash_matrix: 42 PASS markers
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1237_group_rolling_writers_matrix: 18 PASS markers
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=52809.516 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=30123.329 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=35361.267 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=142749696 ELAPSED=124.957s EXIT=0
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=268256 committed=134128 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=639016 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=268256 committed=134128 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=639016 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=268256 committed=134128 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=639016 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=76398592 ELAPSED=7.450s EXIT=0
CONT1251_GROUP_FIRST mode=0 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 504952, 2496) PASS
CONT1251_GROUP_FIRST mode=1 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 504952, 2496) PASS
CONT1251_GROUP_FIRST mode=2 builds=1 rejected_prefix=true exact_before_stage=true whole_retry=true cold_compact=true covered=(true, 504952, 2496) PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69787648 ELAPSED=6.886s EXIT=0
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=406328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=406328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=406328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69681152 ELAPSED=6.642s EXIT=0
CONT1258_DEBT_PIN independently_counted=984 last_owner_released=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=1536 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=139944 stale_peak=140136 fresh_peak=139944 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=139944 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=11563008 ELAPSED=0.079s EXIT=0
CONT1254_REPLAY_PAGES records=256 retired=128+128 total=5589080 prefix=2682136 retained=1376 private_binding=true pinned_refund=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=143360 ELAPSED=0.078s EXIT=0
CONT1254_REFUND_STALE mode=0 pinned_bytes=16777216 live_bytes=125080 retained_backing=1368 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=0 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=1 pinned_bytes=16777216 live_bytes=125080 retained_backing=1368 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=1 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=2 pinned_bytes=16777216 live_bytes=125080 retained_backing=1368 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=2 exact_rows=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69324800 ELAPSED=8.686s EXIT=0
CONT1255_PARK_RELEASE reserved_before=4096 reserved_parked=0 ticket_preserved=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
test runtime_impl::cont1255_source_counts_sparse_alias_admission ... CONT1259_COUNTS relations=4096 affected=1 aliases=4 peak=14304 retained=1312 visits=11 join_work=344 exact=true one_short=true underflow=true pinned=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
test runtime_impl::cont1259_source_counts_retained_exact_layout ... CONT1259_COUNTS_EXACT peak=5336 baseline=296 successor=296 isolated=true last_release=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
```

## Границы

- #14 открыт: retained graph/row/canonical/output owners и разделённые source/resident vs hot/transient vs concurrent ceilings не сведены в единый контракт. Не учтены все actual repeated semantic compares, normalization and validation work. Cold recovery сохраняет независимую реализацию, но общая конечная source/plan/output-aware граница и совместимость hot→cold не доказаны. Не переносить фиксированные 16 MiB на весь resident/cold. Scope requested layout, не RSS, не cap для полного owner graph.
- #17 открыт: initial/final turn, epoch archive/transport, residual encoding/encrypt, native append/sync conditional service, exact authority/retry and destructor placement, hostile Q/I/H writer progress. Baseline count formation всё ещё часть существующей initial lease setup; не заявлена hard turn bound.
- #16 остаётся исторически закрытым оригинальным сценарием и требует финального повторения после полного #14/#17. Scoped regression текущего кандидата этого требования не заменяет.

Изменено исходников: 3; Manifest просканирован: 5294 входных файлов.
- `crates/kernel-plan/src/runtime_impl/durable/admission1090.rs`
- `crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
