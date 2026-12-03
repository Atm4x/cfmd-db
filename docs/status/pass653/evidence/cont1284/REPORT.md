# CONT1284: native Physical payload/FIFO owners

UTC начала 2026-12-03T12:04:21+00:00, cut 2026-12-03T12:24:21.278464+00:00, elapsed 1200s.
Кандидат 1562. Original bootstrap TypedColumns fixed layout is admitted before allocation and linked to immutable chunk pins across relink. Exact integrated birth and array owners (physical/lifetime pool 455,088 B on three profiles; last pin zero), monotonic borrowed Fresh, sparse layout/catalog, and shared byte bound. Typed directory scope 97 rows 22,465 B admitted peak and one-short. Scope, not gate closure.

Прежний временный диск недоступен после reconnect: старые CONT1281/1538 не выданы за восстановленные.
Точная доступная база: CONT1283 candidate 1549, SHA256 e9dfa523eff8f9c649702b8dbdee0af5648b2b040d33290c0f5d6fcb103d86ed. Rust 1.100.0.
Базовый повторный check: 0.

- Новый эксперимент 1541 показал exact same-ID/relink direct oracle, затем original integrated oracle обнаружил расхождение счёта. Не подгонять ожидаемое по счётчику. Исправленная независимая интеграционная проверка строит множества из исходного/целевого PhysicalRowId, I64 rows и FIFO neighbor transitions.
- Bitmap-rank invariant: slot i maps to popcount(mask & ((1<<i)-1)); edit toggles exactly one bit and inserts/removes at that rank. Single dense native Value array keeps borrowed nested owners, not one outer Arc per value. Independent 512 sparse transitions and exact original wire. Isolated allocator-probe 64 dense runs: old/new allocations 4,160/64; grows 0/192; requested bytes 278,528/184,320. These are allocator requests, not a latency or all-shapes speed guarantee.
- Путь fresh allocation, открытый полный hot/cold accounting и общий duration критической секции не объявлены доказанными. Only the exact published scope claims common dirty/raw encoded byte admission. #14/#17 остаются открыты; 15/17 ZDM, PASS653 6/7. #16 финальный не запускался.
- Cargo offline locked check -j2 / test -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и измерение суммарного RSS группы процесса; не cgroup certification. Scope kernel-plan: оригинальные проверяемые test bodies и их workers, неизменённая регистрация отдельно типизирована.

## Actual scoped execution ledger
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

c1555-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 364.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416362496 ELAPSED=364.689s EXIT=0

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

c1556-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 342.72s
PROCESS_GROUP_RSS_SAMPLED_PEAK=338173952 ELAPSED=342.783s EXIT=0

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

c1557-libtest-probe.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
test rnd_cont62_chunk_authority::cont1557_dense_native_retry_removes_outer_cell_allocations ... CONT1557_BITMAP_ALLOC samples=64 allocations=[4160, 64] grows=[0, 192] requested_bytes=[278528, 184320] exact_value_and_final_drop=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3218018304 ELAPSED=129.674s EXIT=0

c1557-probe.log
error[E0425]: cannot find function `original_order62` in this scope
error[E0425]: cannot find function `sample_row62` in this scope
error[E0425]: cannot find function `sample_row62` in this scope
error[E0425]: cannot find function `sample_row62` in this scope
error[E0425]: cannot find function `sample_row62` in this scope
error[E0425]: cannot find function `sample62` in this scope
error[E0425]: cannot find function `original_order62` in this scope
error[E0425]: cannot find function `sample_row62` in this scope
error[E0425]: cannot find function `original_order62` in this scope
error[E0425]: cannot find function `sample_row62` in this scope
error[E0425]: cannot find function `original_order62` in this scope
error[E0425]: cannot find function `sample62` in this scope
error[E0425]: cannot find function `original_order62` in this scope
error[E0425]: cannot find function `original_order62` in this scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=1162383360 ELAPSED=160.180s EXIT=101

c1558-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3259789312 ELAPSED=252.641s EXIT=0

c1558-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3260588032 ELAPSED=125.366s EXIT=0

c1558-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 172 filtered out; finished in 120.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=100687872 ELAPSED=120.298s EXIT=0

