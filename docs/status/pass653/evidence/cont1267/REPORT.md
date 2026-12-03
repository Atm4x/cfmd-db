# CONT1267 1314: retained Query backing и точный staged COMMIT

UTC 2026-12-03T05:29:33Z → 2026-12-03T05:49:34Z. Elapsed 20:01. **Scoped verified. ZDM 15/17, PASS653 6/7. #14, #17 OPEN, #16 final pending.** Не все пробные изменения вошли в выбранный исходник.

## Production cut

- #14: фактический Arc для Scan/Pair/Branch/Class provenance несёт ровно один header charge при общих child/access/placement владельцах; нативные retained State и Output COW продолжают измеряться тем же фондом. Не считать canonical payload полностью учтённым.
- #17: исходный ранее опубликованный архив (Directory и Single-file plain/secure) закрепляет оригинальный манифест/root/inode и проверяет исходный SEC + CFNA вне writer turn. Прямой differential: после новых записей, отзыва live authority и компакции старый выданный read возвращает прежний материал; новые чтения отозванной истории не видят.
- #14: retained Order Arc продолжает через B1 query-order indices, actual Source/Pair/Branch/Top/Global. Borrowed cutoffs не аллоцируют sentinel; Scan обновления делят прежний provenance. Structural Order typed normalization учитывает действительные comparator calls и требуемые text reads с independent cold-паритетом.
- #14: canonical Fibers используют один admission route для COW layout и потребляющего insert/remove/get_mut. При отказе прекращаются обращения к ключам; приватного нового root нет. Часть остальных map/rank/sort probes остаётся прежней.
- #17: in-memory portable capsule имеет настоящий общий Arc, detached decoder не клонирует байты. Directory nonrelative early chain объединяет исходные кадры вне очереди; published-relative early всё ещё требует своего полного canonical prefix сертификата под прежней властью.
- #17: глубокая причинная проверка staged PREPARE на оригинальных persistent effect/frontier roots выполнена заранее; проверка exact roots на живом том же HEAD не допускает подмену. Отдельно проверены отказ без PREPARE append и cold exact receipt на всех трёх профилях.
- #14: реальный immutable PayloadVec header + cells + trailer с observer сохраняется у последнего canonical tuple pin. Обычный layout без trailer не увеличен. Borrowed source Text не считается новым буфером; прямой 208 B last-pin и one-short до копирования. Глубокие canonical child payload и общий aggregate ещё не закрыты.
- #17: CFNA COMMIT на live staged PREPARE принимает ровно тот же Arc, уже полноценно проверенный при staged sealing. Альтернативный владельц с побайтно равным значением не может дописать журнал; независимый cold decoder продолжает реконструировать, результаты и прежние I/O границы совпали. Generic store-level COMMIT authority и native known-prerequisite subset не объявляются полностью bounded.
- #14: actual nested Eq/Order payload Vec/Box/fold owner callbacks and retained natural limbs at 2^1024, plus existing tree/debt compound tuples. Cold eager Join independently measures exact match spans, pre-admits final row layout and checks forged output extent. Dense TopK, generic Filter roster and direct ordered collector cut separately.
- #14: exact queried runtime pool keeps the real installed B1 Order headers (512/1536 B in the original fixtures); separate bootstrap pool excluded from this particular sum. Census walks original B1 storage, deduplicates Arc funds/nodes and requires actual last pin to return zero. Neither admission cap nor lease/replay debt invariant is changed. Not a proof of aggregate across all pools.
- #17: store-to-CFNA presealed stage now requires same original exact receipt owner through COMMIT, validates preformed prerequisites outside writer turn, retains predecessor causal roots until release; bounded constant-memory holder histogram reports an upper p99 bin, not exact p99. Encrypted migration stage seals in the original owned extent buffer and keeps native cold encrypted roundtrip. Service and full extent busy window not claimed.

## Verification

PROCESS_GROUP_RSS_SAMPLED_PEAK плюс RLIMIT_DATA 4 GiB; shell/cloud без cgroup, это не строгая 4 GiB сертификация. Флаги cargo offline --locked check -j2 / test -j1 (CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256). Scope kernel-plan оставляет неизменные bodies воркеров/физических тестов, полная типизация проверяет оригинальную регистрацию.

