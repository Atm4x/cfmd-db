# CONT1262 R: сравнение raw строк и независимый cold FIFO

UTC 2026-12-03T03:49:33Z → 2026-12-03T04:09:33Z, фактический интервал 20:00. Изолированная подготовка R велась в предыдущем интервале и не входила в архив CONT1261. **ZDM 15/17, PASS653 6/7**, I strict 2/10, H scoped 5/10. Статус: проверен выбранный raw/cold source-aware срез (не закрывает #14/#17).

## Production и проверенная граница

- Один raw Value comparator служит обычному Eq и явному допуску пар Value/потенциально прочитанных Text bytes. Равный shared owner не перечитывается; различные длины не приводят к сравнению текстового содержимого. Бюджет на Text проверяется перед сравнением обеих строк. Это conservative requested read bound, не heap bytes и не подсчёт инструкций. Source-bound Scan before-row и output change checks используют этот вход. Legacy structural work и скретч не увеличены: raw pair visits имеют отдельно проверяемую границу от ожидаемой Value shape; signed raw Text cap отдельный (численно тот же 16 MiB, но не часть physical or scratch credits).
- Attempt A показал underflow на глобальном allocation probe в параллельной unit suite и нарушил прежний structural budget oracle (18 > 10) при смешении raw pair events со старым graph work. В R raw pair visits учитываются отдельно; полные unit повторены последовательно. Не использовать неудачный A как доказательство R.
- В cold recovery для Query один independently-evaluated target row vector. Вместо второго материала из physical native image существующий borrowed physical FIFO проверяет каждую raw cell в исходном физическом порядке. Предусловия live count/shape/frontier и exact placement сохранены. B1 строится из сверенных независимых expected rows; native row payload не дублируется. Локации занимают один заранее зарезервированный вектор пары handles/ids. Без нового формата и без альтернативного publisher. Независимый cold raw compare ограничен ожидаемой формой каждого результата, не фиксированным signed cap.
- Новый негативный оракул строит корректно переоформленные/as-checksummed неверные образы. RowStore, ValueColumnar и TypedColumnar: правильный cold output, неверный payload, неверный FIFO с отличимыми строками и неверный frontier. Не обещать отличимость forged reorder идентичных byte rows сверх прежней durable placement authority. Signed oracle: две раздельные Text backing по 300 KiB, точный request 614400 B, one-short не читает payload, shared input ноль, stale mismatch оставляет pinned graph.

## Проверки R

Rust 1.100.0. Full --offline --locked -j2 typecheck, Query/Model/Semantics и scoped physical build --offline --locked -j1, физические тесты собранного harness --exact --test-threads=1. Scope менялся только во временной копии, включая сохранение дочерних crash-workers. CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и монитор RSS группы; cloud cgroup не доступна. Это не сертификат cgroup.

```text
CHECK:
Finished `dev` profile [unoptimized + debuginfo] target(s) in 50.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2354216960 ELAPSED=50.560s EXIT=0
BUILD:
Finished `test` profile [unoptimized] target(s) in 2m 22s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1262/debug/build/kernel-plan/50a1c75443a51cee/out/kernel_plan-50a1c75443a51cee)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3153788928 ELAPSED=142.557s EXIT=0
QUERY/MODEL/SEMANTICS:
Finished `test` profile [unoptimized] target(s) in 54.21s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.77s
test result: ok. 420 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 90.05s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 108 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.73s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1263517696 ELAPSED=148.163s EXIT=0
SIGNED ORACLE:
running 1 test
CONT1262_RAW_COMPARE bytes=614400 exact=true one_short=true shared_skip=true mismatched_source_rejected=true pinned=true PASS
test differential_program::ordered_occurrence1105::cont1262_signed_raw_comparison_text_admission ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 440 filtered out; finished in 0.01s

PROCESS_GROUP_RSS_SAMPLED_PEAK=270336 ELAPSED=0.077s EXIT=0
```

Физика R: 17 фильтров PASS, 0 FAIL, 0 отсутствующих. Итоговый exit: 0. Heavy exact physical revoke 3/3 профилей по маркерам, принимается только полный exit 0. Ни один неполный фильтр не записан как PASS.

```text
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T03:48:06Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 0.49s PROCESS_GROUP_RSS_SAMPLED_PEAK=45867008 ELAPSED=0.530s EXIT=0
START cont1106_private_graph_stable_placement_and_cold_fifo 2026-12-03T03:48:07Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1106_private_graph_stable_placement_and_cold_fifo exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 1.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=41517056 ELAPSED=1.069s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T03:48:08Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 121.85s PROCESS_GROUP_RSS_SAMPLED_PEAK=138641408 ELAPSED=121.882s EXIT=0
START cont1253_graph_successor_exact_admission 2026-12-03T03:50:10Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=274432 ELAPSED=0.077s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T03:50:10Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 7.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=76365824 ELAPSED=7.023s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T03:50:17Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 7.28s PROCESS_GROUP_RSS_SAMPLED_PEAK=69279744 ELAPSED=7.316s EXIT=0
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-03T03:50:24Z names=1
tests::cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 1.43s PROCESS_GROUP_RSS_SAMPLED_PEAK=60190720 ELAPSED=1.507s EXIT=0
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-03T03:50:26Z names=1
tests::cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 7.65s PROCESS_GROUP_RSS_SAMPLED_PEAK=61341696 ELAPSED=7.664s EXIT=0
START cont1115_guarded_recursive_query_lease 2026-12-03T03:50:34Z names=1
tests::cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 0.49s PROCESS_GROUP_RSS_SAMPLED_PEAK=60280832 ELAPSED=0.529s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T03:50:34Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 5.74s PROCESS_GROUP_RSS_SAMPLED_PEAK=120426496 ELAPSED=5.812s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T03:50:40Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 9.17s PROCESS_GROUP_RSS_SAMPLED_PEAK=121061376 ELAPSED=9.241s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T03:50:49Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 7.86s PROCESS_GROUP_RSS_SAMPLED_PEAK=71925760 ELAPSED=7.882s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T03:50:57Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 2.09s PROCESS_GROUP_RSS_SAMPLED_PEAK=63234048 ELAPSED=2.123s EXIT=0
START cont1231_compound_rank_one_survivor_query 2026-12-03T03:50:59Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 43.90s PROCESS_GROUP_RSS_SAMPLED_PEAK=89972736 ELAPSED=43.948s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T03:51:43Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 39.80s PROCESS_GROUP_RSS_SAMPLED_PEAK=89419776 ELAPSED=39.826s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T03:52:23Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 43.13s PROCESS_GROUP_RSS_SAMPLED_PEAK=91496448 ELAPSED=43.193s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T03:53:06Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 139 filtered out; finished in 462.86s PROCESS_GROUP_RSS_SAMPLED_PEAK=343183360 ELAPSED=462.872s EXIT=0
BATCH_EXIT=0
```

```text
test direct_relation_root::cont1106_private_placement_tests::cont1106_private_graph_stable_placement_and_cold_fifo ... CONT1114_PAGE_ORACLE transitions=210 native_pages=261 window_pages=136 PASS
CONT1112_PLACEMENT_ORACLE transitions=210 windows=74 barriers=39 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=41517056 ELAPSED=1.069s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=60190720 ELAPSED=1.507s EXIT=0
CONT1115_RECURSIVE_QUERY mode=0 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=1 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=2 guarded_list_distinct_union finite_exact cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60280832 ELAPSED=0.529s EXIT=0
CONT1117_LIVE_QUERY mode=2 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=11 stable_postings cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61341696 ELAPSED=7.664s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63234048 ELAPSED=2.123s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89972736 ELAPSED=43.948s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89419776 ELAPSED=39.826s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=91496448 ELAPSED=43.193s EXIT=0
cont1236_integrated_migration_crash_matrix: 42 PASS markers
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1237_group_rolling_writers_matrix: 18 PASS markers
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=51014.625 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=29591.692 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=33212.968 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=138641408 ELAPSED=121.882s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=343183360 ELAPSED=462.872s EXIT=0
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=76365824 ELAPSED=7.023s EXIT=0
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69279744 ELAPSED=7.316s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=216 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=2184 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=139960 stale_peak=140152 fresh_peak=139960 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=139960 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=274432 ELAPSED=0.077s EXIT=0
CONT1262_COLD_FIFO_ORACLE kind=RowStore rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=ValueColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=TypedColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=45867008 ELAPSED=0.530s EXIT=0
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352914 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14304944 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11697264 residual_message_peak=0
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352914 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14304944 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11697264 residual_message_peak=0
```

## Реальные остатки

- #14 открыт: общий fixed/source-aware aggregate resident/transient cap с измерением всех живых graph/output/canonical owners; actual byte work inside typed canonical Ord, predicates, B-tree probes; independent cold eager intermediate/callback layouts, overall source/plan/output-aware bound и hot→cold implication. Новый raw compare cap относится только к двум production raw sites + верификации физического cold FIFO; сам по себе не доказывает всю recovery. Не трактовать структурные/сравнительные единицы как bytes.
- #17 открыт: initial/final turn, epoch archive/transport, residual encode/encrypt, native append/sync conditional service, exact retry/authority, root drop и hostile Q/I/H writer progress 1/4/16. Изолированные прототипы вне этого ZIP не считаются сертифицированными R.
- #16: scoped regression не заменяет финальный исходный integrated rerun после #14/#17. No optional grammar, no fallback/SQL, no compatibility or higher caps.

Изменено исходников: 5, проверено manifest entries до изменений: 5300.
- crates/kernel-model/src/lib.rs
- crates/kernel-model/src/value.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