c1558-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 172 filtered out; finished in 19.35s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132837376 ELAPSED=19.370s EXIT=0

c1558-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 134.29s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146268160 ELAPSED=134.309s EXIT=0

c1558-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 305.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=345882624 ELAPSED=305.577s EXIT=0

c1558-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 7.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83402752 ELAPSED=7.753s EXIT=0

c1558-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 16.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79798272 ELAPSED=16.272s EXIT=0

c1558-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.083s EXIT=0

c1558-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.086s EXIT=0

c1558-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1558-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 0.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24625152 ELAPSED=0.164s EXIT=0

c1558-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 0.18s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60436480 ELAPSED=0.244s EXIT=0

c1558-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 3.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68640768 ELAPSED=3.042s EXIT=0

c1558-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 2.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68468736 ELAPSED=2.984s EXIT=0

c1558-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 0.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=45092864 ELAPSED=0.568s EXIT=0

c1558-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.084s EXIT=0

c1558-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 170 filtered out; finished in 19.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130867200 ELAPSED=19.560s EXIT=0

c1560-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0505]: cannot move out of `extra` because it is borrowed
PROCESS_GROUP_RSS_SAMPLED_PEAK=2674651136 ELAPSED=170.098s EXIT=101

c1561-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3250724864 ELAPSED=208.453s EXIT=0

c1561-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3445919744 ELAPSED=253.676s EXIT=0

c1561-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 117.70s
PROCESS_GROUP_RSS_SAMPLED_PEAK=100282368 ELAPSED=117.784s EXIT=0

c1561-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 28.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132816896 ELAPSED=28.057s EXIT=0

c1561-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 113.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=144936960 ELAPSED=113.756s EXIT=0

c1561-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 326.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=350015488 ELAPSED=326.220s EXIT=0

c1561-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 8.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83251200 ELAPSED=8.772s EXIT=0

c1561-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 20.30s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79597568 ELAPSED=20.316s EXIT=0

c1561-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.082s EXIT=0

c1561-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.08s
PROCESS_GROUP_RSS_SAMPLED_PEAK=40607744 ELAPSED=0.164s EXIT=0

c1561-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1561-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23613440 ELAPSED=0.163s EXIT=0

c1561-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60248064 ELAPSED=0.248s EXIT=0

c1561-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 3.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67702784 ELAPSED=3.729s EXIT=0

c1561-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 2.61s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67870720 ELAPSED=2.669s EXIT=0

c1561-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.42s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25968640 ELAPSED=0.488s EXIT=0

c1561-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.082s EXIT=0

c1561-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1561-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 27.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129183744 ELAPSED=27.871s EXIT=0

c1562-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3229745152 ELAPSED=246.318s EXIT=0

c1562-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3223461888 ELAPSED=252.476s EXIT=0

c1562-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 151.32s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99028992 ELAPSED=151.335s EXIT=0

c1562-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 31.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130256896 ELAPSED=31.414s EXIT=0

c1562-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 155.26s
PROCESS_GROUP_RSS_SAMPLED_PEAK=144670720 ELAPSED=155.300s EXIT=0

c1562-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 382.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=338558976 ELAPSED=382.523s EXIT=0

c1562-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 9.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82898944 ELAPSED=9.744s EXIT=0

c1562-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 21.18s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79134720 ELAPSED=21.196s EXIT=0

c1562-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1562-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1562-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.084s EXIT=0

c1562-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22626304 ELAPSED=0.163s EXIT=0

c1562-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59588608 ELAPSED=0.243s EXIT=0

c1562-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 4.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67047424 ELAPSED=4.847s EXIT=0

c1562-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 3.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67543040 ELAPSED=3.308s EXIT=0

c1562-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.60s
PROCESS_GROUP_RSS_SAMPLED_PEAK=32841728 ELAPSED=0.646s EXIT=0

c1562-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1562-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.082s EXIT=0

c1562-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 28.85s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128233472 ELAPSED=28.925s EXIT=0

## Files changed from exact CONT1283
- crates/kernel-persistent/src/ordered.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs
- crates/kernel-plan/src/native_storage/direct_physical_checkpoint_codec177.rs
- crates/kernel-plan/src/runtime_impl/bundle/revision_build.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-transport/src/typed.rs