```text
CHECK:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 51.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1793048576 ELAPSED=51.954s EXIT=0
PHYSICAL HARNESS:
    Finished `test` profile [unoptimized] target(s) in 3m 10s
  Executable unittests src/lib.rs (/workspace/scratch/046eda2bdc83/cfmd-zdm/tmp/target1314/debug/build/kernel-plan/19f013edcb8034ce/out/kernel_plan-19f013edcb8034ce)
PROCESS_GROUP_RSS_SAMPLED_PEAK=3201466368 ELAPSED=190.145s EXIT=0
UNIT/DOC:
    Finished `test` profile [unoptimized] target(s) in 1m 56s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.28s
test result: ok. 79 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.70s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 433 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 114.79s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 109 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.08s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1298632704 ELAPSED=251.163s EXIT=0
```

25 физических точных тестов, основной batch exit 1 из-за одного AlreadyExists при столкновении временных путей; тот же бинарник с отдельным TMPDIR exit 0; остальные tests exit 0 (включая 72 прежних crash, 18 rolling, 18 hostile mixed, физический N4096 и 3/3 exact heavy revoke). Наблюдавшийся максимум держателя в 18 hostile Q/I/H: 619748 ns, не доказательство задержки или отсутствия starvation. #16 не финальная: реальный rerun по закрытому коду ещё обязателен.

