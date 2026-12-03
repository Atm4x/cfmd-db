# CONT1283: native Physical payload/FIFO owners

UTC начала 2026-12-03T11:44:21+00:00, cut 2026-12-03T12:04:21.320762+00:00, elapsed 1200s.
Кандидат 1549. Scoped aggregate native read envelope: raw cell comparison and actual dirty-wire hash spend the same cap; allocator admits existing radix COW path and unifies chunk edits. Exact one-short retires private state and leaves original root.

Прежний временный диск недоступен после reconnect: старые CONT1281/1538 не выданы за восстановленные.
Точная доступная база: CONT1282 candidate 1542, SHA256 80d138294ebe1a4f4ad593ddbefc703cedfa44eefa8e8094ea8a6aa8ecda37c7. Rust 1.100.0.
Базовый повторный check: 0.

- Новый эксперимент 1541 показал exact same-ID/relink direct oracle, затем original integrated oracle обнаружил расхождение счёта. Не подгонять ожидаемое по счётчику. Исправленная независимая интеграционная проверка строит множества из исходного/целевого PhysicalRowId, I64 rows и FIFO neighbor transitions.
- Путь fresh allocation, открытый полный hot/cold accounting, чтение dirty payload и общий duration критической секции не объявлены доказанными. #14/#17 остаются открыты; 15/17 ZDM, PASS653 6/7. #16 финальный не запускался.
- Cargo offline locked check -j2 / test -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и измерение суммарного RSS группы процесса; не cgroup certification. Scope kernel-plan: оригинальные проверяемые test bodies и их workers, неизменённая регистрация отдельно типизирована.

## Actual scoped execution ledger
c1545-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3216904192 ELAPSED=224.318s EXIT=0

c1545-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3232808960 ELAPSED=128.268s EXIT=0

c1545-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 168 filtered out; finished in 24.87s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130891776 ELAPSED=24.889s EXIT=0

c1545-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 121.64s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147341312 ELAPSED=121.715s EXIT=0

c1545-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 326.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=417198080 ELAPSED=326.993s EXIT=0

c1545-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 8.64s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81809408 ELAPSED=8.659s EXIT=0

c1545-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 17.58s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79417344 ELAPSED=17.609s EXIT=0

c1545-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1545-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.082s EXIT=0

c1545-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22208512 ELAPSED=0.162s EXIT=0

c1545-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59781120 ELAPSED=0.242s EXIT=0

c1545-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 3.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67354624 ELAPSED=3.174s EXIT=0

c1545-cont1541_one_native_chunk_owner.log
test rnd_cont62_chunk_authority::cont1541_one_native_chunk_owner_for_replace_and_relink ... CONT1541_FUSED_NATIVE_COW same_id=1 relink=2 shared=1 retained=5520 exact_wire=true last_pin_zero=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1545-unit-fresh.log
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.20s
test result: ok. 84 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.89s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 452 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 130.82s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1335390208 ELAPSED=291.030s EXIT=0

c1545-unit.log
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.43s
test result: ok. 84 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.37s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 452 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 148.51s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.28s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1345495040 ELAPSED=466.142s EXIT=0

c1546-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2388303872 ELAPSED=150.329s EXIT=0

c1547-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3571257344 ELAPSED=119.759s EXIT=0

c1548-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3233476608 ELAPSED=221.122s EXIT=0

c1548-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3396747264 ELAPSED=106.948s EXIT=0

c1548-cont1236_integrated.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 169 filtered out; finished in 22.87s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129159168 ELAPSED=22.900s EXIT=0

c1548-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 131.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=145170432 ELAPSED=131.463s EXIT=0

c1548-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 339.39s
PROCESS_GROUP_RSS_SAMPLED_PEAK=336461824 ELAPSED=339.469s EXIT=0

c1548-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 6.18s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82034688 ELAPSED=6.204s EXIT=0

c1548-cont1273_mixed_query_history_rolling.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 18.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78540800 ELAPSED=18.095s EXIT=0

c1548-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1548-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.091s EXIT=0

c1548-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23703552 ELAPSED=0.266s EXIT=0

c1548-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.30s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59219968 ELAPSED=0.336s EXIT=0

c1548-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 3.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66576384 ELAPSED=3.826s EXIT=0

c1548-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
assertion `left == right` failed
  left: RevisionId(2548002)
 right: RevisionId(2548001)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.25s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62717952 ELAPSED=0.323s EXIT=101

c1548-unit.log
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.70s
test result: ok. 84 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.36s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 452 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 153.25s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.34s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1344000000 ELAPSED=338.005s EXIT=0

c1549-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3189555200 ELAPSED=240.957s EXIT=0

c1549-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=28487680 ELAPSED=0.162s EXIT=0

c1549-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3168329728 ELAPSED=110.171s EXIT=0

c1549-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 169 filtered out; finished in 125.32s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99717120 ELAPSED=125.359s EXIT=0

c1549-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 169 filtered out; finished in 24.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129048576 ELAPSED=24.847s EXIT=0

c1549-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 129.70s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147357696 ELAPSED=129.802s EXIT=0

c1549-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 361.78s
PROCESS_GROUP_RSS_SAMPLED_PEAK=415948800 ELAPSED=361.849s EXIT=0

c1549-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 6.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82087936 ELAPSED=7.057s EXIT=0

c1549-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 17.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78192640 ELAPSED=17.875s EXIT=0

c1549-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.083s EXIT=0

c1549-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1549-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23425024 ELAPSED=0.268s EXIT=0

