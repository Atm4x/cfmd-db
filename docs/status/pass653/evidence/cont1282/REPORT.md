# CONT1282: native Physical payload/FIFO owners

UTC начала 2026-12-03T11:24:21+00:00, cut 2026-12-03T11:44:21.357375+00:00, elapsed 1200s.
Кандидат 1542. Продвинут scoped borrowed hash: dirty Directory использует прежний wire hash через исходные заимствованные ячейки, без materialize полного чанка. Независимый 35-row/300 KiB тест сравнивает штатный full-wire encoder, оригинальный чанк и полный rebuild страницы. Горячий COW 1545 ещё не продвинут.

Прежний временный диск недоступен после reconnect: старые CONT1281/1538 не выданы за восстановленные.
Точная доступная база: CONT1280 1521 из Library, SHA256 bae4b04a7e3bbc67d2da756e62a5afa0acaff4825179e8720cb1502b2fb93c5c; 5338 source manifest entries independently verified. Rust 1.100.0.
Базовый повторный check: 0.

- Новый эксперимент 1541 показал exact same-ID/relink direct oracle, затем original integrated oracle обнаружил расхождение счёта. Не подгонять ожидаемое по счётчику. Исправленная независимая интеграционная проверка строит множества из исходного/целевого PhysicalRowId, I64 rows и FIFO neighbor transitions.
- Путь fresh allocation, открытый полный hot/cold accounting, чтение dirty payload и общий duration критической секции не объявлены доказанными. #14/#17 остаются открыты; 15/17 ZDM, PASS653 6/7. #16 финальный не запускался.
- Cargo offline locked check -j2 / test -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и измерение суммарного RSS группы процесса; не cgroup certification. Scope kernel-plan: оригинальные проверяемые test bodies и их workers, неизменённая регистрация отдельно типизирована.

## Actual scoped execution ledger
c1541-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3196506112 ELAPSED=192.041s EXIT=0

c1541-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3278696448 ELAPSED=87.374s EXIT=0

c1541-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 168 filtered out; finished in 21.69s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129875968 ELAPSED=21.759s EXIT=0

c1541-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 103.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147877888 ELAPSED=103.616s EXIT=0

c1541-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 293.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=366944256 ELAPSED=293.777s EXIT=0

c1541-cont1251_building_exact_single_flight_matrix.log
assertion `left == right` failed: bootstrap graphs are gone; labels and exactly the two new B1 tuples remain
  left: 215552
 right: 180960
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.35s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67903488 ELAPSED=0.405s EXIT=101

c1541-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 14.46s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78888960 ELAPSED=14.482s EXIT=0

c1541-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1541-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.085s EXIT=0

c1541-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23474176 ELAPSED=0.163s EXIT=0

c1541-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59396096 ELAPSED=0.242s EXIT=0

c1541-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 3.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66953216 ELAPSED=3.186s EXIT=0

c1541-cont1541_one_native_chunk_owner.log
test rnd_cont62_chunk_authority::cont1541_one_native_chunk_owner_for_replace_and_relink ... CONT1541_FUSED_NATIVE_COW same_id=1 relink=2 shared=1 retained=5520 exact_wire=true last_pin_zero=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1542-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3221733376 ELAPSED=240.864s EXIT=0

c1542-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3022458880 ELAPSED=84.818s EXIT=0

c1542-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 168 filtered out; finished in 20.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129155072 ELAPSED=20.199s EXIT=0

c1542-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 117.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=142708736 ELAPSED=117.249s EXIT=0

c1542-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 327.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413573120 ELAPSED=327.994s EXIT=0

c1542-cont1251_building_exact_single_flight_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 6.31s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79249408 ELAPSED=6.350s EXIT=0

c1542-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 13.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78168064 ELAPSED=13.939s EXIT=0

c1542-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1542-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1542-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23302144 ELAPSED=0.162s EXIT=0

c1542-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=58589184 ELAPSED=0.243s EXIT=0

c1542-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 2.48s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66719744 ELAPSED=2.519s EXIT=0

c1542-cont1542_original_dirty_chunk_borrowed_hash_recomputes_full_wire.log
test rnd_cont62_chunk_authority::cont1542_original_dirty_chunk_borrowed_hash_recomputes_full_wire ... CONT1542_BORROWED_DIRTY_WIRE bytes=9832069 old_unchanged=true rebuilt_same_root=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 0.53s
PROCESS_GROUP_RSS_SAMPLED_PEAK=52314112 ELAPSED=0.569s EXIT=0

c1543-build.log
error[E0425]: cannot find type `Row` in this scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=2282156032 ELAPSED=383.560s EXIT=101

c1543-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0425]: cannot find type `Row` in this scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=2657615872 ELAPSED=112.351s EXIT=101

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

c1545-unit.log
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.43s
test result: ok. 84 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.37s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## Files changed from exact CONT1280
- crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs
