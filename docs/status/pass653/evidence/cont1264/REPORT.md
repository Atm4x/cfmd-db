# CONT1264 1281: typed Query comparison, retained state и точная archive pin

UTC 2026-12-03T04:29:33Z → 2026-12-03T04:49:47Z, фактически 20:14. Текущий статус: выбранный срез полностью проверен в заявленной области, не закрывает #14/#17. **ZDM 15/17, PASS653 6/7**, #14/#17 открыты; #16 в конце обязательна. Изолированные начальные варианты готовились в прошлом интервале и не входили в CONT1263.

## Production и границы

- Canonical Eq finite normalization учитывает не только comparator calls, но и фактические typed atom visits и requested Text reads до сравнения. Не подменяет legacy graph units или scratch bytes. Nested keys из прежних canonical records, семантика порядка не меняется; новый compare проверен против derived order на cross-product вариантов. Text worst-case bound исходной формы, общие typed Order и другие map/sort вызовы вне покрытия.
- Тот же persistent B-tree route/leaf binary search имеет fallible comparison и не трогает ключи после отказа. Горячие Query Join lookups и локальное переиспользование canonical representatives получают checked source-shaped comparison budgets из формы ключа и высоты дерева. Остальные mutation/rank/sort probes не объявлены ограниченными.
- Cold root Bag Difference/Rank использует independently decoded physical result cardinality только как верхнюю границу аллокации конечных survivors; независимый пересчёт должен дать точные строки и count. Union распределяет остаток между ветками; крупные факторизованные промежуточные массы не урезаны финальным count. Short/Exact oracle для direct/Union. Recursive cold Rank callbacks reserve row/coordinate arrays and overlap while the merge retains a pivot; selected coordinate owner moves into the output ledger, discarded candidates release.
- Retained State-index instrumentation is not in the selected candidate.
- Exact atomic-group retransmit/conflict/expired сравнивается по COW retry roots и эпохе после освобождения turn. Fresh group с неизвестными ключами публикует только под прежней exact live authority; не допускает suffix/prefix masquerade.
- Current, uncomposed active historical generation uses existing bounded H0006 original inode/WAL cut, with SEC/CRC/CFNA and exact anchor certification after writer lock release (directory, single-file, encrypted). Off-turn group owner destruction and exact staged receipt prep also included. Earlier composed/retained/portable-in-memory archive materialization retains original authority; not all archive service bounded.
- История проб: отдельный injected typed probe A не скомпилировался из-за недоопределённого типа ошибки; ранний State A потребовал явного доступа к payload в двух typed debt calls. Не выдавать их за T. Прогон native shared COMMIT более позднего эксперимента не относится к исходникам этого ZIP.

## Проверки

Rust/Cargo 1.100.0. Full исходный typecheck --offline --locked -j2. Physical harness --offline --locked -j1 scope registration в копии, crash workers сохранены. Настоящие физические test entrypoints --exact --test-threads=1. CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и монитор summed process-group RSS; cloud cgroup отсутствует. Это не сертификат cgroup либо wall-clock SLA.

```text
CHECK:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2360512512 ELAPSED=72.609s EXIT=0
BUILD:
    Finished `test` profile [unoptimized] target(s) in 3m 01s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1281/debug/build/kernel-plan/50a1c75443a51cee/out/kernel_plan-50a1c75443a51cee)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3167563776 ELAPSED=181.294s EXIT=0
UNIT/DOC:
    Finished `test` profile [unoptimized] target(s) in 1m 42s
test result: ok. 78 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.79s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 423 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 116.29s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 109 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.13s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1277382656 ELAPSED=239.814s EXIT=0
```

24 физических фильтров PASS; 0 FAIL, 0 отсутствующих. Batch exit 0; heavy revoke 3/3 по маркерам, принимается только полный exit 0. Hostile Q/I/H 18/18, max отмеченного holder 757538 ns, не доказательство общего starvation-free bound. #16 72-case scoped rerun не финальная будущая перепроверка после закрытия.

