# CONT1260: удерживаемые Query row/output allocations

UTC 2026-12-03T03:09:33Z → 2026-12-03T03:29:33Z, фактический интервал 20:00. Подготовительный отрезок row cut начат в изолированной копии в предыдущем интервале и не входил в архив CONT1259. **ZDM 15/17, PASS653 6/7**, I strict 2/10, H scoped 5/10. Статус: проверен выбранный срез удержания row/output backing (не закрывает #14/#17).

## Production

- Один immutable разделяемый row owner вместо `Arc<Vec<Value>>` без привязки кредита: его vector backing и Arc header перед аллокацией резервируются в уже действующем covered ledger; при dropping preview token живой backing остаётся в том же lifetime fund. Shared forest, Union/Filter/Top и дельты делят одну строку без повторной оплаты. Значения и stable identity/order семантика прежние; сравнение одного и того же Arc не читает содержимое повторно.
- Единый fallible конструктор в Scan, Project, Join pair, агрегатных outputs, group representatives, projected-tree и FIFO rank witnesses. Byte accounting только shallow Value array и owner layout, не копируемое содержимое текстов/вложений: physical source Value payload backing остаётся разделённым. У bootstrap покрытые layouts получают свой отдельный lifetime fund с прежней covered-scratch политикой; в hot signed fund входят долгоживущие row owners вместе с replay/debt/source-count pages. Не увеличен ни исходный bootstrap cap, ни hot cap. На initial physical visitor отдельно предварительно покрывается один reusable columnar scratch width (RowMajor консервативно также учитывается), запись освобождается после visitor.
- Ошибка до publication сохраняет предыдущий граф. Exact single-row oracle с 300 KiB shared text проверяет layout, 1-byte-short, shared pressure, exact retry, shared pointer и возврат после последнего владельца. Старый точный graph/debt oracle расширен, а не ослаблен: independently derive одно новое 2-cell Scan row на ACK; verify debt-only refund, remaining row charge и полный возврат после explicit graph pin; 256-entry replay split unchanged.
- Допроверка CONT1259 B после предыдущего среза: тяжёлый exact physical revoke всех трёх профилей, полный фильтр exit 0 в 03:11:29 UTC (490.51 s). Уровень покрытия B не перенесён на новый код без повторения.

## Тесты кандидата CONT1260

Rust 1.100.0. Full typecheck `--offline --locked -j2`, Query/Persistent и scoped physical build `--offline --locked -j1`, физические тесты собранного harness `--exact --test-threads=1`. Кандидат в архиве сохраняет полный набор исходных регистраций. Scope менял регистрации в отдельной временной копии, включая сохранение дочерних crash worker. `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_TEST_DEBUG=0`, `CARGO_PROFILE_TEST_CODEGEN_UNITS=256`. 4 GiB RLIMIT_DATA и монитор RSS группы; cloud cgroup не доступна. Это не сертификат cgroup.

```text
CHECK:
Finished `dev` profile [unoptimized + debuginfo] target(s) in 45.13s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2352963584 ELAPSED=45.212s EXIT=0
BUILD:
Finished `test` profile [unoptimized] target(s) in 2m 20s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target/debug/build/kernel-plan/50a1c75443a51cee/out/kernel_plan-50a1c75443a51cee)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3122053120 ELAPSED=140.856s EXIT=0
QUERY/PERSISTENT:
Finished `test` profile [unoptimized] target(s) in 1m 10s
test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.94s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 418 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 35.16s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1256071168 ELAPSED=112.892s EXIT=0
ROW ORACLE:
running 1 test
CONT1260_ROW_OWNER requested=216 source_text=307200 short=true shared_busy=true pinned=true last_release=true PASS
test differential_program::ordered_occurrence1105::cont1260_row_backing_exact_overlap_and_last_owner ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 438 filtered out; finished in 0.05s

PROCESS_GROUP_RSS_SAMPLED_PEAK=131072 ELAPSED=0.078s EXIT=0
```

Физика: 22 фильтров PASS, 0 FAIL, 0 отсутствующих. Основной exit: 0, compound exit: 0. Heavy exact physical revoke 3/3 профилей по маркерам, принимается только полный exit 0. Ни один неполный фильтр не записан как PASS.

```text
START cont1253_graph_successor_exact_admission 2026-12-03T03:08:55Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.078s EXIT=0
START cont1254_replay_page_boundaries_and_retirement 2026-12-03T03:08:55Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1254_replay_page_boundaries_and_retirement exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
START cont1259_source_counts_retained_exact_layout 2026-12-03T03:08:55Z names=1
runtime_impl::cont1259_source_counts_retained_exact_layout exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=1769472 ELAPSED=0.078s EXIT=0
START cont1255_source_counts_sparse_alias_admission 2026-12-03T03:08:56Z names=1
runtime_impl::cont1255_source_counts_sparse_alias_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.03s PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.078s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T03:08:56Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.98s PROCESS_GROUP_RSS_SAMPLED_PEAK=76230656 ELAPSED=8.032s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T03:09:04Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.08s PROCESS_GROUP_RSS_SAMPLED_PEAK=69820416 ELAPSED=7.087s EXIT=0
START cont1254_stale_replay_after_refund_matrix 2026-12-03T03:09:11Z names=1
tests::cont1254_stale_replay_after_refund_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.25s PROCESS_GROUP_RSS_SAMPLED_PEAK=69160960 ELAPSED=7.271s EXIT=0
START cont1111_text_query_bootstrap_and_exact_payload 2026-12-03T03:09:18Z names=1
tests::cont1111_text_query_bootstrap_and_exact_payload exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.53s PROCESS_GROUP_RSS_SAMPLED_PEAK=60502016 ELAPSED=1.589s EXIT=0
START cont1117_live_reference_query_order_and_cold_recovery 2026-12-03T03:09:20Z names=1
tests::cont1117_live_reference_query_order_and_cold_recovery exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 7.28s PROCESS_GROUP_RSS_SAMPLED_PEAK=61485056 ELAPSED=7.310s EXIT=0
START cont1115_guarded_recursive_query_lease 2026-12-03T03:09:27Z names=1
tests::cont1115_guarded_recursive_query_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 0.64s PROCESS_GROUP_RSS_SAMPLED_PEAK=60354560 ELAPSED=0.679s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T03:09:28Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 6.32s PROCESS_GROUP_RSS_SAMPLED_PEAK=119984128 ELAPSED=6.330s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T03:09:34Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 9.29s PROCESS_GROUP_RSS_SAMPLED_PEAK=121204736 ELAPSED=9.362s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T03:09:44Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 6.14s PROCESS_GROUP_RSS_SAMPLED_PEAK=72032256 ELAPSED=6.200s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T03:09:50Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.73s PROCESS_GROUP_RSS_SAMPLED_PEAK=63459328 ELAPSED=1.814s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T03:09:52Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 144.68s PROCESS_GROUP_RSS_SAMPLED_PEAK=138485760 ELAPSED=144.749s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T03:12:16Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 464.52s PROCESS_GROUP_RSS_SAMPLED_PEAK=329601024 ELAPSED=464.597s EXIT=0
BATCH_EXIT=0

START cont1231_compound_rank_one_survivor_query 2026-12-03T03:09:30Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 41.78s PROCESS_GROUP_RSS_SAMPLED_PEAK=90034176 ELAPSED=41.813s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T03:10:12Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 59.27s PROCESS_GROUP_RSS_SAMPLED_PEAK=89731072 ELAPSED=59.310s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T03:11:11Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 39.95s PROCESS_GROUP_RSS_SAMPLED_PEAK=92774400 ELAPSED=39.995s EXIT=0
START cont1232_nonidentical_query_forest_rolling 2026-12-03T03:11:51Z names=1
tests::cont1232_nonidentical_query_forest_rolling exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 42.74s PROCESS_GROUP_RSS_SAMPLED_PEAK=89849856 ELAPSED=42.791s EXIT=0
START cont1231_aggregate_query_forest_budget 2026-12-03T03:12:34Z names=1
tests::cont1231_aggregate_query_forest_budget exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 1.58s PROCESS_GROUP_RSS_SAMPLED_PEAK=88588288 ELAPSED=1.662s EXIT=0
START cont1234_payload_lease_history 2026-12-03T03:12:35Z names=1
tests::cont1234_payload_lease_history exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 138 filtered out; finished in 3.34s PROCESS_GROUP_RSS_SAMPLED_PEAK=61702144 ELAPSED=3.389s EXIT=0
BATCH_EXIT=0
```

```text
PROCESS_GROUP_RSS_SAMPLED_PEAK=60502016 ELAPSED=1.589s EXIT=0
CONT1115_RECURSIVE_QUERY mode=0 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=1 guarded_list_distinct_union finite_exact cold_history PASS
CONT1115_RECURSIVE_QUERY mode=2 guarded_list_distinct_union finite_exact cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60354560 ELAPSED=0.679s EXIT=0
CONT1117_LIVE_QUERY mode=2 kind=6 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=7 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=8 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=9 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=10 stable_postings cold PASS
CONT1117_LIVE_QUERY mode=2 kind=11 stable_postings cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61485056 ELAPSED=7.310s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=63459328 ELAPSED=1.814s EXIT=0
CONT1231_AGGREGATE_FOREST distinct_roots=65 duplicate_roots=1 aggregate_rejected=true source_unchanged=true cold=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=88588288 ELAPSED=1.662s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=90034176 ELAPSED=41.813s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89731072 ELAPSED=59.310s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=true projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=89849856 ELAPSED=42.791s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=92774400 ELAPSED=39.995s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=61702144 ELAPSED=3.389s EXIT=0
cont1236_integrated_migration_crash_matrix: 42 PASS markers
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1237_group_rolling_writers_matrix: 18 PASS markers
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=67549.071 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=31566.462 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=37872.312 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=138485760 ELAPSED=144.749s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=329601024 ELAPSED=464.597s EXIT=0
CONT1252_PHYSICAL_OVERLAP mode=0 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=268448 committed=134224 discarded_loser=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=639176 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=76230656 ELAPSED=8.032s EXIT=0
CONT1252_PRESSURE mode=0 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=406424 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69820416 ELAPSED=7.087s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=216 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=2184 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=139960 stale_peak=140152 fresh_peak=139960 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=139960 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.078s EXIT=0
CONT1254_REPLAY_PAGES records=256 retired=128+128 total=5589080 prefix=2682136 retained=1376 private_binding=true pinned_refund=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.077s EXIT=0
CONT1254_REFUND_STALE mode=0 pinned_bytes=16777216 live_bytes=125112 retained_backing=3080 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=0 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=1 pinned_bytes=16777216 live_bytes=125112 retained_backing=3080 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=1 exact_rows=true cold_compact=true released=true PASS
CONT1254_REFUND_STALE mode=2 pinned_bytes=16777216 live_bytes=125112 retained_backing=3080 same_head=true exact_refund=true no_credit_loss=true retry=true PASS
CONT1254_REFUND_STALE_COLD mode=2 exact_rows=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69160960 ELAPSED=7.271s EXIT=0
test runtime_impl::cont1255_source_counts_sparse_alias_admission ... CONT1259_COUNTS relations=4096 affected=1 aliases=4 peak=14304 retained=1312 visits=11 join_work=344 exact=true one_short=true underflow=true pinned=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.078s EXIT=0
test runtime_impl::cont1259_source_counts_retained_exact_layout ... CONT1259_COUNTS_EXACT peak=5336 baseline=296 successor=296 isolated=true last_release=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=1769472 ELAPSED=0.078s EXIT=0
CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14304816 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11697264 residual_message_peak=0
test tests::cont1242_unordered_tree_rolling_n4096 ... CONT1231_QUERY_FOREST roots=5 unique_initial=5 initial_work=352899 residual_work=0 shared_nodes=12 initial_payload=418348 residual_payload=0 initial_rank_scratch_peak=0 initial_rank_scratch_requested=0 residual_rank_scratch_peak=0 residual_rank_scratch_requested=0 initial_covered_scratch_peak=14304816 residual_covered_scratch_peak=0 initial_normalization_peak=288 residual_normalization_peak=0 initial_key_backing_reserved=51648 residual_key_backing_reserved=0 initial_message_peak=11697264 residual_message_peak=0
```

## Реальные остатки

- #14 открыт: часть graph/placement/derived identity, canonical payload & keys, resident physical output/source backing lifetime и взаимодействие budget с pinned predecessor + параллельными previews. Actual repeated validation/compare, в том числе сортировка finite measure, canonical key materialization, raw row and B-tree compare, independent source/plan/output-aware cold proof. Покрытые layouts и RSS наблюдения не дают полного heap или work cap; не навязывать fixed 16 MiB всем resident/cold. Source shared text не записан как копированная память.
- #17 открыт: initial/final turn, epoch archive/transport, residual pack/encode/encrypt, native append/sync conditional service, exact retry/authority, off-turn drop, hostile Q/I/H writer progress 1/4/16. Scoped pause timings не доказательство.
- #16: scoped regression после текущих изменений не заменяет финальный исходный integrated rerun после #14/#17. No optional grammar, no fallback/SQL, no compatibility or raised caps.

Изменено исходников: 4, проверено manifest entries до изменений: 5296.
- `crates/kernel-plan/src/direct_relation_root.rs`
- `crates/kernel-query/src/differential_program/ordered_occurrence1105.rs`
- `crates/kernel-query/src/differential_program/tree_group1216.rs`
- `crates/kernel-query/src/lib.rs`