```text
START cont1224_epoch_group_storage_acceptance 2026-12-03T05:32:06Z names=1
tests::cont1224_epoch_group_storage_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 0.35s PROCESS_GROUP_RSS_SAMPLED_PEAK=61030400 ELAPSED=0.384s EXIT=0
START cont1224_epoch_group_lease_acceptance 2026-12-03T05:32:06Z names=1
tests::cont1224_epoch_group_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 1.66s PROCESS_GROUP_RSS_SAMPLED_PEAK=62087168 ELAPSED=1.748s EXIT=0
START cont1224_epoch_group_field_lease_acceptance 2026-12-03T05:32:08Z names=1
tests::cont1224_epoch_group_field_lease_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 2.78s PROCESS_GROUP_RSS_SAMPLED_PEAK=62144512 ELAPSED=2.863s EXIT=0
START cont1224_epoch_group_suffix_acceptance 2026-12-03T05:32:11Z names=1
tests::cont1224_epoch_group_suffix_acceptance exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 0.87s PROCESS_GROUP_RSS_SAMPLED_PEAK=60416000 ELAPSED=0.938s EXIT=0
START cont1273_mixed_query_history_rolling_writers_matrix 2026-12-03T05:32:12Z names=1
tests::cont1273_mixed_query_history_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 14.62s PROCESS_GROUP_RSS_SAMPLED_PEAK=77369344 ELAPSED=14.696s EXIT=0
START cont1237_group_off_turn_retry_matrix 2026-12-03T05:32:27Z names=1
tests::cont1237_group_off_turn_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 0.10s PROCESS_GROUP_RSS_SAMPLED_PEAK=60186624 ELAPSED=0.152s EXIT=0
START cont1213_exact_group_retry_matrix 2026-12-03T05:32:27Z names=1
tests::cont1213_exact_group_retry_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 0.11s PROCESS_GROUP_RSS_SAMPLED_PEAK=61112320 ELAPSED=0.153s EXIT=0
START cont1253_graph_successor_exact_admission 2026-12-03T05:32:27Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1253_graph_successor_exact_admission exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 0.01s PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.077s EXIT=0
START cont1263_initial_migration_class_formed_off_turn 2026-12-03T05:32:27Z names=1
tests::cont1263_initial_migration_class_formed_off_turn exit=101 test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 150 filtered out; finished in 2.78s PROCESS_GROUP_RSS_SAMPLED_PEAK=69169152 ELAPSED=2.843s EXIT=101
START cont1267_pinned_retry_suffix_does_not_hold_writer_turn 2026-12-03T05:32:30Z names=1
tests::cont1267_pinned_retry_suffix_does_not_hold_writer_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 7.40s PROCESS_GROUP_RSS_SAMPLED_PEAK=74649600 ELAPSED=7.435s EXIT=0
START cont1262_cold_fifo_exact_image_rejects_wrong_rows 2026-12-03T05:32:37Z names=1
direct_relation_root::cont1106_private_placement_tests::cont1262_cold_fifo_exact_image_rejects_wrong_rows exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 0.63s PROCESS_GROUP_RSS_SAMPLED_PEAK=47308800 ELAPSED=0.781s EXIT=0
START cont1242_unordered_tree_rolling_n4096 2026-12-03T05:32:38Z names=1
tests::cont1242_unordered_tree_rolling_n4096 exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 141.48s PROCESS_GROUP_RSS_SAMPLED_PEAK=142397440 ELAPSED=141.527s EXIT=0
START cont1104_filter_query_positive_credit_all_profiles 2026-12-03T05:35:00Z names=1
tests::cont1104_filter_query_positive_credit_all_profiles exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 15.83s PROCESS_GROUP_RSS_SAMPLED_PEAK=77029376 ELAPSED=15.910s EXIT=0
START cont1116_variable_pointwise_lease 2026-12-03T05:35:16Z names=1
tests::cont1116_variable_pointwise_lease exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 3.86s PROCESS_GROUP_RSS_SAMPLED_PEAK=62406656 ELAPSED=3.907s EXIT=0
START cont1251_building_exact_single_flight_matrix 2026-12-03T05:35:20Z names=1
tests::cont1251_building_exact_single_flight_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 11.53s PROCESS_GROUP_RSS_SAMPLED_PEAK=78946304 ELAPSED=11.594s EXIT=0
START cont1252_shared_preview_pressure_matrix 2026-12-03T05:35:31Z names=1
tests::cont1252_shared_preview_pressure_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 8.67s PROCESS_GROUP_RSS_SAMPLED_PEAK=72630272 ELAPSED=8.742s EXIT=0
START cont1236_integrated_source_crash_matrix 2026-12-03T05:35:40Z names=1
tests::cont1236_integrated_source_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 6.08s PROCESS_GROUP_RSS_SAMPLED_PEAK=126021632 ELAPSED=6.141s EXIT=0
START cont1236_integrated_migration_crash_matrix 2026-12-03T05:35:46Z names=1
tests::cont1236_integrated_migration_crash_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 8.56s PROCESS_GROUP_RSS_SAMPLED_PEAK=125583360 ELAPSED=8.620s EXIT=0
START cont1237_group_rolling_writers_matrix 2026-12-03T05:35:55Z names=1
tests::cont1237_group_rolling_writers_matrix exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 6.31s PROCESS_GROUP_RSS_SAMPLED_PEAK=74555392 ELAPSED=6.368s EXIT=0
START cont1128_payload_transformed_migration 2026-12-03T05:36:02Z names=1
tests::cont1128_payload_transformed_migration exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 2.49s PROCESS_GROUP_RSS_SAMPLED_PEAK=65708032 ELAPSED=2.506s EXIT=0
START cont1231_compound_rank_one_survivor_query 2026-12-03T05:36:04Z names=1
tests::cont1231_compound_rank_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 41.26s PROCESS_GROUP_RSS_SAMPLED_PEAK=90980352 ELAPSED=41.331s EXIT=0
START cont1232_compound_anti_one_survivor_query 2026-12-03T05:36:45Z names=1
tests::cont1232_compound_anti_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 50.62s PROCESS_GROUP_RSS_SAMPLED_PEAK=91906048 ELAPSED=50.661s EXIT=0
START cont1233_compound_project_one_survivor_query 2026-12-03T05:37:36Z names=1
tests::cont1233_compound_project_one_survivor_query exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 50.45s PROCESS_GROUP_RSS_SAMPLED_PEAK=94842880 ELAPSED=50.492s EXIT=0
START cont1251_building_exact_physical_revoke 2026-12-03T05:38:27Z names=1
tests::cont1251_building_exact_physical_revoke exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 497.28s PROCESS_GROUP_RSS_SAMPLED_PEAK=355741696 ELAPSED=497.343s EXIT=0
START cont1306_holder_diagnostic_never_allocates_during_a_turn 2026-12-03T05:46:44Z names=1
runtime_impl::cont1306_holder_diagnostic_never_allocates_during_a_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 0.00s PROCESS_GROUP_RSS_SAMPLED_PEAK=147456 ELAPSED=0.078s EXIT=0
BATCH_EXIT=1

SAME BINARY, ISOLATED TMPDIR RETEST:
START cont1263_initial_migration_class_formed_off_turn 2026-12-03T05:33:04Z names=1
tests::cont1263_initial_migration_class_formed_off_turn exit=0 test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 150 filtered out; finished in 7.67s PROCESS_GROUP_RSS_SAMPLED_PEAK=69558272 ELAPSED=7.731s EXIT=0
BATCH_EXIT=0
```