```text
START cont1224_epoch_group_storage_acceptance 2026-12-03T04:31:20Z names=1
tests::cont1224_epoch_group_storage_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 0.87s PROCESS_GROUP_RSS_SAMPLED_PEAK=59621376 ELAPSED=0.947s EXIT=0
START cont1224_epoch_group_lease_acceptance 2026-12-03T04:31:21Z names=1
tests::cont1224_epoch_group_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 1.48s PROCESS_GROUP_RSS_SAMPLED_PEAK=61329408 ELAPSED=1.533s EXIT=0
START cont1224_epoch_group_field_lease_acceptance 2026-12-03T04:31:22Z names=1
tests::cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 2.07s PROCESS_GROUP_RSS_SAMPLED_PEAK=60829696 ELAPSED=2.123s EXIT=0
START cont1224_epoch_group_suffix_acceptance 2026-12-03T04:31:24Z names=1
tests::cont1224_epoch_group_suffix_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 0.87s PROCESS_GROUP_RSS_SAMPLED_PEAK=59461632 ELAPSED=0.924s EXIT=0
START cont1273_mixed_query_history_rolling_writers_matrix 2026-12-03T04:31:25Z names=1
tests::cont1273_mixed_query_history_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 14.20s PROCESS_GROUP_RSS_SAMPLED_PEAK=75452416 ELAPSED=14.228s EXIT=0
START cont1237_group_off_turn_retry_matrix 2026-12-03T04:31:40Z names=1
tests::cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 0.10s PROCESS_GROUP_RSS_SAMPLED_PEAK=58888192 ELAPSED=0.152s EXIT=0
START cont1213_exact_group_retry_matrix 2026-12-03T04:31:40Z names=1
tests::cont1213_exact_group_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 0.13s PROCESS_GROUP_RSS_SAMPLED_PEAK=59330560 ELAPSED=0.153s EXIT=0
START cont1253_graph_successor_exact_admission 2026-12-03T04:31:40Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
START cont1263_initial_migration_class_formed_off_turn 2026-12-03T04:31:40Z names=1
tests::cont1263_initial_migration_class_formed_off_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 8.14s PROCESS_GROUP_RSS_SAMPLED_PEAK=68669440 ELAPSED=8.184s EXIT=0
START cont1267_pinned_retry_suffix_does_not_hold_writer_turn 2026-12-03T04:31:48Z names=1
tests::cont1267_pinned_retry_suffix_does_not_hold_writer_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 7.40s PROCESS_GROUP_RSS_SAMPLED_PEAK=72368128 ELAPSED=7.470s EXIT=0
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T04:31:56Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 0.50s PROCESS_GROUP_RSS_SAMPLED_PEAK=47521792 ELAPSED=0.529s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T04:31:57Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 160.83s PROCESS_GROUP_RSS_SAMPLED_PEAK=140431360 ELAPSED=160.909s EXIT=0
START cont1104_filter_query_positive_credit_all_profiles 2026-12-03T04:34:37Z names=1
tests::cont1104_filter_query_positive_credit_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 19.28s PROCESS_GROUP_RSS_SAMPLED_PEAK=76468224 ELAPSED=19.375s EXIT=0
START cont1116_variable_pointwise_lease 2026-12-03T04:34:57Z names=1
tests::cont1116_variable_pointwise_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 2.78s PROCESS_GROUP_RSS_SAMPLED_PEAK=60579840 ELAPSED=2.862s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T04:35:00Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 13.23s PROCESS_GROUP_RSS_SAMPLED_PEAK=77795328 ELAPSED=13.254s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T04:35:13Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 11.26s PROCESS_GROUP_RSS_SAMPLED_PEAK=70234112 ELAPSED=11.330s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T04:35:25Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 8.33s PROCESS_GROUP_RSS_SAMPLED_PEAK=122818560 ELAPSED=8.352s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T04:35:33Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 11.50s PROCESS_GROUP_RSS_SAMPLED_PEAK=123727872 ELAPSED=11.564s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T04:35:45Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 7.98s PROCESS_GROUP_RSS_SAMPLED_PEAK=72564736 ELAPSED=8.048s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T04:35:53Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 1.60s PROCESS_GROUP_RSS_SAMPLED_PEAK=64253952 ELAPSED=1.661s EXIT=0
START cont1231_compound_rank_one_survivor_query 2026-12-03T04:35:54Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 58.85s PROCESS_GROUP_RSS_SAMPLED_PEAK=90935296 ELAPSED=58.879s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T04:36:53Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 45.48s PROCESS_GROUP_RSS_SAMPLED_PEAK=90259456 ELAPSED=45.533s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T04:37:39Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 50.05s PROCESS_GROUP_RSS_SAMPLED_PEAK=93102080 ELAPSED=50.075s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T04:38:29Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 149 filtered out; finished in 574.23s PROCESS_GROUP_RSS_SAMPLED_PEAK=357453824 ELAPSED=574.274s EXIT=0
BATCH_EXIT=0
```

