# CONT1261 C: фактические canonical events, ограниченные формой источника

UTC 2026-12-03T03:29:33Z → 2026-12-03T03:49:33Z, фактический интервал 20:00. Ранние A/B эксперименты частично начались в предыдущей изолированной копии. **ZDM 15/17, PASS653 6/7**, I strict 2/10, H scoped 5/10. Статус: проверен выбранный source-shaped семантический срез (не закрывает #14/#17).

## Production и принятая граница

- Query hot canonicalization проверяет standalone lexical equivalence entry в точной immutable SchemaBinding + registry validation epoch. Приватный memo владеет только подтверждёнными entry proofs и собственным checked layout. Не считать каждый дочерний Mu/Var отдельно валидным. Один proof покрывает повторные ключи в том же точном scope. Другой registry epoch требует свежей проверки. На ошибке graph advance memo закрывается и его cache layout возвращён независимо от message scope.
- Тот же canonical dispatcher учитывает фактические dispatch, validation visit и binder inspection. Для bounded hot finite-measure normalizer порядок (атом, исходный ordinal) с fallible in-place heap: каждая сортировочная и две adjacent grouping/folding серии не сравнивают после исчерпания grant. Нет новой семантической формы или fallback после отказа.
- Эксперимент B ошибочно списывал все semantic events из прежней graph-transition квоты и отказал исходному N4096 (exit 101, SchemaAwareTransitionUnavailable на bootstrap), несмотря на зелёные check и unit. C оставляет старые graph/scratch/physical ceilings: отдельный per-key checked envelope использует количество structural definitions и рекурсивную форму реального Value. Guarded Mu/Var не образуют циклов без потребления конструктора; максимум definitions+1 dispatch на Value node. Для группы из n атомов heapsort берёт ≤4*n*(floor(log2(n))+1), затем ≤2*n на census/fold. Только actual key events резервируются в этом отдельном измерении. Бюджет первоначальной проверки domain сохраняет старую graph-work проверку за свои реальные уникальные визиты. Нет нового множителя физического потолка. C заново проходит тот же N4096 all three profiles, без B-регрессии.
- Независимая BTreeMap сверяет earliest representative/multiplicities для 192 deterministic case lengths и exact one-short retry; двухэлементный сорт показывает ровно 3 сравнения. Отдельный Mu/Option oracle: 4 validation inspections, 50 key events на значение, 250 на 5 вызовов, standalone free-var/foreign epoch отвергаются и one-short держится. Внутренние comparison calls учтены как calls, не как измеренные bytes/CPU instructions; полная совокупная граница ещё открыта.

## Тесты кандидата C

Rust 1.100.0. Full --offline --locked -j2 typecheck, Query/Persistent/Semantics и scoped physical build --offline --locked -j1, физические тесты собранного harness --exact --test-threads=1. Кандидат в архиве сохраняет полный набор исходных регистраций и crash-workers. Scope физики менялся только во временной копии. CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и монитор RSS группы; cloud cgroup не доступна. Это не сертификат cgroup.

```text
CHECK:
Finished `dev` profile [unoptimized + debuginfo] target(s) in 54.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2353291264 ELAPSED=54.091s EXIT=0
BUILD:
Finished `test` profile [unoptimized] target(s) in 2m 33s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1261c/debug/build/kernel-plan/50a1c75443a51cee/out/kernel_plan-50a1c75443a51cee)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3137941504 ELAPSED=153.366s EXIT=0
QUERY/PERSISTENT/SEMANTICS:
Finished `test` profile [unoptimized] target(s) in 1m 19s
test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.66s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 419 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 34.99s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 108 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.51s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1273708544 ELAPSED=120.820s EXIT=0
TWO ORACLES:
running 1 test
CONT1261_CHECKED_EQ validation=4 visits=250 calls=5 exact=true one_short=true free_var_rejected=true epoch_rejected=true PASS
test differential_program::ordered_occurrence1105::cont1261_bounded_structural_entry_reuse ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 439 filtered out; finished in 0.01s

PROCESS_GROUP_RSS_SAMPLED_PEAK=131072 ELAPSED=0.077s EXIT=0

running 1 test
CONT1261_FINITE_MEASURE cases=192 two_equal_calls=3 exact=true one_short=true earliest_witness=true PASS
test canonical_key::cont1261_actual_finite_measure_comparisons_and_representatives ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 108 filtered out; finished in 0.04s

PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.081s EXIT=0
```

Физика C: 22 фильтров PASS, 0 FAIL, 0 отсутствующих. Основной exit: 0, compound exit: 0. Heavy exact physical revoke 3/3 профилей по маркерам, принимается только полный exit 0. Не зачтены неполные фильтры.

```text
START cont1242_unordered_tree_rolling_n4096 2026-12-03T03:34:18Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 121.58s PROCESS_GROUP_RSS_SAMPLED_PEAK=138829824 ELAPSED=121.655s EXIT=0
START cont1253_graph_successor_exact_admission 2026-12-03T03:36:19Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
START cont1254_replay_page_boundaries_and_retirement 2026-12-03T03:36:19Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1254_replay_page_boundaries_and_retirement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
START cont1259_source_counts_retained_exact_layout 2026-12-03T03:36:19Z names=1
runtime_impl::cont1259_source_counts_retained_exact_layout exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1255_source_counts_sparse_alias_admission 2026-12-03T03:36:20Z names=1
runtime_impl::cont1255_source_counts_sparse_alias_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.02s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T03:36:20Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.32s PROCESS_GROUP_RSS_SAMPLED_PEAK=75890688 ELAPSED=7.333s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T03:36:27Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.12s PROCESS_GROUP_RSS_SAMPLED_PEAK=69251072 ELAPSED=7.179s EXIT=0
START cont1254_stale_replay_after_refund_matrix 2026-12-03T03:36:34Z names=1
tests::cont1254_stale_replay_after_refund_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.30s PROCESS_GROUP_RSS_SAMPLED_PEAK=68964352 ELAPSED=7.368s EXIT=0
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-03T03:36:42Z names=1
tests::cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.32s PROCESS_GROUP_RSS_SAMPLED_PEAK=60010496 ELAPSED=1.357s EXIT=0
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-03T03:36:43Z names=1
tests::cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.65s PROCESS_GROUP_RSS_SAMPLED_PEAK=61210624 ELAPSED=7.667s EXIT=0
START cont1115_guarded_recursive_query_lease 2026-12-03T03:36:51Z names=1
tests::cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.47s PROCESS_GROUP_RSS_SAMPLED_PEAK=60329984 ELAPSED=0.529s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T03:36:51Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 5.32s PROCESS_GROUP_RSS_SAMPLED_PEAK=120590336 ELAPSED=5.359s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T03:36:57Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 8.40s PROCESS_GROUP_RSS_SAMPLED_PEAK=120946688 ELAPSED=8.440s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T03:37:05Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 5.51s PROCESS_GROUP_RSS_SAMPLED_PEAK=71692288 ELAPSED=5.584s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T03:37:11Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.49s PROCESS_GROUP_RSS_SAMPLED_PEAK=63315968 ELAPSED=1.508s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T03:37:12Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 453.93s PROCESS_GROUP_RSS_SAMPLED_PEAK=329445376 ELAPSED=454.008s EXIT=0
BATCH_EXIT=0

START cont1231_compound_rank_one_survivor_query 2026-12-03T03:34:19Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 39.71s PROCESS_GROUP_RSS_SAMPLED_PEAK=89542656 ELAPSED=39.761s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T03:34:59Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 39.32s PROCESS_GROUP_RSS_SAMPLED_PEAK=89346048 ELAPSED=39.384s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T03:35:38Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 43.72s PROCESS_GROUP_RSS_SAMPLED_PEAK=92446720 ELAPSED=43.770s EXIT=0
START cont1232_nonidentical_query_forest_rolling 2026-12-03T03:36:22Z names=1
tests::cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 38.11s PROCESS_GROUP_RSS_SAMPLED_PEAK=89993216 ELAPSED=38.120s EXIT=0
START cont1231_aggregate_query_forest_budget 2026-12-03T03:37:00Z names=1
tests::cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.57s PROCESS_GROUP_RSS_SAMPLED_PEAK=88498176 ELAPSED=1.588s EXIT=0
START cont1234_payload_lease_history 2026-12-03T03:37:02Z names=1
tests::cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 2.80s PROCESS_GROUP_RSS_SAMPLED_PEAK=62001152 ELAPSED=2.866s EXIT=0
BATCH_EXIT=0
```

```text
PROCESS_GROUP_RSS_SAMPLED_PEAK=60010496 ELAPSED=1.357s EXIT=0
CONT1115_RECURSIVE_QUERY mode=0 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=1 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=2 guarded_list_distinct_union finite_exact cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60329984 ELAPSED=0.529s EXIT=0
CONT1117_LIVE_QUERY mode=2 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=11 stable_postings cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61210624 ELAPSED=7.667s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63315968 ELAPSED=1.508s EXIT=0
CONT1231_AGGREGATE_FOREST distinct_roots=65 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=88498176 ELAPSED=1.588s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89542656 ELAPSED=39.761s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89346048 ELAPSED=39.384s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89993216 ELAPSED=38.120s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=92446720 ELAPSED=43.770s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=62001152 ELAPSED=2.866s EXIT=0
cont1236_integrated_migration_crash_matrix: 42 PASS markers
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1237_group_rolling_writers_matrix: 18 PASS markers
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=50651.919 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=29032.825 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=35044.709 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=138829824 ELAPSED=121.655s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=329445376 ELAPSED=454.008s EXIT=0
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=75890688 ELAPSED=7.333s EXIT=0
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69251072 ELAPSED=7.179s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=216 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=2184 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=139960 stale_peak=140152 fresh_peak=139960 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=139960 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
CONT1254_REPLAY_PAGES records=256 retired=128+128 total=5589080 prefix=2682136 retained=1376 private_binding=true pinned_refund=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
CONT1254_REFUND_STALE mode=0 pinned_bytes=16777216 live_bytes=125112 retained_backing=3080 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=0 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=1 pinned_bytes=16777216 live_bytes=125112 retained_backing=3080 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=1 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=2 pinned_bytes=16777216 live_bytes=125112 retained_backing=3080 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=2 exact_rows=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=68964352 ELAPSED=7.368s EXIT=0
test runtime_impl::cont1255_source_counts_sparse_alias_admission ... CONT1259_COUNTS relations=4096 affected=1 aliases=4 peak=14304 retained=1312 visits=11 join_work=344 exact=true one_short=true underflow=true pinned=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
test runtime_impl::cont1259_source_counts_retained_exact_layout ... CONT1259_COUNTS_EXACT peak=5336 baseline=296 successor=296 isolated=true last_release=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.077s EXIT=0
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352914 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14304944 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11697264 residual_message_peak=0
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352914 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14304944 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11697264 residual_message_peak=0
```

## Границы и следующий срез

- #14 открыт: per-key event envelope не покрывает actual bytes read внутри Ord, preflight расчёт формы источника, canonical ordering/predicate validation, raw row and B-tree comparisons, остальной graph/identity/canonical payload/output residency, общий source-size-aware cold recovery contract под параллельной нагрузкой. Цифры не RSS и не доказательство полного hot→cold implication. Не навязывать fixed 16 MiB всем resident/cold. Исходная independent cold реализация не менялась.
- #17 открыт: initial/final turn, epoch archive/transport, residual pack/encode/encrypt, native append/sync conditional service, exact retry/authority, root drop и hostile Q/I/H writer progress 1/4/16. Подготовительные эксперименты не находятся в этом ZIP и не сертифицированы этим отчётом.
- #16: scoped regression не заменяет финальный исходный integrated rerun после #14/#17. No optional grammar, no fallback/SQL, no compatibility or higher caps.

Изменено исходников: 4, проверено manifest entries до изменений: 5298.
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-semantics/src/canonical_key.rs
- crates/kernel-semantics/src/equivalence.rs
- crates/kernel-semantics/src/error.rs