```text
CONT1224_EPOCH_GROUP mode=0 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=None next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61030400 ELAPSED=0.384s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=false exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62087168 ELAPSED=1.748s EXIT=0
CONT1224_EPOCH_GROUP mode=0 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=0 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=1 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(false) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
CONT1224_EPOCH_GROUP mode=2 lease=Some(true) next_rename=true exact_handle=true private_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62144512 ELAPSED=2.863s EXIT=0
CONT1224_EPOCH_SUFFIX mode=0 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=1 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
CONT1224_EPOCH_SUFFIX mode=2 committed_suffix=true private_prefix=true conflict_rollback=true checkpoint=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60416000 ELAPSED=0.938s EXIT=0
CONT1273_QIH_COHORT mode=1 staged=true writers=16 groups=32 stale=218 cohort_ms=606.064 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=1 groups=2 stale=0 cohort_ms=10.745 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=4 groups=8 stale=12 cohort_ms=52.036 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=false writers=16 groups=32 stale=220 cohort_ms=485.915 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=1 groups=2 stale=0 cohort_ms=9.526 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=4 groups=8 stale=12 cohort_ms=57.466 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
CONT1273_QIH_COHORT mode=2 staged=true writers=16 groups=32 stale=197 cohort_ms=397.755 exact_credit=true guarded_mixed=true query_materialization=true cold_history=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=77369344 ELAPSED=14.696s EXIT=0
test tests::cont1237_group_off_turn_retry_matrix ... CONT1237_OFF_TURN_RETRY mode=0 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=0 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=1 same_intent=true PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=false PASS
CONT1237_OFF_TURN_RETRY mode=2 same_intent=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=60186624 ELAPSED=0.152s EXIT=0
CONT1213_EXACT_GROUP_RETRY mode=0 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=1 live/retired/cold PASS
CONT1213_EXACT_GROUP_RETRY mode=2 live/retired/cold PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=61112320 ELAPSED=0.153s EXIT=0
CONT1260_DEBT_AND_ROW_PIN old_debt=920 row_with_fund=568 retained_output=1872 debt_release_exact=true PASS
CONT1256_RETIRE_EXACT_CAP cap=16777216 escrow=127600 requested=19000 retained=5112 stale_loan_repaid=true stale_writer=true partial_debt=true independent_debt=true released=true PASS
CONT1254_REPLAY stale_prefix=true private_binding=true debt_pointer=true first_peak=140328 stale_peak=140520 fresh_peak=140328 released=true PASS
CONT1253_GRAPH_SUCCESSOR roots=3 changed=2 peak=140328 shared_delta=true unaffected=true exact=true one_short=true shared_short=true pointer_ack=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.077s EXIT=0
CONT1267_OFFTURN_SUFFIX mode=0 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=1 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
CONT1267_OFFTURN_SUFFIX mode=2 writer_served=true retries=[1, 2] exact_cut=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=74649600 ELAPSED=7.435s EXIT=0
CONT1262_COLD_FIFO_ORACLE kind=RowStore rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=ValueColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
CONT1262_COLD_FIFO_ORACLE kind=TypedColumnar rows=6 raw_text=307200 valid_recovered=true valid_framing_wrong_row=true wrong_order=true wrong_frontier=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=47308800 ELAPSED=0.781s EXIT=0
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=0 n=4096 mass=17167292415 groups=4 attempts=3 ms=67386.743 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=1 n=4096 mass=17167292415 groups=4 attempts=3 ms=29091.645 PASS
CONT1228_CONDITIONED_TREE_ROLLING typed=true local=false unordered=true mode=2 n=4096 mass=17167292415 groups=4 attempts=3 ms=37578.123 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=142397440 ELAPSED=141.527s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=77029376 ELAPSED=15.910s EXIT=0
CONT1116_POINTWISE mode=0 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=1 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
CONT1116_POINTWISE mode=2 boot_extra=379 exact_extra=12490 update_delete_extra=767 cold_history PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=62406656 ELAPSED=3.907s EXIT=0
CONT1251_BUILDING_EXACT mode=0 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=1 two_private=272160 committed=136080 discarded_loser=true PASS
CONT1311_BUILDING_B1_RESIDENT mode=1 bytes=512 pin_exact=true last_drop=true PASS
CONT1251_BUILDING_EXACT mode=1 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
CONT1252_PHYSICAL_OVERLAP mode=2 two_private=272160 committed=136080 discarded_loser=true PASS
CONT1311_BUILDING_B1_RESIDENT mode=2 bytes=512 pin_exact=true last_drop=true PASS
CONT1251_BUILDING_EXACT mode=2 records=4 capture=4096 actual=638952 concurrent_bootstrap=1 pre_stage_exact=true no_second_charge=true exact_retry=true rejected_group=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=78946304 ELAPSED=11.594s EXIT=0
CONT1252_PRESSURE_COLD mode=0 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=1 cap=16777216 held=16777216 suffix=409328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1311_PRESSURE_B1_RESIDENT mode=1 bytes=1536 pin_exact=true last_drop=true PASS
CONT1252_PRESSURE_COLD mode=1 pinned=true cold_compact=true released=true PASS
CONT1252_PRESSURE mode=2 cap=16777216 held=16777216 suffix=409328 ordinary_retry=true group_park_not_revoked=true unchanged_credit=true PASS
CONT1311_PRESSURE_B1_RESIDENT mode=2 bytes=1536 pin_exact=true last_drop=true PASS
CONT1252_PRESSURE_COLD mode=2 pinned=true cold_compact=true released=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=72630272 ELAPSED=8.742s EXIT=0
cont1236_integrated_source_crash_matrix: 30 PASS markers
cont1236_integrated_migration_crash_matrix: 42 PASS markers
CONT1237_GROUP_WRITERS mode=1 staged=true writers=16 stale=107 elapsed_ms=192.785 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=1 stale=0 elapsed_ms=6.125 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=4 stale=6 elapsed_ms=26.118 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=false writers=16 stale=107 elapsed_ms=233.316 credit=(224, 3936, 8370640, 1041312) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=1 stale=0 elapsed_ms=5.281 credit=(254, 4086, 8387500, 1048362) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=4 stale=6 elapsed_ms=28.195 credit=(248, 4056, 8384128, 1047528) PASS
CONT1237_GROUP_WRITERS mode=2 staged=true writers=16 stale=109 elapsed_ms=178.454 credit=(224, 3936, 8370640, 1041312) PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=74555392 ELAPSED=6.368s EXIT=0
CONT1128_KEY_PRODUCT mode=0 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=0 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=1 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=false passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
CONT1128_KEY_PRODUCT mode=2 staged=true passthrough=false payload=true binary=false nary=false hidden=false multi=false cyclic=false two_queries retry=2 cold=2 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=65708032 ELAPSED=2.506s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=90980352 ELAPSED=41.331s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=true nonidentical=false projection=false mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=91906048 ELAPSED=50.661s EXIT=0
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=0 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=1 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
CONT1230_RANK_ONE direct=true compound=true anti=false nonidentical=false projection=true mode=2 left_mass=60571013235989232964 right_mass=60571013235989232963 source_rows=8341 occurrences=1->0->1 attempts=3 PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=94842880 ELAPSED=50.492s EXIT=0
CONT1251_EXACT_REVOKE mode=0 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=1 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
CONT1251_EXACT_REVOKE mode=2 acknowledged_source=true pre_admission_revoke=true same_tx_restart=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=355741696 ELAPSED=497.343s EXIT=0
PROCESS_GROUP_RSS_SAMPLED_PEAK=147456 ELAPSED=0.078s EXIT=0
CONT1263_OFFTURN_CLASS mode=0 writer_served=true stale_no_lease=true pinned=true same_call_reform=true cold_compact=true PASS
PROCESS_GROUP_RSS_SAMPLED_PEAK=69169152 ELAPSED=2.843s EXIT=101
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
```