```text
PROCESS_GROUP_RSS_SAMPLED_PEAK=76468224 ELAPSED=19.375s EXIT=0
CONT1116_POINTWISE mode=0 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=1 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=2 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60579840 ELAPSED=2.862s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=64253952 ELAPSED=1.661s EXIT=0
CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=59330560 ELAPSED=0.153s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60829696 ELAPSED=2.123s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61329408 ELAPSED=1.533s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=59621376 ELAPSED=0.947s EXIT=0
CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=59461632 ELAPSED=0.924s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=90935296 ELAPSED=58.879s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=90259456 ELAPSED=45.533s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=93102080 ELAPSED=50.075s EXIT=0
cont1236_integrated_migration_crash_matrix: 42 PASS markers
cont1236_integrated_source_crash_matrix: 30 PASS markers
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=58888192 ELAPSED=0.152s EXIT=0
cont1237_group_rolling_writers_matrix: 18 PASS markers
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=59720.043 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=41377.104 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=51627.709 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=140431360 ELAPSED=160.909s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=357453824 ELAPSED=574.274s EXIT=0
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=636944 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=271952 committed=135976 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=636944 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=271952 committed=135976 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=636944 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=77795328 ELAPSED=13.254s EXIT=0
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=407720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=407720 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=70234112 ELAPSED=11.330s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=216 retained_output=928 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=3112 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=140104 stale_peak=140296 fresh_peak=140104 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=140104 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
CONT1262_COLD_FIFO_ORACLE kind=RowStore rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=ValueColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=TypedColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=47521792 ELAPSED=0.529s EXIT=0
CONT1263_OFFTURN_CLASS mode=0 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=1 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
CONT1263_OFFTURN_CLASS mode=2 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=68669440 ELAPSED=8.184s EXIT=0
CONT1267_OFFTURN_SUFFIX mode=0 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=1 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=2 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=72368128 ELAPSED=7.470s EXIT=0
cont1273_mixed_query_history_rolling_writers_matrix: 18 PASS markers
CONT1280_ACTIVE_ARCHIVE mode=1 generation=1 exact_old_head=RevisionId(2280001) writer_head=RevisionId(2280011) original_generation_lease=true cold=true PASS
CONT1280_ACTIVE_ARCHIVE mode=2 generation=1 exact_old_head=RevisionId(2280001) writer_head=RevisionId(2280011) original_generation_lease=true cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=1635328000 ELAPSED=119.767s EXIT=0
```

## Проверка, не вошедшая в выбранный исходник

Состояние других изолированных кандидатов на отметке: 1282 in_progress; 1286 exact filters PASS 23, итог in_progress. Это не доказательство архивированного выбранного кандидата и не повод продвигать гейты.

## Оставшиеся реальные гейты

- #14: конечное совместимое hot→cold aggregate resource contract для всей resident/transient/overlap/Global памяти и operation accounting; остатки canonical key/backing, typed predicates/Order и mutation/rank/sort B-tree work; остальные eager/callback/limb/census owners. Не считать видимые shallow/typed receipts всем heap. Сохранить исходные N4096, >2^64 factorized и 31×300 KiB, без новых необязательных grammar branches.
- #17: older/early archive/transport read authority, remaining fenced residual encoding/encryption and final native append/sync conditional progress; exact pause-free retry and remaining root destruction. Метрики и scoped 18 Q/I/H cohorts не заменяют bounded service proof.
- #16: ещё раз исходная integrated матрица на полном финальном результате. No fallback/SQL routing, cap raise или ослабление гарантий.

Изменено исходников: 18, исходных manifest entries: 5304.
- crates/kernel-durability/src/lib.rs
- crates/kernel-durability/src/single_file.rs
- crates/kernel-durability/src/store.rs
- crates/kernel-durability/src/store/recovery.rs
- crates/kernel-durability/src/store/retry_history.rs
- crates/kernel-durability/src/store/tests.rs
- crates/kernel-durability/src/store/transition.rs
- crates/kernel-persistent/src/ordered.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/durable/source_historical_mixed_inverse676.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/rel_eval.rs
- crates/kernel-query/src/rel_eval_group1216.rs
- crates/kernel-semantics/src/canonical_key.rs
- crates/kernel-semantics/src/equivalence.rs