c1549-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59113472 ELAPSED=0.593s EXIT=0

c1549-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 1.70s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67039232 ELAPSED=1.768s EXIT=0

c1549-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.43s
PROCESS_GROUP_RSS_SAMPLED_PEAK=32571392 ELAPSED=0.492s EXIT=0

c1549-delta.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 1.19s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82153472 ELAPSED=1.315s EXIT=0

c1549-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 167 filtered out; finished in 34.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=137617408 ELAPSED=34.541s EXIT=0

c1549-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.08s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1696083968 ELAPSED=261.910s EXIT=0

c1549-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=976699392 ELAPSED=68.888s EXIT=0

c1549-unit.log
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 4.74s
test result: ok. 84 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 29.59s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 452 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 203.52s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.07s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1343840256 ELAPSED=405.918s EXIT=0

c1550-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3251441664 ELAPSED=258.304s EXIT=0

c1550-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3346538496 ELAPSED=108.536s EXIT=0

c1550-cont1236_integrated.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 169 filtered out; finished in 32.18s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132083712 ELAPSED=32.198s EXIT=0

c1550-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 140.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=145723392 ELAPSED=140.415s EXIT=0

c1550-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 403.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=355201024 ELAPSED=403.233s EXIT=0

c1550-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 8.93s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84066304 ELAPSED=8.946s EXIT=0

c1550-cont1273_mixed_query_history_rolling.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 21.90s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80142336 ELAPSED=21.961s EXIT=0

c1550-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1550-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1550-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25051136 ELAPSED=0.180s EXIT=0

c1550-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 0.58s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59473920 ELAPSED=0.590s EXIT=0

c1550-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 3.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67063808 ELAPSED=3.256s EXIT=0

c1550-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 3.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66985984 ELAPSED=3.730s EXIT=0

c1551-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3074711552 ELAPSED=106.332s EXIT=0

c1552-check.log
error[E0599]: no method named `iter` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `iter` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no variant, associated function, or constant named `seq` found for enum `kernel_model::Value` in the current scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=2390851584 ELAPSED=111.420s EXIT=101

c1553-build.log
error[E0599]: no method named `iter` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `iter` found for struct `GeneralSlotSlab1552` in the current scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=2253697024 ELAPSED=226.953s EXIT=101

c1553-check.log
error[E0599]: no method named `iter` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for reference `&GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `iter` found for struct `GeneralSlotSlab1552` in the current scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=2398560256 ELAPSED=120.364s EXIT=101

c1554-build.log
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `iter` found for struct `GeneralSlotSlab1552` in the current scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=2158264320 ELAPSED=223.332s EXIT=101

c1554-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `capacity` found for struct `GeneralSlotSlab1552` in the current scope
error[E0599]: no method named `iter` found for struct `GeneralSlotSlab1552` in the current scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=3123019776 ELAPSED=155.884s EXIT=101

c1555-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3240505344 ELAPSED=310.380s EXIT=0

c1555-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3146993664 ELAPSED=172.268s EXIT=0

c1555-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 30.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129871872 ELAPSED=30.610s EXIT=0

c1555-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 181.08s
PROCESS_GROUP_RSS_SAMPLED_PEAK=142454784 ELAPSED=181.109s EXIT=0

c1555-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 11.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82362368 ELAPSED=11.710s EXIT=0

c1555-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 18.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79155200 ELAPSED=18.539s EXIT=0

c1555-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1555-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.082s EXIT=0

c1555-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1863680 ELAPSED=0.093s EXIT=0

c1555-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22220800 ELAPSED=0.167s EXIT=0

c1555-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.53s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59027456 ELAPSED=0.598s EXIT=0

c1555-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 3.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66797568 ELAPSED=3.095s EXIT=0

c1555-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1556-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3241091072 ELAPSED=338.537s EXIT=0

c1556-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=28004352 ELAPSED=0.246s EXIT=0

c1556-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3144609792 ELAPSED=164.692s EXIT=0

c1556-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 112.98s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99598336 ELAPSED=113.090s EXIT=0

c1556-cont1236_integrated.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 34.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130940928 ELAPSED=34.611s EXIT=0

c1556-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 134.43s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147189760 ELAPSED=134.514s EXIT=0

c1556-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 7.48s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81920000 ELAPSED=7.554s EXIT=0

c1556-cont1273_mixed_query_history_rolling.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 25.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78467072 ELAPSED=25.594s EXIT=0

c1556-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1556-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1204224 ELAPSED=0.083s EXIT=0

c1556-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22614016 ELAPSED=0.163s EXIT=0

c1556-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59985920 ELAPSED=0.245s EXIT=0

c1556-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 2.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67448832 ELAPSED=3.059s EXIT=0

c1556-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 3.31s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67706880 ELAPSED=3.384s EXIT=0

c1556-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 0.47s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25776128 ELAPSED=0.486s EXIT=0

c1556-delta.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 1.72s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80990208 ELAPSED=1.904s EXIT=0

c1556-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 169 filtered out; finished in 31.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128663552 ELAPSED=31.301s EXIT=0

c1556-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.07s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1721008128 ELAPSED=197.201s EXIT=0

c1556-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=975273984 ELAPSED=50.602s EXIT=0

c1556-unit.log
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 3.00s
test result: ok. 84 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.92s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 452 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 164.48s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.37s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1344323584 ELAPSED=417.071s EXIT=0

## Files changed from exact CONT1282
- crates/kernel-persistent/src/vector.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