Кандидаты 1299–1311 с двумя несовпадениями lifecycle tests не выбраны. На 1314 оба исходных физических lifecycle tests exit 0 по независимому счёту реально удержанного B1. В начальном полном 1314 batch один physical fixture вернул AlreadyExists при параллельной работе кандидатов; на том же исполнимом файле отдельный TMPDIR устранил коллизию. Статусы сохраняются явно. Состояние изолированных новых экспериментов: 1315: 23 exact passed, не принят на срезе. Первый direct small TopK 1316 отдельно проходит точный scoped test: 30 независимых отсортированных результатов, сравнение boundary и one-short, не входит в этот ZIP. Detached published-relative prototype 1321 имеет full check exit 0, но 1322 выявил отказ в последующей checkpoint-публикации (`relative causal checkpoint retains a predecessor historical source`); Тот же исходный cont1048_migrate_after_relation_cut на выбранных неизменённых 1314 байтах отдельно воспроизводит тот же Protocol error (exit 101); это открытая интеграционная работа, не регрессия нового detached reader. Ни accepted archive closure, ни checkpoint-гейт из него не заявлены.

## Remaining

- #14: остались неохваченные nested canonical и прочие payload owners, generic map mutation/rank/sort probes, неохваченные eager/contraction/limbs и реальный aggregate hot→cold resident/candidate/scratch contract. Сохранить admitted grammar, N4096, >2^64 и 31×300 KiB physical revoke.
- #17: conditional supported-service progress ещё не закрыт: оставшийся published-relative composed archive, transport и полный paved residual checkpoint/fairness bound. Не считать CFNA syscall count или scoped cohort matrix дедлайном. Не откладывать #16 после настоящего закрытия.
- No SQL routing/fallback, new grammar, cap raise or weaker guarantee.

Delta to prior ZIP: 30 files.
- crates/cfmd-allocator/src/lib.rs
- crates/cfmd-allocator/src/payload.rs
- crates/kernel-durability/src/native_causal_journal.rs
- crates/kernel-durability/src/storage_encryption.rs
- crates/kernel-durability/src/store.rs
- crates/kernel-durability/src/store/bootstrap.rs
- crates/kernel-durability/src/store/checkpoint_publication.rs
- crates/kernel-durability/src/store/commit_authority.rs
- crates/kernel-durability/src/store/portable_history.rs
- crates/kernel-durability/src/store/prepared_lifecycle.rs
- crates/kernel-durability/src/store/recovery.rs
- crates/kernel-durability/src/store/retention_cut748.rs
- crates/kernel-durability/src/store/single_file_backend.rs
- crates/kernel-durability/src/store/streaming_checkpoint.rs
- crates/kernel-durability/src/store/tests.rs
- crates/kernel-durability/src/store/transition.rs
- crates/kernel-persistent/src/ordered.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/runtime_impl/durable/admission1090.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/differential_program/tree_group1216.rs
- crates/kernel-query/src/lib.rs
- crates/kernel-query/src/rel_eval.rs
- crates/kernel-query/src/relation_state.rs
- crates/kernel-query/src/relation_state/ordered_pages.rs
- crates/kernel-semantics/src/canonical_key.rs
- crates/kernel-semantics/src/equivalence.rs
- crates/kernel-semantics/src/ordering.rs
